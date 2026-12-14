//! Behaviour of `SourceReader` through the public API, on synthetic data only.

use std::io::ErrorKind;

use hardrecovery_core::{MemorySource, SourceError, SourceRange, SourceReader};

/// Marks buffer bytes that a read has not touched.
const UNTOUCHED: u8 = 0xEE;

/// Synthetic data in which neighbouring bytes always differ.
fn pattern(length: u8) -> Vec<u8> {
    (0..length).collect()
}

fn read(source: &dyn SourceReader, offset: u64, length: usize) -> Result<Vec<u8>, SourceError> {
    let mut buffer = vec![UNTOUCHED; length];
    source.read_exact_at(offset, &mut buffer).map(|()| buffer)
}

#[test]
fn reads_start_middle_end_and_whole_source() {
    let source = MemorySource::new(pattern(16));
    assert_eq!(source.size(), 16);
    assert_eq!(read(&source, 0, 4), Ok(vec![0, 1, 2, 3]));
    assert_eq!(read(&source, 6, 3), Ok(vec![6, 7, 8]));
    assert_eq!(read(&source, 15, 1), Ok(vec![15]));
    assert_eq!(read(&source, 0, 16), Ok(pattern(16)));
}

#[test]
fn empty_source_allows_only_the_empty_read() {
    let source = MemorySource::new([]);
    assert_eq!(source.size(), 0);
    assert_eq!(read(&source, 0, 0), Ok(vec![]));
    assert_eq!(
        read(&source, 0, 1),
        Err(SourceError::OutOfBounds {
            offset: 0,
            length: 1,
            source_size: 0
        })
    );
}

#[test]
fn zero_length_read_is_valid_up_to_the_end_only() {
    let source = MemorySource::new(pattern(8));
    for offset in 0..=8 {
        assert_eq!(read(&source, offset, 0), Ok(vec![]));
    }
    assert_eq!(
        read(&source, 9, 0),
        Err(SourceError::OutOfBounds {
            offset: 9,
            length: 0,
            source_size: 8
        })
    );
}

#[test]
fn rejected_reads_leave_the_buffer_unchanged() {
    let source = MemorySource::new(pattern(8));
    let cases = [
        // Offset outside the source.
        (
            8,
            SourceError::OutOfBounds {
                offset: 8,
                length: 4,
                source_size: 8,
            },
        ),
        (
            u64::MAX - 4,
            SourceError::OutOfBounds {
                offset: u64::MAX - 4,
                length: 4,
                source_size: 8,
            },
        ),
        // Starts inside the source but runs past its end.
        (
            5,
            SourceError::OutOfBounds {
                offset: 5,
                length: 4,
                source_size: 8,
            },
        ),
        // The end of the range does not fit in 64 bits.
        (
            u64::MAX - 3,
            SourceError::RangeOverflow {
                offset: u64::MAX - 3,
                length: 4,
            },
        ),
        (
            u64::MAX,
            SourceError::RangeOverflow {
                offset: u64::MAX,
                length: 4,
            },
        ),
    ];
    for (offset, expected) in cases {
        let mut buffer = [UNTOUCHED; 4];
        assert_eq!(source.read_exact_at(offset, &mut buffer), Err(expected));
        assert_eq!(buffer, [UNTOUCHED; 4]);
    }
}

/// Uses every 8-byte window of hostile data as an offset, as a parser reading
/// a corrupted on-disk pointer would.
#[test]
fn offsets_taken_from_corrupt_data_never_panic() {
    let mut data = vec![0xFF; 16];
    data.extend([0; 16]);
    data.extend(pattern(64).iter().map(|byte| byte.wrapping_mul(151)));
    data.extend([0x80, 0, 0, 0, 0, 0, 0, 0, 0x7F]);
    let source = MemorySource::new(data.clone());

    let mut accepted = 0_u32;
    let mut rejected = 0_u32;
    for window in data.windows(8) {
        let mut raw = [0; 8];
        raw.copy_from_slice(window);
        for offset in [u64::from_le_bytes(raw), u64::from_be_bytes(raw)] {
            for length in [0, 1, 7, 4096] {
                let in_bounds = u128::from(offset)
                    .checked_add(length as u128)
                    .is_some_and(|end| end <= data.len() as u128);
                assert_eq!(read(&source, offset, length).is_ok(), in_bounds);
                if in_bounds {
                    accepted = accepted.saturating_add(1);
                } else {
                    rejected = rejected.saturating_add(1);
                }
            }
        }
    }
    // Both outcomes must occur, otherwise the test proves nothing.
    assert!(accepted > 0 && rejected > 0);
}

#[test]
fn source_data_is_unchanged_after_reads() {
    let original = pattern(32);
    let source = MemorySource::new(original.clone());

    for offset in 0..40 {
        for length in 0..40 {
            if let Ok(mut bytes) = read(&source, offset, length) {
                // Changing the returned copy must not reach the source.
                bytes.fill(UNTOUCHED);
            }
        }
    }

    assert_eq!(source.size(), 32);
    assert_eq!(read(&source, 0, 32), Ok(original));
}

#[test]
fn one_source_can_be_read_from_several_threads() {
    let source = MemorySource::new(pattern(64));
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| assert_eq!(read(&source, 0, 64), Ok(pattern(64))));
        }
    });
}

#[test]
fn debug_output_does_not_expose_source_contents() {
    let source = MemorySource::new(*b"SYNTHETIC");
    assert_eq!(format!("{source:?}"), "MemorySource { size: 9, .. }");
}

/// Simulates a source with one unreadable byte.
struct BadByteSource {
    inner: MemorySource,
    bad_offset: u64,
}

impl SourceReader for BadByteSource {
    fn size(&self) -> u64 {
        self.inner.size()
    }

    fn read_exact_at(&self, offset: u64, buffer: &mut [u8]) -> Result<(), SourceError> {
        let range = SourceRange::new(offset, buffer.len() as u64, self.size())?;
        if (range.offset()..range.end()).contains(&self.bad_offset) {
            return Err(SourceError::ReadFailed {
                offset: range.offset(),
                length: range.length(),
                kind: ErrorKind::Other,
            });
        }
        self.inner.read_exact_at(offset, buffer)
    }
}

#[test]
fn unreadable_data_is_reported_and_the_rest_stays_readable() {
    let source = BadByteSource {
        inner: MemorySource::new(pattern(8)),
        bad_offset: 4,
    };
    let error = SourceError::ReadFailed {
        offset: 2,
        length: 4,
        kind: ErrorKind::Other,
    };
    assert_eq!(read(&source, 2, 4), Err(error));
    assert_eq!(
        error.to_string(),
        "failed to read 4 bytes at offset 2: other error"
    );
    assert_eq!(read(&source, 0, 4), Ok(vec![0, 1, 2, 3]));
    assert_eq!(read(&source, 5, 3), Ok(vec![5, 6, 7]));
}
