//! Collecting records into channels with `parse`.

mod common;

use std::assert_matches;

use brc::{ChannelDef, DiagnosticKind, End, Error, Recording, parse, parse_file};
use common::{File, HEADER_VECTOR, START_NS, START_TICKS};

/// Offset of the first record in files built with `File::new`.
const FIRST: u64 = HEADER_VECTOR.len() as u64;
const VALUE_LEN: u64 = 24;

fn diagnostics(recording: &Recording) -> Vec<(DiagnosticKind, u64, Option<u32>, u32)> {
    recording.diagnostics().iter().map(|d| (d.kind, d.offset, d.channel, d.count)).collect()
}

#[test]
fn collects_values_per_channel() {
    let data = File::new()
        .sensor_def(12, "Engine speed", "RPM", 6)
        .value(1.0, 12, 800.0)
        .sensor_def(13, "Vehicle speed", "Speed", 1)
        .value(1.0, 13, 0.0)
        .value(2.0, 12, 900.0)
        .value(2.0, 13, 5.0);
    let recording = parse(data.bytes()).unwrap();

    let ids: Vec<_> = recording.channels().iter().map(|c| c.id).collect();
    assert_eq!(ids, [12, 13]);
    let rpm = recording.channel(12).unwrap();
    assert_matches!(
        &rpm.def,
        Some(ChannelDef { name, short_name, unit_code: 6, .. })
            if name == "Engine speed" && short_name == "RPM"
    );
    assert_eq!(
        (rpm.t.as_slice(), rpm.value.as_slice()),
        ([1.0, 2.0].as_slice(), [800.0, 900.0].as_slice())
    );
    assert_eq!(recording.channel(13).unwrap().value, [0.0, 5.0]);
    assert!(recording.channel(14).is_none());
    assert_eq!(recording.header().start_time_ns, START_NS);
    assert_eq!(recording.end(), &End::Complete);
    assert!(recording.is_complete());
    assert_eq!(recording.diagnostics(), []);
}

#[test]
fn keeps_channels_with_a_definition_only() {
    let recording = parse(File::new().sensor_def(4, "Load", "Load", 14).bytes()).unwrap();
    let channel = recording.channel(4).unwrap();
    assert!(channel.def.is_some() && channel.t.is_empty() && channel.value.is_empty());
}

#[test]
fn has_no_gps_track_without_gps_records() {
    let recording = parse(File::new().value(1.0, 1, 1.0).bytes()).unwrap();
    assert!(recording.gps().is_none());
}

#[test]
fn collects_gps_fixes() {
    let data = File::new().gps(18.7, 35.0, 139.0).value(18.8, 241, 10.0).gps(19.7, 35.001, 139.002);
    let recording = parse(data.bytes()).unwrap();
    let gps = recording.gps().unwrap();
    assert_eq!(gps.t, [18.7, 19.7]);
    assert_eq!(gps.lat, [35.0, 35.001]);
    assert_eq!(gps.lon, [139.0, 139.002]);
    // GPS-derived values are ordinary channels.
    assert_eq!(recording.channel(241).unwrap().value, [10.0]);
}

#[test]
fn collects_dtc_events() {
    let data = File::new().dtc(START_TICKS, "{}").dtc(START_TICKS + 1, "[]");
    let recording = parse(data.bytes()).unwrap();
    let events: Vec<_> = recording.dtcs().iter().map(|e| (e.time_ns, e.json.as_str())).collect();
    assert_eq!(events, [(START_NS, "{}"), (START_NS + 100, "[]")]);
}

#[test]
fn keeps_values_before_their_definition() {
    let data = File::new()
        .value(1.0, 7, 1.0)
        .value(2.0, 7, 2.0)
        .sensor_def(7, "Late", "Late", 0)
        .value(3.0, 7, 3.0);
    let recording = parse(data.bytes()).unwrap();
    let channel = recording.channel(7).unwrap();
    assert_eq!(channel.value, [1.0, 2.0, 3.0]);
    assert_eq!(channel.def.as_ref().unwrap().name, "Late");
    assert_eq!(
        diagnostics(&recording),
        [(DiagnosticKind::ValueBeforeDefinition, FIRST, Some(7), 2)]
    );
}

#[test]
fn keeps_values_without_any_definition() {
    let recording = parse(File::new().value(1.0, 9, 1.0).bytes()).unwrap();
    assert_eq!(recording.channel(9).unwrap().def, None);
    assert_eq!(
        diagnostics(&recording),
        [(DiagnosticKind::ValueBeforeDefinition, FIRST, Some(9), 1)]
    );
}

#[test]
fn keeps_the_later_definition() {
    let data = File::new().sensor_def(3, "Old", "O", 1).sensor_def(3, "New", "N", 2);
    let recording = parse(data.bytes()).unwrap();
    assert_eq!(recording.channels().len(), 1);
    assert_eq!(recording.channel(3).unwrap().def.as_ref().unwrap().unit_code, 2);
    assert_eq!(
        diagnostics(&recording),
        [(DiagnosticKind::Redefinition, FIRST + 4 + 4 + 4 + 2 + 4, Some(3), 1)]
    );
}

#[test]
fn keeps_times_that_go_backwards() {
    let data = File::new()
        .sensor_def(816, "Altitude", "Alt", 20)
        .value(5.0, 816, 1.0)
        .value(5.0, 816, 2.0)
        .value(4.0, 816, 3.0)
        .value(6.0, 816, 4.0)
        .value(1.0, 816, 5.0);
    let recording = parse(data.bytes()).unwrap();
    assert_eq!(recording.channel(816).unwrap().t, [5.0, 5.0, 4.0, 6.0, 1.0]);
    let def_len = 4 + 4 + 9 + 4 + 4;
    assert_eq!(
        diagnostics(&recording),
        [(DiagnosticKind::NonMonotonicTime, FIRST + def_len + 2 * VALUE_LEN, Some(816), 2)]
    );
}

#[test]
fn does_not_compare_times_across_channels() {
    let data = File::new()
        .sensor_def(1, "a", "a", 0)
        .sensor_def(2, "b", "b", 0)
        .value(5.0, 1, 0.0)
        .value(1.0, 2, 0.0);
    assert_eq!(parse(data.bytes()).unwrap().diagnostics(), []);
}

#[test]
fn orders_diagnostics_of_the_reader_and_the_channels_by_offset() {
    let data = File::with_header(3, "", "c", "p", "a", START_TICKS)
        .value(1.0, 1, 1.0)
        .sensor_def_bytes(2, b"\xFF", b"x", 0);
    let recording = parse(data.bytes()).unwrap();
    // magic, version, empty VIN, three 1-byte strings, start time
    let first = 17 + 4 + 1 + 3 * 2 + 8;
    assert_eq!(
        diagnostics(&recording),
        [
            (DiagnosticKind::UnsupportedVersion(3), 17, None, 1),
            (DiagnosticKind::ValueBeforeDefinition, first, Some(1), 1),
            (DiagnosticKind::InvalidUtf8, first + VALUE_LEN + 8, Some(2), 1),
        ]
    );
}

#[test]
fn returns_the_records_before_a_problem() {
    let data = File::new().value(1.0, 1, 1.0).raw(&[0x01, 0x02, 0x03, 0x04]).value(2.0, 1, 2.0);
    let recording = parse(data.bytes()).unwrap();
    assert_eq!(recording.channel(1).unwrap().value, [1.0]);
    assert_eq!(recording.end(), &End::UnknownTag { offset: FIRST + VALUE_LEN, tag: 0x0403_0201 });
    assert!(!recording.is_complete());
}

#[test]
fn returns_header_errors() {
    assert_matches!(parse(&[]), Err(Error::Empty));
    assert_matches!(parse(&HEADER_VECTOR[..40]), Err(Error::TruncatedHeader));
}

#[test]
fn converts_record_times_to_unix_time() {
    let header = parse(&HEADER_VECTOR).unwrap().header().clone();
    assert_eq!(header.unix_ns(0.0, 0), Some(START_NS));
    assert_eq!(header.unix_ns(13.2620031, 0), Some(START_NS + 13_262_003_100));
    // A device at UTC+9 recorded 9 hours ahead of UTC.
    assert_eq!(header.unix_ns(0.0, 9 * 3600), Some(START_NS - 32_400_000_000_000));
    assert_eq!(header.unix_ns(-1.5, -3600), Some(START_NS - 1_500_000_000 + 3_600_000_000_000));
    assert_eq!(header.unix_ns(f64::NAN, 0), None);
    assert_eq!(header.unix_ns(f64::INFINITY, 0), None);
    assert_eq!(header.unix_ns(1e10, 0), None);
}

#[test]
fn parses_files() {
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("parses_files.brc");
    std::fs::write(&path, File::new().value(1.0, 1, 1.0).bytes()).unwrap();
    let recording = parse_file(&path);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(recording.unwrap().channels().len(), 1);
}

#[test]
fn reports_unreadable_files() {
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("does-not-exist.brc");
    assert_matches!(parse_file(path), Err(Error::Io(_)));
}

#[test]
fn recordings_can_be_shared_between_threads() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Recording>();
}
