use std::error::Error;
use std::fmt;
use std::io;

/// Reasons a read from a source can fail.
///
/// Errors carry only numbers and an error kind. They never contain source
/// data, file names or paths, so they are safe to log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceError {
    /// `offset + length` does not fit in 64 bits.
    RangeOverflow {
        /// Requested start offset in bytes.
        offset: u64,
        /// Requested length in bytes.
        length: u64,
    },
    /// The requested range is not entirely inside the source.
    OutOfBounds {
        /// Requested start offset in bytes.
        offset: u64,
        /// Requested length in bytes.
        length: u64,
        /// Size of the source in bytes.
        source_size: u64,
    },
    /// The range is valid, but the source could not deliver it, for example
    /// because of a bad sector.
    ReadFailed {
        /// Requested start offset in bytes.
        offset: u64,
        /// Requested length in bytes.
        length: u64,
        /// Category of the underlying failure.
        kind: io::ErrorKind,
    },
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RangeOverflow { offset, length } => {
                write!(f, "range at offset {offset} with length {length} overflows")
            }
            Self::OutOfBounds {
                offset,
                length,
                source_size,
            } => write!(
                f,
                "range at offset {offset} with length {length} is outside the source of {source_size} bytes"
            ),
            Self::ReadFailed {
                offset,
                length,
                kind,
            } => write!(
                f,
                "failed to read {length} bytes at offset {offset}: {kind}"
            ),
        }
    }
}

impl Error for SourceError {}
