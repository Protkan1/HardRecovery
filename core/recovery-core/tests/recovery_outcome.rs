//! Rules for deriving a recovery outcome, through the public API.

use hardrecovery_core::{
    CheckFailure, CheckResult, EvidenceError, FileSize, MissingCause, MissingRange, MissingRanges,
    OutcomeReason, RecoveryEvidence, RecoveryStatus,
};

const CHECKS: [CheckResult; 4] = [
    CheckResult::Passed,
    CheckResult::Failed(CheckFailure::InvalidStructure),
    CheckResult::NotRun,
    CheckResult::NotApplicable,
];

/// A complete 100-byte file that passed every check.
fn complete() -> RecoveryEvidence {
    RecoveryEvidence {
        size: FileSize::Confirmed(100),
        recovered_bytes: 100,
        missing: MissingRanges::default(),
        format_check: CheckResult::Passed,
        integrity_check: CheckResult::Passed,
    }
}

fn missing(offset: u64, length: u64) -> Result<MissingRanges, EvidenceError> {
    MissingRange::new(offset, length, MissingCause::Overwritten)
        .and_then(|range| MissingRanges::new(vec![range]))
}

fn assess(evidence: RecoveryEvidence) -> Result<(RecoveryStatus, OutcomeReason), EvidenceError> {
    evidence
        .assess()
        .map(|outcome| (outcome.status(), outcome.reason()))
}

/// Tries every combination, so that no path to `Verified` is overlooked.
#[test]
fn verified_needs_confirmed_size_format_and_integrity() {
    let sizes = [
        FileSize::Confirmed(100),
        FileSize::Unconfirmed(100),
        FileSize::Unknown,
    ];
    for size in sizes {
        for format_check in CHECKS {
            for integrity_check in CHECKS {
                let sufficient = size == FileSize::Confirmed(100)
                    && format_check == CheckResult::Passed
                    && matches!(
                        integrity_check,
                        CheckResult::Passed | CheckResult::NotApplicable
                    );
                let expected = if sufficient {
                    RecoveryStatus::Verified
                } else {
                    RecoveryStatus::RecoveredUnverified
                };
                let outcome = assess(RecoveryEvidence {
                    size,
                    format_check,
                    integrity_check,
                    ..complete()
                });
                assert_eq!(
                    outcome.map(|(status, _)| status),
                    Ok(expected),
                    "{size:?}, {format_check:?}, {integrity_check:?}"
                );
            }
        }
    }
}

#[test]
fn unverified_outcomes_state_the_reason() {
    let cases = [
        (
            RecoveryEvidence {
                format_check: CheckResult::NotApplicable,
                ..complete()
            },
            OutcomeReason::FormatNotChecked,
        ),
        (
            RecoveryEvidence {
                integrity_check: CheckResult::NotRun,
                ..complete()
            },
            OutcomeReason::IntegrityNotChecked,
        ),
        (
            RecoveryEvidence {
                integrity_check: CheckResult::Failed(CheckFailure::ChecksumMismatch),
                ..complete()
            },
            OutcomeReason::IntegrityCheckFailed(CheckFailure::ChecksumMismatch),
        ),
        (
            RecoveryEvidence {
                size: FileSize::Unknown,
                ..complete()
            },
            OutcomeReason::SizeNotConfirmed,
        ),
    ];
    for (evidence, reason) in cases {
        assert_eq!(
            assess(evidence),
            Ok((RecoveryStatus::RecoveredUnverified, reason))
        );
    }
}

#[test]
fn failed_format_check_keeps_every_failure_reason() {
    let format_check = CheckResult::Failed(CheckFailure::DecodingFailed);
    let integrity_check = CheckResult::Failed(CheckFailure::ChecksumMismatch);
    let outcome = RecoveryEvidence {
        format_check,
        integrity_check,
        ..complete()
    }
    .assess();
    assert!(outcome.is_ok_and(|outcome| {
        outcome.status() == RecoveryStatus::RecoveredUnverified
            && outcome.reason() == OutcomeReason::FormatCheckFailed(CheckFailure::DecodingFailed)
            && outcome.evidence().format_check == format_check
            && outcome.evidence().integrity_check == integrity_check
    }));
}

#[test]
fn confirmed_empty_file_differs_from_lost_content() {
    let nothing_recovered = |size| {
        assess(RecoveryEvidence {
            size,
            recovered_bytes: 0,
            ..complete()
        })
    };
    assert_eq!(
        nothing_recovered(FileSize::Confirmed(0)),
        Ok((
            RecoveryStatus::RecoveredUnverified,
            OutcomeReason::ConfirmedEmpty
        ))
    );
    for size in [
        FileSize::Unconfirmed(0),
        FileSize::Confirmed(100),
        FileSize::Unconfirmed(100),
        FileSize::Unknown,
    ] {
        assert_eq!(
            nothing_recovered(size),
            Ok((RecoveryStatus::Failed, OutcomeReason::NoContentRecovered)),
            "{size:?}"
        );
    }
}

#[test]
fn missing_content_is_partial_whatever_the_checks_say() {
    for format_check in CHECKS {
        for integrity_check in CHECKS {
            let outcome = missing(40, 10).and_then(|missing| {
                RecoveryEvidence {
                    recovered_bytes: 90,
                    missing,
                    format_check,
                    integrity_check,
                    ..complete()
                }
                .assess()
            });
            assert!(outcome.is_ok_and(|outcome| {
                outcome.status() == RecoveryStatus::Partial
                    && outcome.reason() == OutcomeReason::ContentMissing
                    && outcome.evidence().format_check == format_check
                    && matches!(outcome.missing_ranges(), [range]
                        if range.offset() == 40
                            && range.length() == Some(10)
                            && range.cause() == MissingCause::Overwritten)
            }));
        }
    }
}

#[test]
fn file_cut_off_at_an_unknown_end_is_partial() {
    let range = MissingRange::to_unknown_end(100, MissingCause::NotLocated);
    let cut_off = |size| {
        MissingRanges::new(vec![range]).and_then(|missing| {
            assess(RecoveryEvidence {
                size,
                missing,
                ..complete()
            })
        })
    };
    assert_eq!(
        cut_off(FileSize::Unknown),
        Ok((RecoveryStatus::Partial, OutcomeReason::ContentMissing))
    );
    assert_eq!(
        cut_off(FileSize::Confirmed(200)),
        Err(EvidenceError::UnknownEndWithKnownSize)
    );
}

#[test]
fn contradictory_byte_counts_give_no_outcome() {
    for size in [FileSize::Confirmed(100), FileSize::Unconfirmed(100)] {
        for recovered_bytes in [1, 99, 101, u64::MAX] {
            assert_eq!(
                assess(RecoveryEvidence {
                    size,
                    recovered_bytes,
                    ..complete()
                }),
                Err(EvidenceError::ByteCountMismatch {
                    file_size: 100,
                    recovered: recovered_bytes,
                    missing: 0
                })
            );
        }
    }

    let with_missing = |offset, length, recovered_bytes| {
        missing(offset, length).and_then(|missing| {
            assess(RecoveryEvidence {
                recovered_bytes,
                missing,
                ..complete()
            })
        })
    };
    assert_eq!(
        with_missing(95, 10, 90),
        Err(EvidenceError::RangeOutsideFile)
    );
    assert_eq!(
        with_missing(0, 10, u64::MAX),
        Err(EvidenceError::ByteCountMismatch {
            file_size: 100,
            recovered: u64::MAX,
            missing: 10
        })
    );
}

/// The documented way to handle an untrusted size that contradicts the content.
#[test]
fn contradicted_unconfirmed_size_can_be_reassessed_as_unknown() {
    let evidence = RecoveryEvidence {
        size: FileSize::Unconfirmed(80),
        ..complete()
    };
    assert!(matches!(
        evidence.clone().assess(),
        Err(EvidenceError::ByteCountMismatch { .. })
    ));
    assert_eq!(
        assess(RecoveryEvidence {
            size: FileSize::Unknown,
            ..evidence
        }),
        Ok((
            RecoveryStatus::RecoveredUnverified,
            OutcomeReason::SizeNotConfirmed
        ))
    );
}

#[test]
fn status_identifiers_are_stable() {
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
