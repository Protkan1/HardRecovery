use std::error::Error;
use std::fmt;

use super::{CheckResult, MissingRange, MissingRanges, OutcomeReason, RecoveryStatus};

/// What is known about the full size of a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileSize {
    /// Confirmed by metadata that was itself checked for consistency, or by a
    /// format check that determined where the file ends.
    Confirmed(u64),
    /// Stated by metadata that is damaged, stale or could not be checked.
    ///
    /// Recovered and missing bytes must still add up to it. If they do not, the
    /// stated size is probably wrong: treat it as [`Unknown`](Self::Unknown)
    /// and assess again. Do not change the byte counts to make them fit.
    Unconfirmed(u64),
    /// Not known at all.
    Unknown,
}

/// Contradictions that make it impossible to derive an outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EvidenceError {
    /// A missing range has a length of zero.
    EmptyRange,
    /// The end of a range or a sum of sizes does not fit in 64 bits.
    RangeOverflow,
    /// Two missing ranges overlap.
    OverlappingRanges,
    /// A missing range ends past the end of the file.
    RangeOutsideFile,
    /// A missing range has no known end although the file size is known.
    UnknownEndWithKnownSize,
    /// Recovered and missing bytes do not add up to the file size.
    ///
    /// If the size was [`FileSize::Unconfirmed`], the caller should assess the
    /// file again with [`FileSize::Unknown`].
    ByteCountMismatch {
        /// Full size of the file.
        file_size: u64,
        /// Bytes reported as recovered.
        recovered: u64,
        /// Bytes listed as missing.
        missing: u64,
    },
}

impl fmt::Display for EvidenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRange => f.write_str("missing range is empty"),
            Self::RangeOverflow => f.write_str("missing range overflows"),
            Self::OverlappingRanges => f.write_str("missing ranges overlap"),
            Self::RangeOutsideFile => f.write_str("missing range ends outside the file"),
            Self::UnknownEndWithKnownSize => {
                f.write_str("missing range has an unknown end but the file size is known")
            }
            Self::ByteCountMismatch {
                file_size,
                recovered,
                missing,
            } => write!(
                f,
                "{recovered} recovered and {missing} missing bytes do not add up to {file_size}"
            ),
        }
    }
}

impl Error for EvidenceError {}

/// Facts about one recovery attempt, used to derive its [`RecoveryOutcome`].
///
/// Finding metadata is not evidence that content was recovered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryEvidence {
    /// Full size of the file.
    pub size: FileSize,
    /// Bytes of usable content that were recovered. Unreadable ranges, filler
    /// and data known to belong to another file must not be counted.
    pub recovered_bytes: u64,
    /// Parts of the file that were not recovered.
    pub missing: MissingRanges,
    /// Result of validating the structure of the file format.
    pub format_check: CheckResult,
    /// Result of verifying checksums or similar integrity data.
    pub integrity_check: CheckResult,
}

impl RecoveryEvidence {
    /// Derives the most favourable outcome that the evidence supports.
    ///
    /// [`RecoveryStatus::Verified`] needs all of the following: a confirmed
    /// size, no missing content, a passed format check, and an integrity check
    /// that passed or does not apply. A matching checksum alone is not enough,
    /// because it may itself be damaged or cover corrupted content.
    ///
    /// # Errors
    ///
    /// [`EvidenceError`] if the sizes and missing ranges contradict each other.
    /// No outcome is derived from contradictory evidence.
    pub fn assess(self) -> Result<RecoveryOutcome, EvidenceError> {
        self.check_byte_counts()?;
        let (status, reason) = self.judge();
        Ok(RecoveryOutcome {
            status,
            reason,
            evidence: self,
        })
    }

    fn check_byte_counts(&self) -> Result<(), EvidenceError> {
        let (FileSize::Confirmed(file_size) | FileSize::Unconfirmed(file_size)) = self.size else {
            return Ok(());
        };
        let recovered = self.recovered_bytes;
        let missing = self.missing.total_within(file_size)?;
        // If nothing was recovered, the whole file is missing and the ranges
        // do not have to be listed.
        let nothing_listed = recovered == 0 && self.missing.is_empty();
        if nothing_listed || recovered.checked_add(missing) == Some(file_size) {
            Ok(())
        } else {
            Err(EvidenceError::ByteCountMismatch {
                file_size,
                recovered,
                missing,
            })
        }
    }

    fn judge(&self) -> (RecoveryStatus, OutcomeReason) {
        use RecoveryStatus::{Failed, Partial, RecoveredUnverified, Verified};

        if self.recovered_bytes == 0 {
            // Only metadata supports an empty file, so it is never `Verified`.
            return if self.size == FileSize::Confirmed(0) {
                (RecoveredUnverified, OutcomeReason::ConfirmedEmpty)
            } else {
                (Failed, OutcomeReason::NoContentRecovered)
            };
        }
        if !self.missing.is_empty() {
            return (Partial, OutcomeReason::ContentMissing);
        }

        match (self.format_check, self.integrity_check, self.size) {
            (CheckResult::Failed(failure), _, _) => (
                RecoveredUnverified,
                OutcomeReason::FormatCheckFailed(failure),
            ),
            (_, CheckResult::Failed(failure), _) => (
                RecoveredUnverified,
                OutcomeReason::IntegrityCheckFailed(failure),
            ),
            (CheckResult::NotRun | CheckResult::NotApplicable, _, _) => {
                (RecoveredUnverified, OutcomeReason::FormatNotChecked)
            }
            (_, CheckResult::NotRun, _) => {
                (RecoveredUnverified, OutcomeReason::IntegrityNotChecked)
            }
            (_, _, FileSize::Unconfirmed(_) | FileSize::Unknown) => {
                (RecoveredUnverified, OutcomeReason::SizeNotConfirmed)
            }
            (
                CheckResult::Passed,
                CheckResult::Passed | CheckResult::NotApplicable,
                FileSize::Confirmed(_),
            ) => (Verified, OutcomeReason::ChecksPassed),
        }
    }
}

/// The state of one recovered file, together with its reason and evidence.
///
/// [`RecoveryEvidence::assess`] is the only way to create one, and it cannot be
/// changed afterwards. A `Verified` outcome therefore always carries the
/// evidence that supports it. The fields are private:
///
/// ```compile_fail,E0616
/// fn upgrade(outcome: &mut hardrecovery_core::RecoveryOutcome) {
///     outcome.status = hardrecovery_core::RecoveryStatus::Verified;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryOutcome {
    status: RecoveryStatus,
    reason: OutcomeReason,
    evidence: RecoveryEvidence,
}

impl RecoveryOutcome {
    /// Final state of the file.
    #[must_use]
    pub fn status(&self) -> RecoveryStatus {
        self.status
    }

    /// Main reason for the state. The results of all checks, including failures
    /// that are not the main reason, stay available in
    /// [`evidence`](Self::evidence).
    #[must_use]
    pub fn reason(&self) -> OutcomeReason {
        self.reason
    }

    /// Parts of the file that are missing. Never empty for
    /// [`RecoveryStatus::Partial`].
    #[must_use]
    pub fn missing_ranges(&self) -> &[MissingRange] {
        self.evidence.missing.as_slice()
    }

    /// The evidence from which the state was derived.
    #[must_use]
    pub fn evidence(&self) -> &RecoveryEvidence {
        &self.evidence
    }
}
