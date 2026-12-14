pub mod contract;
mod memory;

use std::io;

pub use memory::MemorySource;

use crate::{SourceError, SourceRange};

/// Read-only access to the bytes of a recovery source.
///
/// This trait is the core's only view of a source. It deliberately has no
/// method that writes, truncates, locks or otherwise changes the source, and
/// none may be added. Reading takes `&self`, so one source can be shared
/// between threads.
///
/// The trait cannot be implemented directly. Every [`SourceBackend`] gets it
/// automatically, so the bounds checks in
/// [`read_exact_at`](Self::read_exact_at) cannot be skipped or replaced:
///
/// ```compile_fail,E0277
/// use hardrecovery_core::{SourceError, SourceReader};
///
/// struct Unchecked;
///
/// impl SourceReader for Unchecked {
///     fn size(&self) -> u64 {
///         0
///     }
///     fn read_exact_at(&self, _: u64, _: &mut [u8]) -> Result<(), SourceError> {
///         Ok(())
///     }
/// }
/// ```
pub trait SourceReader: Send + Sync + sealed::Sealed {
    /// Size of the source in bytes.
    fn size(&self) -> u64;

    /// Fills `buffer` with the bytes starting at `offset`.
    ///
    /// The read is all or nothing. An empty `buffer` succeeds at any offset up
    /// to and including [`size`](Self::size). The caller owns the buffer, so a
    /// forged length never causes an allocation here.
    ///
    /// **After any error, `buffer` does not contain valid source data.** It may
    /// hold old contents, part of the requested bytes or filler. It must not be
    /// parsed, counted as recovered or written to an output.
    ///
    /// # Errors
    ///
    /// - [`SourceError::RangeOverflow`] or [`SourceError::OutOfBounds`] if the
    ///   range is invalid. The source is not read and `buffer` keeps its old
    ///   contents.
    /// - [`SourceError::ReadFailed`] if the source cannot deliver the whole
    ///   range. The contents of `buffer` are then unspecified.
    fn read_exact_at(&self, offset: u64, buffer: &mut [u8]) -> Result<(), SourceError>;
}

/// The part of a source that differs between kinds of sources.
///
/// Implement this trait to add a source. Code that uses a source works with
/// [`SourceReader`] instead.
///
/// # Contract for implementations
///
/// - Never change the source.
/// - Never panic, whatever range is requested.
/// - Return `Ok` only if the whole buffer was filled with source data.
///   Unreadable bytes must be reported as an error, not replaced by filler
///   such as zeros.
///
/// # Risk: the core trusts the backend
///
/// The core checks the requested range, but it cannot tell whether the
/// delivered bytes are genuine. A backend that breaks this contract, for example
/// by returning `Ok` for bytes it could not read, can make lost content look
/// recovered. Test every implementation with [`contract::verify`] and review how
/// it handles read errors, which that test does not cover.
pub trait SourceBackend: Send + Sync {
    /// Size of the source in bytes. Must not change while the source is open.
    fn total_size(&self) -> u64;

    /// Fills `buffer` with the bytes in `range`.
    ///
    /// The range has been checked against [`total_size`](Self::total_size), and
    /// `buffer` is exactly `range.length()` bytes long.
    ///
    /// # Errors
    ///
    /// The kind of failure, if the whole range cannot be delivered.
    fn read_range(&self, range: SourceRange, buffer: &mut [u8]) -> Result<(), io::ErrorKind>;
}

impl<T: SourceBackend + ?Sized> SourceReader for T {
    fn size(&self) -> u64 {
        self.total_size()
    }

    fn read_exact_at(&self, offset: u64, buffer: &mut [u8]) -> Result<(), SourceError> {
        let range = SourceRange::new(offset, length_of(buffer), self.total_size())?;
        self.read_range(range, buffer)
            .map_err(|kind| SourceError::ReadFailed {
                offset: range.offset(),
                length: range.length(),
                kind,
            })
    }
}

mod sealed {
    /// Prevents implementations of `SourceReader` that bypass `SourceBackend`.
    pub trait Sealed {}

    impl<T: super::SourceBackend + ?Sized> Sealed for T {}
}

// Makes the `usize` to `u64` conversion below lossless on every target.
const _: () = assert!(usize::BITS <= u64::BITS);

fn length_of(bytes: &[u8]) -> u64 {
    bytes.len() as u64
}
