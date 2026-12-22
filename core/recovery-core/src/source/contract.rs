//! Shared contract test for every kind of source.
//!
//! Each [`SourceBackend`](crate::SourceBackend) should have a test that calls
//! [`verify`] on a source with known synthetic contents.

use std::error::Error;
use std::fmt;

use super::length_of;
use crate::{SourceError, SourceReader};

/// Marks buffer bytes that a read has not touched.
const UNTOUCHED: u8 = 0xEE;

/// A way in which a source broke the [`SourceReader`] contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ContractViolation {
    /// The reported size differs from the size of the known contents.
    WrongSize,
    /// A valid read failed.
    ValidReadFailed {
        /// Offset of the read.
        offset: u64,
        /// Length of the read.
        length: u64,
    },
    /// A read succeeded but delivered something other than the known contents.
    WrongData {
        /// Offset of the read.
        offset: u64,
        /// Length of the read.
        length: u64,
    },
    /// An invalid read did not fail with the expected error.
    InvalidReadNotRejected {
        /// Offset of the read.
        offset: u64,
        /// Length of the read.
        length: u64,
    },
    /// A rejected read changed the caller's buffer.
    BufferChangedByRejectedRead {
        /// Offset of the read.
        offset: u64,
        /// Length of the read.
        length: u64,
    },
}

impl fmt::Display for ContractViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "source reader contract violated: {self:?}")
    }
}

impl Error for ContractViolation {}

/// Checks `source` against its known contents, `expected`.
///
/// Covers the reported size, reads at and around both ends, empty reads,
/// rejection of out-of-bounds and overflowing ranges, and that the contents
/// are the same after all reads. `expected` should be small and synthetic, with
/// bytes that differ from their neighbours. Unreadable areas are not covered.
///
/// # Errors
///
/// The first [`ContractViolation`] found.
pub fn verify(source: &dyn SourceReader, expected: &[u8]) -> Result<(), ContractViolation> {
    let size = length_of(expected);
    if source.size() != size {
        return Err(ContractViolation::WrongSize);
    }

    let length = expected.len();
    let middle = length / 2;
    let points = [
        0,
        1,
        middle,
        middle.saturating_add(1),
        length.saturating_sub(1),
        length,
    ];
    for start in points {
        for end in points {
            if let Some(bytes) = expected.get(start..end) {
                check_valid(source, start as u64, bytes)?;
            }
        }
    }

    for (offset, length) in [
        (size, 1),
        (size.saturating_add(1), 0),
        (size.saturating_sub(1), 2),
        (0, length.saturating_add(1)),
        (u64::MAX, 0),
        (u64::MAX, 1),
        (u64::MAX, 2),
    ] {
        check_rejected(source, offset, length)?;
    }

    // Repeating the full read shows that nothing above changed the source.
    check_valid(source, 0, expected)
}

fn check_valid(
    source: &dyn SourceReader,
    offset: u64,
    expected: &[u8],
) -> Result<(), ContractViolation> {
    let length = length_of(expected);
    let mut buffer = vec![UNTOUCHED; expected.len()];
    source
        .read_exact_at(offset, &mut buffer)
        .map_err(|_| ContractViolation::ValidReadFailed { offset, length })?;
    if buffer == expected {
        Ok(())
    } else {
        Err(ContractViolation::WrongData { offset, length })
    }
}

fn check_rejected(
    source: &dyn SourceReader,
    offset: u64,
    length: usize,
) -> Result<(), ContractViolation> {
    let mut buffer = vec![UNTOUCHED; length];
    let result = source.read_exact_at(offset, &mut buffer);

    let length = length_of(&buffer);
    let expected = if offset.checked_add(length).is_none() {
        SourceError::RangeOverflow { offset, length }
    } else {
        SourceError::OutOfBounds {
            offset,
            length,
            source_size: source.size(),
        }
    };
    if result != Err(expected) {
        return Err(ContractViolation::InvalidReadNotRejected { offset, length });
    }
    if buffer.iter().any(|&byte| byte != UNTOUCHED) {
        return Err(ContractViolation::BufferChangedByRejectedRead { offset, length });
    }
    Ok(())
}
