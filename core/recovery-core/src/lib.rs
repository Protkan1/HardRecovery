//! Platform-independent core of the HardRecovery engine.
//!
//! The core makes no operating system calls. It sees a source only through
//! [`SourceReader`], which can read bytes but offers no way to write them.

mod error;
mod outcome;
mod range;
mod source;

pub use error::SourceError;
pub use outcome::{
    CheckFailure, CheckResult, EvidenceError, FileSize, MissingCause, MissingRange, MissingRanges,
    OutcomeReason, RecoveryEvidence, RecoveryOutcome, RecoveryStatus,
};
pub use range::SourceRange;
pub use source::contract;
pub use source::{MemorySource, SourceBackend, SourceReader};
