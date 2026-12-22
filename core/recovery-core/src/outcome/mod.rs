//! How the result of recovering one file is derived and reported.

mod evidence;
mod missing;
mod status;

pub use evidence::{EvidenceError, FileSize, RecoveryEvidence, RecoveryOutcome};
pub use missing::{MissingCause, MissingRange, MissingRanges};
pub use status::{CheckFailure, CheckResult, OutcomeReason, RecoveryStatus};
