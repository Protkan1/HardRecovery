use crate::SourceError;

/// A byte range that has been checked against the size of a source.
///
/// Only the core can create one, and it does so in
/// [`SourceReader::read_exact_at`](crate::SourceReader::read_exact_at). A
/// [`SourceBackend`](crate::SourceBackend) that receives a range can therefore
/// rely on it not overflowing and lying inside the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceRange {
    offset: u64,
    length: u64,
    end: u64,
}

impl SourceRange {
    /// Checks `length` bytes at `offset` against a source of `source_size`
    /// bytes.
    ///
    /// An empty range is valid at any offset up to and including
    /// `source_size`.
    ///
    /// Fails with [`SourceError::RangeOverflow`] if the end does not fit in 64
    /// bits, and with [`SourceError::OutOfBounds`] if the end is past the end
    /// of the source.
    pub(crate) fn new(offset: u64, length: u64, source_size: u64) -> Result<Self, SourceError> {
        let end = offset
            .checked_add(length)
            .ok_or(SourceError::RangeOverflow { offset, length })?;
        if end > source_size {
            return Err(SourceError::OutOfBounds {
                offset,
                length,
                source_size,
            });
        }
        Ok(Self {
            offset,
            length,
            end,
        })
    }

    /// First byte of the range.
    #[must_use]
    pub fn offset(&self) -> u64 {
        self.offset
    }

    /// Number of bytes in the range.
    #[must_use]
    pub fn length(&self) -> u64 {
        self.length
    }

    /// Offset just past the last byte of the range.
    #[must_use]
    pub fn end(&self) -> u64 {
        self.end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_range_up_to_the_exact_end() {
        let range = SourceRange::new(4, 6, 10);
        assert_eq!(
            range.map(|r| (r.offset(), r.length(), r.end())),
            Ok((4, 6, 10))
        );
    }

    #[test]
    fn accepts_the_largest_possible_range() {
        assert_eq!(
            SourceRange::new(0, u64::MAX, u64::MAX).map(|r| r.end()),
            Ok(u64::MAX)
        );
    }

    #[test]
    fn rejects_one_byte_past_the_end() {
        assert_eq!(
            SourceRange::new(4, 7, 10),
            Err(SourceError::OutOfBounds {
                offset: 4,
                length: 7,
                source_size: 10
            })
        );
    }

    #[test]
    fn reports_overflow_instead_of_wrapping() {
        for (offset, length) in [(u64::MAX, 1), (1, u64::MAX), (u64::MAX, u64::MAX)] {
            assert_eq!(
                SourceRange::new(offset, length, u64::MAX),
                Err(SourceError::RangeOverflow { offset, length })
            );
        }
    }

    /// Compares every combination of boundary values with a 128-bit model
    /// that cannot overflow.
    #[test]
    fn matches_wide_arithmetic_at_boundaries() {
        let values = [
            0,
            1,
            2,
            511,
            512,
            513,
            u64::from(u32::MAX),
            1 << 32,
            i64::MAX as u64,
            1 << 63,
            u64::MAX - 1,
            u64::MAX,
        ];
        for offset in values {
            for length in values {
                for size in values {
                    let end = u128::from(offset).checked_add(u128::from(length));
                    let expected = end.is_some_and(|end| end <= u128::from(size));
                    assert_eq!(
                        SourceRange::new(offset, length, size).is_ok(),
                        expected,
                        "offset {offset}, length {length}, size {size}"
                    );
                }
            }
        }
    }
}
