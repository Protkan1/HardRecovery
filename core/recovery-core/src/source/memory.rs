use std::fmt;
use std::io;

use super::length_of;
use crate::{SourceBackend, SourceRange};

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

    /// Returns the bytes in `range`, or `None` if it is not addressable.
    fn slice(&self, range: SourceRange) -> Option<&[u8]> {
        let start = usize::try_from(range.offset()).ok()?;
        let end = usize::try_from(range.end()).ok()?;
        self.data.get(start..end)
    }
}

/// Prints the size only, so that source contents cannot leak into logs.
impl fmt::Debug for MemorySource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MemorySource")
            .field("size", &self.total_size())
            .finish_non_exhaustive()
    }
}

impl SourceBackend for MemorySource {
    fn total_size(&self) -> u64 {
        length_of(&self.data)
    }

    fn read_range(&self, range: SourceRange, buffer: &mut [u8]) -> Result<(), io::ErrorKind> {
        match self.slice(range) {
            // `copy_from_slice` panics on different lengths, so check first.
            Some(bytes) if bytes.len() == buffer.len() => {
                buffer.copy_from_slice(bytes);
                Ok(())
            }
            _ => Err(io::ErrorKind::InvalidInput),
        }
    }
}
