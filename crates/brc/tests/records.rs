//! Decoding records with `Reader`.

mod common;

use std::assert_matches;

use brc::{Diagnostic, DiagnosticKind, End, Located, Reader, Record};
use common::{File, HEADER_VECTOR, START_NS, START_TICKS};

/// Offset of the first record in files built with `File::new`.
const FIRST: u64 = HEADER_VECTOR.len() as u64;

/// Reads all records and returns them with how reading ended.
fn read(data: &[u8]) -> (Vec<Located<Record>>, End, Vec<Diagnostic>) {
    let (_, mut reader) = Reader::new(data).unwrap();
    let records: Vec<_> = reader.by_ref().collect();
    let end = *reader.end().unwrap();
    (records, end, reader.diagnostics().to_vec())
}

#[test]
fn reads_the_sensor_def_test_vector() {
    // Format spec 4.2: "電圧 (ELM327)" is 15 bytes.
    let name = [
        0x0F, 0xE9, 0x9B, 0xBB, 0xE5, 0x9C, 0xA7, 0x20, 0x28, 0x45, 0x4C, 0x4D, 0x33, 0x32, 0x37,
        0x29,
    ];
    let data = File::new()
        .raw(&[0x90, 0x61, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x00])
        .raw(&name)
        .raw(&name)
        .raw(&[0x0A, 0x00, 0x00, 0x00]);
    let (records, end, diagnostics) = read(data.bytes());
    assert_eq!(
        records,
        [Located {
            offset: FIRST,
            len: 44,
            item: Record::SensorDef {
                id: 0,
                name: "電圧 (ELM327)".into(),
                short_name: "電圧 (ELM327)".into(),
                unit_code: 10,
            },
        }]
    );
    assert_eq!(end, End::Complete);
    assert_eq!(diagnostics, []);
}

#[test]
fn reads_the_value_test_vector() {
    // Format spec 4.3.
    let data = File::new().raw(&[
        0x50, 0x43, 0x27, 0x01, 0xB7, 0xE6, 0x33, 0x45, 0x25, 0x86, 0x2A, 0x40, 0x00, 0x00, 0x00,
        0x00, 0x9A, 0x99, 0x99, 0x99, 0x99, 0x99, 0x2C, 0x40,
    ]);
    let (records, end, _) = read(data.bytes());
    assert_eq!(
        records,
        [Located {
            offset: FIRST,
            len: 24,
            item: Record::Value { t: 13.2620031, id: 0, value: 14.3 }
        }]
    );
    assert_eq!(end, End::Complete);
}

#[test]
fn reads_the_gps_test_vector() {
    // Format spec 4.4.
    let data = File::new().raw(&[
        0x5C, 0xFB, 0x76, 0x1F, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x29, 0x40, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x80, 0x41, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x60, 0x61, 0x40,
    ]);
    let (records, end, _) = read(data.bytes());
    assert_eq!(
        records,
        [Located { offset: FIRST, len: 28, item: Record::Gps { t: 12.5, lat: 35.0, lon: 139.0 } }]
    );
    assert_eq!(end, End::Complete);
}

#[test]
fn reads_dtc_records() {
    let data = File::new().dtc(START_TICKS + 10_000_000, r#"{"code":"P0100"}"#);
    let (records, end, _) = read(data.bytes());
    assert_eq!(
        records,
        [Located {
            offset: FIRST,
            len: 4 + 8 + 1 + 16,
            item: Record::Dtc {
                time_ns: START_NS + 1_000_000_000,
                json: r#"{"code":"P0100"}"#.into()
            },
        }]
    );
    assert_eq!(end, End::Complete);
}

#[test]
fn returns_records_in_file_order_with_offsets() {
    let data =
        File::new().sensor_def(5, "Coolant", "ECT", 15).value(2.0, 5, 80.0).value(1.0, 5, 81.0);
    let (records, end, _) = read(data.bytes());
    let positions: Vec<_> = records.iter().map(|r| (r.offset, r.len)).collect();
    assert_eq!(positions, [(FIRST, 4 + 4 + 8 + 4 + 4), (FIRST + 24, 24), (FIRST + 48, 24)]);
    // Times are returned as recorded, not sorted.
    assert_matches!(records[2].item, Record::Value { t: 1.0, .. });
    assert_eq!(end, End::Complete);
}

#[test]
fn reads_long_names_with_two_byte_length_prefixes() {
    let name = "長い名前".repeat(15); // 180 bytes
    let data = File::new().sensor_def(16_435_090, &name, "short", 59);
    let (records, end, _) = read(data.bytes());
    assert_matches!(&records[0].item, Record::SensorDef { name: n, .. } if *n == name);
    assert_eq!(end, End::Complete);
}

#[test]
fn keeps_non_finite_values() {
    let data = File::new().value(1.0, 815, f64::INFINITY).value(2.0, 815, f64::NAN);
    let (records, _, _) = read(data.bytes());
    assert_matches!(records[0].item, Record::Value { value: f64::INFINITY, .. });
    assert_matches!(records[1].item, Record::Value { value, .. } if value.is_nan());
}

#[test]
fn ends_complete_on_a_file_without_records() {
    let (records, end, _) = read(&HEADER_VECTOR);
    assert_eq!((records.len(), end), (0, End::Complete));
}

#[test]
fn reports_the_end_only_after_the_last_record() {
    let data = File::new().value(1.0, 1, 1.0);
    let (_, mut reader) = Reader::new(data.bytes()).unwrap();
    assert!(reader.next().is_some());
    assert_eq!(reader.end(), None);
    assert!(reader.next().is_none());
    assert_eq!(reader.end(), Some(&End::Complete));
    assert!(reader.next().is_none());
}

#[test]
fn reports_a_truncated_last_record() {
    let full = File::new().value(1.0, 1, 1.0).value(2.0, 1, 2.0);
    for cut in [1, 3, 4, 23] {
        let data = &full.bytes()[..full.len() - cut];
        let (records, end, _) = read(data);
        assert_eq!(records.len(), 1, "cut {cut}");
        assert_eq!(end, End::Truncated { offset: FIRST + 24 }, "cut {cut}");
    }
}

#[test]
fn stops_at_an_unknown_tag() {
    let data = File::new().value(1.0, 1, 1.0).raw(&0xDEAD_BEEFu32.to_le_bytes()).value(2.0, 1, 2.0);
    let (records, end, _) = read(data.bytes());
    assert_eq!(records.len(), 1);
    assert_eq!(end, End::UnknownTag { offset: FIRST + 24, tag: 0xDEAD_BEEF });
}

#[test]
fn stops_at_a_malformed_string_length() {
    let data = File::new()
        .value(1.0, 1, 1.0)
        .raw(&[0x90, 0x61, 0xD5, 0x00, 0x01, 0x00, 0x00, 0x00])
        .raw(&[0x80, 0x80, 0x80, 0x80, 0x80, 0x01, b'a']);
    let (records, end, _) = read(data.bytes());
    assert_eq!(records.len(), 1);
    assert_eq!(end, End::Malformed { offset: FIRST + 24 });
}

#[test]
fn stops_at_a_dtc_time_out_of_range() {
    let data = File::new().dtc(START_TICKS | 1 << 62, "{}");
    let (records, end, _) = read(data.bytes());
    assert_eq!(records.len(), 0);
    assert_eq!(end, End::Malformed { offset: FIRST });
}

#[test]
fn replaces_invalid_utf8_in_records_and_reports_it() {
    let data = File::new()
        .sensor_def_bytes(7, b"bad\xFF", b"ok", 0)
        .sensor_def_bytes(8, b"\xFE", b"\xFE", 0)
        .dtc(START_TICKS, "\u{1}")
        .raw(&[0x28, 0x32, 0xE1, 0x16])
        .raw(&START_TICKS.to_le_bytes())
        .raw(&[0x01, 0xFF]);
    let (records, end, diagnostics) = read(data.bytes());
    assert_matches!(&records[0].item, Record::SensorDef { name, .. } if name == "bad\u{FFFD}");
    assert_eq!(end, End::Complete);
    let found: Vec<_> =
        diagnostics.iter().map(|d| (d.kind, d.offset, d.channel, d.count)).collect();
    assert_eq!(
        found,
        [
            (DiagnosticKind::InvalidUtf8, FIRST + 8, Some(7), 1),
            // Record lengths: 20 (id 7), 16 (id 8), 14 (DTC).
            (DiagnosticKind::InvalidUtf8, FIRST + 20 + 8, Some(8), 2),
            (DiagnosticKind::InvalidUtf8, FIRST + 20 + 16 + 14 + 12, None, 1),
        ]
    );
}

#[test]
fn does_not_report_invalid_utf8_in_an_incomplete_record() {
    let data = File::new().sensor_def_bytes(7, b"\xFF", b"x", 0);
    let truncated = &data.bytes()[..data.len() - 1];
    let (records, end, diagnostics) = read(truncated);
    assert_eq!(records.len(), 0);
    assert_eq!(end, End::Truncated { offset: FIRST });
    assert_eq!(diagnostics, []);
}
