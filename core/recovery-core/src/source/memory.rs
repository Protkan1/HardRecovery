use std::fmt;
use std::io;

use crate::{SourceError, SourceRange, SourceReader};

// Makes the `usize` to `u64` conversions below lossless on every target.
const _: () = assert!(usize::BITS <= u64::BITS);

/// A source held entirely in memory, intended for synthetic test data.
///
/// The data cannot be changed after construction.
pub struct MemorySource {
    data: Box<[u8]>,
}

impl MemorySource {
    /// Creates a source that contains `data`.
    #[must_use]
    pub fn new(data: impl Into<Box<[u8]>>) -> Self {
        Self { data: data.into() }
    }
}

/// Prints the size only, so that source contents cannot leak into logs.
impl fmt::Debug for MemorySource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MemorySource")
            .field("size", &self.size())
            .finish_non_exhaustive()
    }
}

impl SourceReader for MemorySource {
    fn size(&self) -> u64 {
        self.data.len() as u64
    }

    fn read_exact_at(&self, offset: u64, buffer: &mut [u8]) -> Result<(), SourceError> {
        let range = SourceRange::new(offset, buffer.len() as u64, self.size())?;
        let bytes = self.slice(range).ok_or(SourceError::ReadFailed {
            offset: range.offset(),
            length: range.length(),
            kind: io::ErrorKind::InvalidInput,
        })?;
        buffer.copy_from_slice(bytes);
        Ok(())
    }
}

impl MemorySource {
    /// Returns exactly `range.length()` bytes, or `None` if the range is not
    /// addressable.
    fn slice(&self, range: SourceRange) -> Option<&[u8]> {
        let start = usize::try_from(range.offset()).ok()?;
        let end = usize::try_from(range.end()).ok()?;
        self.data.get(start..end)
    }
}
