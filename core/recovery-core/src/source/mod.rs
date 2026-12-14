mod memory;

pub use memory::MemorySource;

use crate::SourceError;

/// Read-only access to the bytes of a recovery source.
///
/// This trait is the core's only view of a source. It deliberately has no
/// method that writes, truncates, locks or otherwise changes the source, and
/// none may be added. Reading takes `&self`, so one source can be shared
/// between threads.
///
/// # Contract for implementations
///
/// - Validate every request with [`SourceRange::new`](crate::SourceRange::new)
///   before touching the source. Offsets may come from corrupted data.
/// - Never panic because of the requested offset or length.
/// - Never change the source.
/// - Never report success unless the whole buffer was filled with source
///   data. Unreadable bytes must not be silently replaced, for example by
///   zeros.
pub trait SourceReader: Send + Sync {
    /// Size of the source in bytes.
    fn size(&self) -> u64;

    /// Fills `buffer` with the bytes starting at `offset`.
    ///
    /// The read is all or nothing. An empty `buffer` succeeds at any offset up
    /// to and including [`size`](Self::size). The caller owns the buffer, so a
    /// forged length never causes an allocation here.
    ///
    /// # Errors
    ///
    /// - [`SourceError::RangeOverflow`] or [`SourceError::OutOfBounds`] if the
    ///   range is invalid. `buffer` is left unchanged.
    /// - [`SourceError::ReadFailed`] if the source cannot deliver the range.
    ///   The contents of `buffer` are then unspecified and must not be used.
    fn read_exact_at(&self, offset: u64, buffer: &mut [u8]) -> Result<(), SourceError>;
}
