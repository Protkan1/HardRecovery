//! Platform-independent core of the HardRecovery engine.
//!
//! The core makes no operating system calls. It sees a source only through
//! [`SourceReader`], which can read bytes but offers no way to write them.

mod error;
mod range;
mod source;
mod status;

pub use error::SourceError;
pub use range::SourceRange;
pub use source::{MemorySource, SourceReader};
pub use status::{CheckResult, RecoveryEvidence, RecoveryStatus};
