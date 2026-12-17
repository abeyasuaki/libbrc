//! Truncated and corrupted input: no panic, and consistent results.
//!
//! The random mutations stand in for coverage-guided fuzzing, which needs a
//! nightly toolchain; they run with `cargo test` on stable.

mod common;

use brc::{End, Error, Located, Reader, Record, parse};
use common::{File, START_TICKS, TAG_DTC, TAG_GPS, TAG_SENSOR_DEF, TAG_VALUE};

/// A file with every record kind, a long name and non-ASCII text.
fn rich_file() -> File {
    File::with_header(2, "JT123", "私の自動車", "Generic OBD-II", "OBDLink LX", START_TICKS)
        .sensor_def(0, "電圧 (ELM327)", "電圧", 10)
        .value(13.2620031, 0, 14.3)
        .sensor_def(16_435_090, &"長".repeat(50), "HV Battery current", 59)
        .value(13.3, 16_435_090, -12.5)
        .gps(18.7, 35.0, 139.0)
        .value(18.8, 816, 167.0)
        .dtc(START_TICKS + 1, r#"{"code":"P0100"}"#)
        .value(13.27, 0, f64::INFINITY)
        .gps(19.7, 35.001, 139.001)
}

/// Reads all records and how reading ended.
fn read(data: &[u8]) -> Result<(Vec<Located<Record>>, End), Error> {
    let (_, mut reader) = Reader::new(data)?;
    let records = reader.by_ref().collect();
    Ok((records, *reader.end().unwrap()))
}

fn record_end(record: &Located<Record>) -> u64 {
    record.offset + u64::from(record.len)
}

#[test]
fn truncation_at_every_byte_keeps_the_complete_records() {
    let file = rich_file();
    let (all, _) = read(file.bytes()).unwrap();
    let header_len = all[0].offset;

    for cut in 0..=file.len() {
        let prefix = &file.bytes()[..cut];
        let cut = cut as u64;
        match read(prefix) {
            Err(Error::Empty) => assert_eq!(cut, 0),
            Err(Error::TruncatedHeader) => assert!(cut < header_len, "cut {cut}"),
            Err(error) => panic!("cut {cut}: {error}"),
            Ok((records, end)) => {
                let expected: Vec<_> =
                    all.iter().filter(|r| record_end(r) <= cut).cloned().collect();
                let boundary = expected.last().map_or(header_len, record_end);
                assert_eq!(records, expected, "cut {cut}");
                let expected_end = if cut == boundary {
                    End::Complete
                } else {
                    End::Truncated { offset: boundary }
                };
                assert_eq!(end, expected_end, "cut {cut}");
                assert_eq!(parse(prefix).unwrap().end(), &end, "cut {cut}");
            }
        }
    }
}

/// xorshift64*: a small deterministic generator, so failures reproduce.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn byte(&mut self) -> u8 {
        self.next() as u8
    }
}

/// Applies one random change.
fn mutate(rng: &mut Rng, data: &mut Vec<u8>) {
    let pos = rng.below(data.len() + 1);
    match rng.below(6) {
        0 if pos < data.len() => data[pos] ^= 1 << rng.below(8),
        1 if pos < data.len() => data[pos] = rng.byte(),
        2 => {
            let bytes: Vec<u8> = (0..1 + rng.below(8)).map(|_| rng.byte()).collect();
            data.splice(pos..pos, bytes);
        }
        3 => {
            let end = (pos + 1 + rng.below(16)).min(data.len());
            data.drain(pos..end);
        }
        4 => {
            let tags = [TAG_SENSOR_DEF, TAG_VALUE, TAG_GPS, TAG_DTC];
            let tag = tags[rng.below(tags.len())].to_le_bytes();
            let end = (pos + 4).min(data.len());
            data.splice(pos..end, tag);
        }
        _ => {
            // A string length prefix that is long, huge or malformed.
            let prefix: &[u8] = match rng.below(3) {
                0 => &[0x80, 0x01],
                1 => &[0xFF, 0xFF, 0xFF, 0xFF, 0x07],
                _ => &[0x80, 0x80, 0x80, 0x80, 0x80, 0x01],
            };
            data.splice(pos..pos, prefix.iter().copied());
        }
    }
}

/// Checks that reading `data` is consistent, whatever it holds.
fn check(data: &[u8]) {
    let Ok((records, end)) = read(data) else {
        assert!(parse(data).is_err());
        return;
    };
    let len = data.len() as u64;
    for pair in records.windows(2) {
        assert_eq!(record_end(&pair[0]), pair[1].offset);
    }
    let next = records.last().map(record_end);
    match end {
        End::Complete => assert!(next.is_none_or(|next| next == len)),
        End::Truncated { offset } | End::Malformed { offset } | End::UnknownTag { offset, .. } => {
            assert!(offset < len);
            assert!(next.is_none_or(|next| next == offset));
        }
        other => panic!("unexpected end {other:?}"),
    }

    let recording = parse(data).unwrap();
    assert_eq!(recording.end(), &end);
    let count = |f: fn(&Record) -> bool| records.iter().filter(|r| f(&r.item)).count();
    let values: usize = recording.channels().iter().map(|c| c.value.len()).sum();
    assert_eq!(values, count(|r| matches!(r, Record::Value { .. })));
    assert_eq!(
        recording.gps().map_or(0, |gps| gps.t.len()),
        count(|r| matches!(r, Record::Gps { .. }))
    );
    assert_eq!(recording.dtcs().len(), count(|r| matches!(r, Record::Dtc { .. })));
    for channel in recording.channels() {
        assert_eq!(channel.t.len(), channel.value.len());
        assert_eq!(recording.channel(channel.id).map(|c| c.id), Some(channel.id));
    }
}

#[test]
fn random_mutations_never_break_the_reader() {
    let base = rich_file().bytes().to_vec();
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    for _ in 0..20_000 {
        let mut data = base.clone();
        for _ in 0..1 + rng.below(4) {
            mutate(&mut rng, &mut data);
        }
        check(&data);
    }
}

#[test]
fn random_records_after_a_valid_header_never_break_the_reader() {
    let header = File::new().bytes().to_vec();
    let mut rng = Rng(0x0123_4567_89AB_CDEF);
    for _ in 0..5_000 {
        let mut data = header.clone();
        for _ in 0..rng.below(64) {
            if rng.below(4) == 0 {
                let tags = [TAG_SENSOR_DEF, TAG_VALUE, TAG_GPS, TAG_DTC];
                data.extend_from_slice(&tags[rng.below(tags.len())].to_le_bytes());
            } else {
                data.push(rng.byte());
            }
        }
        check(&data);
    }
}
