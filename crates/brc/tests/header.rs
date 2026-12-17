//! Reading the header.

mod common;

use std::assert_matches;

use brc::{Diagnostic, DiagnosticKind, Error, Header, Reader};
use common::{File, HEADER_VECTOR, START_NS, START_TICKS};

fn header(data: &[u8]) -> Result<(Header, Vec<Diagnostic>), Error> {
    Reader::new(data).map(|(header, reader)| (header, reader.diagnostics().to_vec()))
}

#[test]
fn reads_the_header_test_vector() {
    let (header, diagnostics) = header(&HEADER_VECTOR).unwrap();
    assert_eq!(header.version, 2);
    assert_eq!(header.vin, "");
    assert_eq!(header.car_name, "My car");
    assert_eq!(header.profile, "Generic OBD-II");
    assert_eq!(header.adapter, "OBDLink LX");
    assert_eq!(header.start_time_ns, START_NS);
    assert_eq!(diagnostics, []);
}

#[test]
fn the_test_file_builder_matches_the_test_vector() {
    assert_eq!(File::new().bytes(), HEADER_VECTOR);
}

#[test]
fn reads_non_ascii_strings_by_byte_length() {
    let name = "私の自動車";
    let data = File::with_header(2, "", name, "p", "a", START_TICKS);
    // The length prefix counts bytes (15), not characters (5).
    assert_eq!(data.bytes()[22], 15);
    assert_eq!(header(data.bytes()).unwrap().0.car_name, name);
}

#[test]
fn reads_strings_with_two_byte_length_prefixes() {
    let long = "x".repeat(300);
    let data = File::with_header(2, &long, &long, "p", "a", START_TICKS);
    let (header, _) = header(data.bytes()).unwrap();
    assert_eq!((header.vin.len(), header.car_name.len()), (300, 300));
}

#[test]
fn rejects_empty_input() {
    assert_matches!(header(&[]), Err(Error::Empty));
}

#[test]
fn rejects_other_files() {
    assert_matches!(header(b"PK\x03\x04"), Err(Error::NotBrc));
    assert_matches!(header(b"\x10CARSCANNERRECORX\x02\0\0\0"), Err(Error::NotBrc));
    assert_matches!(header(b"\x0FCARSCANNERRECOR"), Err(Error::NotBrc));
}

#[test]
fn reports_every_truncated_header() {
    for len in 1..HEADER_VECTOR.len() {
        assert_matches!(header(&HEADER_VECTOR[..len]), Err(Error::TruncatedHeader), "len {len}");
    }
}

#[test]
fn rejects_malformed_string_lengths() {
    // The VIN length at offset 21 has 6 bytes.
    let data = File::default()
        .raw(&HEADER_VECTOR[..21])
        .raw(&[0x80, 0x80, 0x80, 0x80, 0x80, 0x00])
        .raw(&HEADER_VECTOR[22..]);
    assert_matches!(header(data.bytes()), Err(Error::InvalidHeader { offset: 21 }));
}

#[test]
fn rejects_start_times_out_of_range() {
    for ticks in [START_TICKS | 1 << 62, -1, 0] {
        let data = File::with_header(2, "", "My car", "Generic OBD-II", "OBDLink LX", ticks);
        assert_matches!(header(data.bytes()), Err(Error::InvalidHeader { offset: 55 }));
    }
}

#[test]
fn reports_other_versions_and_reads_on() {
    let data = File::with_header(3, "", "c", "p", "a", START_TICKS);
    let (header, diagnostics) = header(data.bytes()).unwrap();
    assert_eq!(header.version, 3);
    assert_matches!(
        diagnostics[..],
        [Diagnostic {
            kind: DiagnosticKind::UnsupportedVersion(3),
            offset: 17,
            channel: None,
            count: 1,
            ..
        }]
    );
}

#[test]
fn replaces_invalid_utf8_and_reports_it() {
    let data = File::default()
        .raw(&HEADER_VECTOR[..22])
        .raw(&[0x03, b'a', 0xFF, b'b'])
        .raw(&HEADER_VECTOR[29..]);
    let (header, diagnostics) = header(data.bytes()).unwrap();
    assert_eq!(header.car_name, "a\u{FFFD}b");
    assert_matches!(
        diagnostics[..],
        [Diagnostic { kind: DiagnosticKind::InvalidUtf8, offset: 22, channel: None, count: 1, .. }]
    );
}

#[test]
fn describes_errors() {
    assert_eq!(Error::Empty.to_string(), "the input is empty");
    assert_eq!(
        Error::InvalidHeader { offset: 55 }.to_string(),
        "invalid header field at offset 55"
    );
    let io = Error::Io(std::io::Error::from(std::io::ErrorKind::NotFound));
    assert!(std::error::Error::source(&io).is_some());
    assert!(std::error::Error::source(&Error::NotBrc).is_none());
}
