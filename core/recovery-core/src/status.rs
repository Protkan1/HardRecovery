use std::fmt;

/// Final state of one recovered file.
///
/// There is deliberately no "success" state. No state claims that a file is
/// identical to the original, because that needs separate proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecoveryStatus {
    /// The file passed all applicable integrity and format checks. It is
    /// internally consistent, but not proven identical to the original.
    Verified,
    /// Content was recovered, but its integrity is not fully confirmed.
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

/// Result of one kind of check on recovered content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CheckResult {
    /// The check ran and passed.
    Passed,
    /// The check ran and failed.
    Failed,
    /// The check applies to this file but did not run or did not finish.
    NotRun,
    /// No such check exists for this kind of file.
    NotApplicable,
}

/// Facts about one recovery attempt, used to derive its status.
///
/// Finding metadata is not represented here because it is not evidence that
/// content was recovered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecoveryEvidence {
    /// Bytes of usable content that were recovered. Unreadable ranges, filler
    /// and data known to belong to another file must not be counted.
    pub recovered_bytes: u64,
    /// Full size of the file, if known.
    pub expected_bytes: Option<u64>,
    /// Result of validating the structure of the file format.
    pub format_check: CheckResult,
    /// Result of verifying checksums or similar integrity data.
    pub integrity_check: CheckResult,
}

impl RecoveryEvidence {
    /// Derives the most favourable status that the evidence supports.
    ///
    /// A passed integrity check alone never yields
    /// [`RecoveryStatus::Verified`]: the checksum may itself be damaged or
    /// may cover already corrupted content. The format check must pass too.
    #[must_use]
    pub fn status(&self) -> RecoveryStatus {
        if self.recovered_bytes == 0 {
            return RecoveryStatus::Failed;
        }
        if self
            .expected_bytes
            .is_some_and(|expected| self.recovered_bytes < expected)
        {
            return RecoveryStatus::Partial;
        }

        // More data than expected means that the evidence contradicts itself.
        let size_is_consistent = self
            .expected_bytes
            .is_none_or(|expected| self.recovered_bytes == expected);
        let format_passed = self.format_check == CheckResult::Passed;
        let integrity_holds = matches!(
            self.integrity_check,
            CheckResult::Passed | CheckResult::NotApplicable
        );

        if size_is_consistent && format_passed && integrity_holds {
            RecoveryStatus::Verified
        } else {
            RecoveryStatus::RecoveredUnverified
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHECKS: [CheckResult; 4] = [
        CheckResult::Passed,
        CheckResult::Failed,
        CheckResult::NotRun,
        CheckResult::NotApplicable,
    ];

    const COMPLETE: RecoveryEvidence = RecoveryEvidence {
        recovered_bytes: 100,
        expected_bytes: Some(100),
        format_check: CheckResult::Passed,
        integrity_check: CheckResult::Passed,
    };

    #[test]
    fn complete_file_with_passed_checks_is_verified() {
        assert_eq!(COMPLETE.status(), RecoveryStatus::Verified);
    }

    #[test]
    fn format_without_integrity_data_can_be_verified() {
        let evidence = RecoveryEvidence {
            expected_bytes: None,
            integrity_check: CheckResult::NotApplicable,
            ..COMPLETE
        };
        assert_eq!(evidence.status(), RecoveryStatus::Verified);
    }

    #[test]
    fn matching_checksum_alone_is_not_verified() {
        for format_check in [
            CheckResult::Failed,
            CheckResult::NotRun,
            CheckResult::NotApplicable,
        ] {
            let evidence = RecoveryEvidence {
                format_check,
                ..COMPLETE
            };
            assert_eq!(evidence.status(), RecoveryStatus::RecoveredUnverified);
        }
    }

    #[test]
    fn failed_or_skipped_integrity_check_is_not_verified() {
        for integrity_check in [CheckResult::Failed, CheckResult::NotRun] {
            let evidence = RecoveryEvidence {
                integrity_check,
                ..COMPLETE
            };
            assert_eq!(evidence.status(), RecoveryStatus::RecoveredUnverified);
        }
    }

    /// Whatever the checks say, missing content is never hidden.
    #[test]
    fn missing_content_is_never_reported_as_recovered() {
        for format_check in CHECKS {
            for integrity_check in CHECKS {
                let checks = RecoveryEvidence {
                    format_check,
                    integrity_check,
                    ..COMPLETE
                };
                let metadata_only = RecoveryEvidence {
                    recovered_bytes: 0,
                    ..checks
                };
                let incomplete = RecoveryEvidence {
                    recovered_bytes: 99,
                    ..checks
                };
                assert_eq!(metadata_only.status(), RecoveryStatus::Failed);
                assert_eq!(incomplete.status(), RecoveryStatus::Partial);
            }
        }
    }

    #[test]
    fn more_content_than_expected_is_not_verified() {
        let evidence = RecoveryEvidence {
            recovered_bytes: 101,
            ..COMPLETE
        };
        assert_eq!(evidence.status(), RecoveryStatus::RecoveredUnverified);
    }

    #[test]
    fn identifiers_are_stable() {
        let names = [
            RecoveryStatus::Verified,
            RecoveryStatus::RecoveredUnverified,
            RecoveryStatus::Partial,
            RecoveryStatus::Failed,
        ]
        .map(|status| status.to_string());
        assert_eq!(
            names,
            ["verified", "recovered_unverified", "partial", "failed"]
        );
    }
}
