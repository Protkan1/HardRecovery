use std::fmt;

/// Final state of one recovered file.
///
/// This is only a label. Reports must take it from a
/// [`RecoveryOutcome`](crate::RecoveryOutcome), which can only be created from
/// evidence. No state claims that a file is identical to the original, because
/// that needs separate proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecoveryStatus {
    /// The file passed all applicable integrity and format checks. It is
    /// internally consistent, but not proven identical to the original.
    Verified,
    /// Content was recovered, but its integrity is not fully confirmed. Also
    /// used for files that are confirmed to be empty.
    RecoveredUnverified,
    /// Only part of the content was recovered.
    Partial,
    /// No usable content was recovered, even if metadata was found.
    Failed,
}

impl RecoveryStatus {
    /// Stable identifier for reports and interfaces.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Verified => "verified",
            Self::RecoveredUnverified => "recovered_unverified",
            Self::Partial => "partial",
            Self::Failed => "failed",
        }
    }
}

impl fmt::Display for RecoveryStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why a check on recovered content failed.
///
/// Deliberately has no free text, so that file contents and names cannot end
/// up in reports or logs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CheckFailure {
    /// The content does not start with the signature of its format.
    InvalidSignature,
    /// The internal structure breaks the rules of the format.
    InvalidStructure,
    /// The structure refers to data past the end of the content.
    UnexpectedEnd,
    /// Compressed or encoded data could not be decoded.
    DecodingFailed,
    /// A stored checksum does not match the content.
    ChecksumMismatch,
}

/// Result of one kind of check on recovered content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CheckResult {
    /// The check ran to completion and passed.
    Passed,
    /// The check ran and failed.
    Failed(CheckFailure),
    /// The check applies to this file but did not run or did not finish.
    NotRun,
    /// No such check exists for this kind of file.
    NotApplicable,
}

/// Main reason for a [`RecoveryStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OutcomeReason {
    /// The size is confirmed, nothing is missing and all applicable checks
    /// passed.
    ChecksPassed,
    /// Reliable metadata confirms that the file is empty. There is no content
    /// that could be lost or checked.
    ConfirmedEmpty,
    /// Nothing is known to be missing, but the format check failed.
    FormatCheckFailed(CheckFailure),
    /// Nothing is known to be missing, but the integrity check failed.
    IntegrityCheckFailed(CheckFailure),
    /// No format check was completed.
    FormatNotChecked,
    /// An applicable integrity check was not completed.
    IntegrityNotChecked,
    /// The size of the file is not confirmed, so content may be missing.
    SizeNotConfirmed,
    /// Some content is missing. The outcome lists the ranges.
    ContentMissing,
    /// No usable content was recovered.
    NoContentRecovered,
}
