use super::EvidenceError;

/// Why a range of a file is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MissingCause {
    /// The source reported a read error.
    Unreadable,
    /// The location now holds other data.
    Overwritten,
    /// The data was read but is damaged beyond use.
    Damaged,
    /// The location of the data is unknown.
    NotLocated,
}

/// A part of a file that was not recovered.
///
/// Offsets count from the start of the file, not of the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MissingRange {
    offset: u64,
    /// `None` if the range runs to an unknown end of the file.
    length: Option<u64>,
    cause: MissingCause,
}

impl MissingRange {
    /// Creates a range of known length.
    ///
    /// # Errors
    ///
    /// [`EvidenceError::EmptyRange`] if `length` is zero, and
    /// [`EvidenceError::RangeOverflow`] if the end does not fit in 64 bits.
    pub fn new(offset: u64, length: u64, cause: MissingCause) -> Result<Self, EvidenceError> {
        if length == 0 {
            return Err(EvidenceError::EmptyRange);
        }
        offset
            .checked_add(length)
            .ok_or(EvidenceError::RangeOverflow)?;
        Ok(Self {
            offset,
            length: Some(length),
            cause,
        })
    }

    /// Creates a range from `offset` to the end of a file whose size is
    /// unknown, for example a file cut off by the end of the source.
    #[must_use]
    pub fn to_unknown_end(offset: u64, cause: MissingCause) -> Self {
        Self {
            offset,
            length: None,
            cause,
        }
    }

    /// First missing byte.
    #[must_use]
    pub fn offset(&self) -> u64 {
        self.offset
    }

    /// Number of missing bytes, or `None` if unknown.
    #[must_use]
    pub fn length(&self) -> Option<u64> {
        self.length
    }

    /// Why the range is missing.
    #[must_use]
    pub fn cause(&self) -> MissingCause {
        self.cause
    }

    /// Offset just past the range, or `None` if unknown.
    fn end(&self) -> Option<u64> {
        self.offset.checked_add(self.length?)
    }
}

/// The missing ranges of one file, sorted and without overlaps.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MissingRanges(Vec<MissingRange>);

impl MissingRanges {
    /// Sorts `ranges` by offset and checks them. An empty list means that
    /// nothing is known to be missing.
    ///
    /// # Errors
    ///
    /// [`EvidenceError::OverlappingRanges`] if two ranges overlap, including
    /// any range that follows one with an unknown end.
    pub fn new(mut ranges: Vec<MissingRange>) -> Result<Self, EvidenceError> {
        ranges.sort_by_key(MissingRange::offset);
        let ordered = ranges
            .iter()
            .zip(ranges.iter().skip(1))
            .all(|(range, next)| range.end().is_some_and(|end| end <= next.offset));
        if ordered {
            Ok(Self(ranges))
        } else {
            Err(EvidenceError::OverlappingRanges)
        }
    }

    /// The ranges in ascending order.
    #[must_use]
    pub fn as_slice(&self) -> &[MissingRange] {
        &self.0
    }

    /// Whether no range is known to be missing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Checks that all ranges lie inside a file of `size` bytes and returns
    /// the number of missing bytes.
    pub(super) fn total_within(&self, size: u64) -> Result<u64, EvidenceError> {
        self.0.iter().try_fold(0_u64, |total, range| {
            let (Some(length), Some(end)) = (range.length, range.end()) else {
                return Err(EvidenceError::UnknownEndWithKnownSize);
            };
            if end > size {
                return Err(EvidenceError::RangeOutsideFile);
            }
            total
                .checked_add(length)
                .ok_or(EvidenceError::RangeOverflow)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAUSE: MissingCause = MissingCause::Unreadable;

    fn ranges(list: &[(u64, u64)]) -> Result<MissingRanges, EvidenceError> {
        let ranges: Result<Vec<_>, _> = list
            .iter()
            .map(|&(offset, length)| MissingRange::new(offset, length, CAUSE))
            .collect();
        MissingRanges::new(ranges?)
    }

    #[test]
    fn rejects_empty_and_overflowing_ranges() {
        assert_eq!(
            MissingRange::new(5, 0, CAUSE),
            Err(EvidenceError::EmptyRange)
        );
        assert_eq!(
            MissingRange::new(u64::MAX, 1, CAUSE),
            Err(EvidenceError::RangeOverflow)
        );
        assert!(MissingRange::new(0, u64::MAX, CAUSE).is_ok());
    }

    #[test]
    fn sorts_ranges_and_accepts_adjacent_ones() {
        let offsets = ranges(&[(8, 2), (0, 4), (4, 4)])
            .map(|r| r.0.iter().map(MissingRange::offset).collect::<Vec<_>>());
        assert_eq!(offsets, Ok(vec![0, 4, 8]));
    }

    #[test]
    fn rejects_overlapping_ranges() {
        for list in [&[(0, 5), (4, 2)], &[(3, 1), (3, 1)], &[(2, 1), (0, 9)]] {
            assert_eq!(ranges(list), Err(EvidenceError::OverlappingRanges));
        }
    }

    #[test]
    fn nothing_may_follow_a_range_with_an_unknown_end() {
        let open = MissingRange::to_unknown_end(10, CAUSE);
        let before = MissingRange::new(0, 10, CAUSE);
        let after = MissingRange::new(20, 1, CAUSE);
        assert!(before.is_ok_and(|range| MissingRanges::new(vec![open, range]).is_ok()));
        assert!(after.is_ok_and(|range| {
            MissingRanges::new(vec![open, range]) == Err(EvidenceError::OverlappingRanges)
        }));
    }
}
