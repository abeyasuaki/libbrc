//! Tests of the C API through its Rust declarations.

#[path = "../../brc/tests/common/mod.rs"]
mod common;

use std::mem::{offset_of, size_of};
use std::ptr::{null, null_mut};

use common::{File, START_NS, START_TICKS};

use super::*;

/// A parsed handle, released on drop.
struct Handle(*mut brc_recording);

impl Handle {
    fn parse(data: &[u8]) -> Self {
        let mut rec = null_mut();
        // SAFETY: valid pointers.
        let status = unsafe { brc_parse(data.as_ptr(), data.len(), &mut rec, null_mut()) };
        assert_eq!(status, BRC_OK);
        assert!(!rec.is_null());
        Self(rec)
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: a live handle, released once.
        unsafe { brc_recording_free(self.0) };
    }
}

fn parse_error(data: *const u8, len: usize) -> (brc_status, *mut brc_recording, brc_error) {
    // Not NULL, so that the test sees `brc_parse` store NULL.
    let mut rec = std::ptr::dangling_mut::<brc_recording>();
    let mut err = error_info(BRC_OK, 99, "unchanged");
    // SAFETY: `data` points to `len` bytes in every call below.
    let status = unsafe { brc_parse(data, len, &mut rec, &mut err) };
    (status, rec, err)
}

fn text(s: brc_str) -> &'static str {
    // SAFETY: the string is alive while the handle is, which outlives every
    // use in these tests.
    let bytes = unsafe { std::slice::from_raw_parts(s.ptr.cast::<u8>(), s.len + 1) };
    assert_eq!(bytes[s.len], 0, "not NUL-terminated");
    std::str::from_utf8(&bytes[..s.len]).unwrap()
}

fn message(err: &brc_error) -> String {
    let bytes: Vec<u8> = err.message.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
    String::from_utf8(bytes).unwrap()
}

fn doubles(ptr: *const f64, len: usize) -> Vec<f64> {
    // SAFETY: the array is alive while the handle is.
    unsafe { std::slice::from_raw_parts(ptr, len) }.to_vec()
}

fn sample() -> File {
    File::new()
        .sensor_def(12, "Engine speed", "RPM", 6)
        .value(1.0, 12, 800.0)
        .value(0.5, 12, 900.0)
        .value(1.0, 99, 1.5)
        .gps(1.0, 35.0, 139.0)
        .dtc(START_TICKS, r#"{"code":"P0100"}"#)
        .raw(&0xDEAD_BEEFu32.to_le_bytes())
}

#[test]
fn struct_layouts_match_brc_h() {
    assert_eq!(size_of::<brc_status>(), 4);
    assert_eq!((size_of::<brc_error>(), offset_of!(brc_error, message)), (272, 16));
    assert_eq!(size_of::<brc_str>(), 16);
    assert_eq!((size_of::<brc_header>(), offset_of!(brc_header, start_time_ns)), (80, 72));
    assert_eq!((size_of::<brc_channel>(), offset_of!(brc_channel, len)), (72, 48));
    assert_eq!(size_of::<brc_gps_track>(), 32);
    assert_eq!(size_of::<brc_dtc>(), 24);
    assert_eq!((size_of::<brc_diagnostic>(), offset_of!(brc_diagnostic, detail)), (32, 24));
    assert_eq!((size_of::<brc_end>(), offset_of!(brc_end, tag)), (24, 16));
}

#[test]
fn reads_the_header() {
    let rec = Handle::parse(File::new().bytes());
    let mut header = brc_header {
        version: 0,
        vin: brc_str { ptr: null(), len: 0 },
        car_name: brc_str { ptr: null(), len: 0 },
        profile: brc_str { ptr: null(), len: 0 },
        adapter: brc_str { ptr: null(), len: 0 },
        start_time_ns: 0,
    };
    // SAFETY: a live handle and a writable output.
    unsafe { brc_recording_header(rec.0, &mut header) };
    assert_eq!(header.version, 2);
    assert_eq!(
        [text(header.vin), text(header.car_name), text(header.profile), text(header.adapter)],
        ["", "My car", "Generic OBD-II", "OBDLink LX"]
    );
    assert_eq!(header.start_time_ns, START_NS);

    let mut ns = 0;
    // SAFETY: a live handle and a writable output.
    unsafe {
        assert_eq!(brc_unix_ns(rec.0, 1.5, 3600, &mut ns), BRC_OK);
        assert_eq!(ns, START_NS + 1_500_000_000 - 3_600_000_000_000);
        assert_eq!(brc_unix_ns(rec.0, f64::NAN, 0, &mut ns), BRC_E_OUT_OF_RANGE);
        assert_eq!(brc_unix_ns(rec.0, 0.0, 0, null_mut()), BRC_E_INVALID_ARGUMENT);
    }
}

#[test]
fn reads_channels() {
    let rec = Handle::parse(sample().bytes());
    // SAFETY: a live handle and writable outputs.
    unsafe {
        assert_eq!(brc_channel_count(rec.0), 2);
        let mut channel = std::mem::zeroed();
        assert_eq!(brc_channel_at(rec.0, 0, &mut channel), BRC_OK);
        assert_eq!((channel.id, channel.has_def, channel.unit_code), (12, 1, 6));
        assert_eq!((text(channel.name), text(channel.short_name)), ("Engine speed", "RPM"));
        assert_eq!(doubles(channel.t, channel.len), [1.0, 0.5]);
        assert_eq!(doubles(channel.value, channel.len), [800.0, 900.0]);

        assert_eq!(brc_channel_by_id(rec.0, 99, &mut channel), BRC_OK);
        assert_eq!((channel.id, channel.has_def, channel.unit_code), (99, 0, 0));
        assert_eq!((text(channel.name), text(channel.short_name)), ("", ""));
        assert_eq!(doubles(channel.value, channel.len), [1.5]);

        assert_eq!(brc_channel_at(rec.0, 2, &mut channel), BRC_E_OUT_OF_RANGE);
        assert_eq!(brc_channel_by_id(rec.0, 13, &mut channel), BRC_E_NOT_FOUND);
        assert_eq!(channel.id, 99, "the output is left alone on failure");
    }
}

#[test]
fn reads_gps_dtcs_diagnostics_and_the_end() {
    let rec = Handle::parse(sample().bytes());
    // SAFETY: a live handle and writable outputs.
    unsafe {
        let mut gps = std::mem::zeroed();
        assert_eq!(brc_recording_gps(rec.0, &mut gps), BRC_OK);
        assert_eq!(gps.len, 1);
        assert_eq!(
            (doubles(gps.t, 1), doubles(gps.lat, 1), doubles(gps.lon, 1)),
            (vec![1.0], vec![35.0], vec![139.0])
        );

        assert_eq!(brc_dtc_count(rec.0), 1);
        let mut dtc = std::mem::zeroed();
        assert_eq!(brc_dtc_at(rec.0, 0, &mut dtc), BRC_OK);
        assert_eq!((dtc.time_ns, text(dtc.json)), (START_NS, r#"{"code":"P0100"}"#));
        assert_eq!(brc_dtc_at(rec.0, 1, &mut dtc), BRC_E_OUT_OF_RANGE);

        assert_eq!(brc_diagnostic_count(rec.0), 2);
        let mut diagnostic = std::mem::zeroed();
        assert_eq!(brc_diagnostic_at(rec.0, 0, &mut diagnostic), BRC_OK);
        assert_eq!(
            (diagnostic.kind, diagnostic.count, diagnostic.has_channel, diagnostic.channel),
            (BRC_DIAG_NON_MONOTONIC_TIME, 1, 1, 12)
        );
        assert_eq!(brc_diagnostic_at(rec.0, 1, &mut diagnostic), BRC_OK);
        assert_eq!((diagnostic.kind, diagnostic.channel), (BRC_DIAG_VALUE_BEFORE_DEFINITION, 99));
        assert_eq!(brc_diagnostic_at(rec.0, 2, &mut diagnostic), BRC_E_OUT_OF_RANGE);

        let mut end = std::mem::zeroed();
        brc_recording_end(rec.0, &mut end);
        let offset = (sample().len() - 4) as u64;
        assert_eq!((end.kind, end.offset, end.tag), (BRC_END_UNKNOWN_TAG, offset, 0xDEAD_BEEF));
    }
}

#[test]
fn reports_a_missing_gps_track() {
    let rec = Handle::parse(File::new().bytes());
    // SAFETY: a live handle and writable outputs.
    unsafe {
        let mut gps = std::mem::zeroed();
        assert_eq!(brc_recording_gps(rec.0, &mut gps), BRC_E_NOT_FOUND);
        let mut end: brc_end = std::mem::zeroed();
        end.offset = 7;
        brc_recording_end(rec.0, &mut end);
        assert_eq!((end.kind, end.offset), (BRC_END_COMPLETE, 0));
    }
}

#[test]
fn reports_diagnostic_details() {
    let data = File::with_header(3, "", "c", "p", "a", START_TICKS);
    let rec = Handle::parse(data.bytes());
    // SAFETY: a live handle and a writable output.
    unsafe {
        let mut diagnostic = std::mem::zeroed();
        assert_eq!(brc_diagnostic_at(rec.0, 0, &mut diagnostic), BRC_OK);
        assert_eq!(
            (diagnostic.kind, diagnostic.offset, diagnostic.has_channel, diagnostic.detail),
            (BRC_DIAG_UNSUPPORTED_VERSION, 17, 0, 3)
        );
    }
}

#[test]
fn fails_on_bad_input_with_details() {
    let (status, rec, err) = parse_error(b"PK".as_ptr(), 2);
    assert_eq!((status, rec), (BRC_E_NOT_BRC, null_mut()));
    assert_eq!((err.code, err.offset), (BRC_E_NOT_BRC, 0));
    assert_eq!(message(&err), "the input is not a .brc file");

    let data = File::with_header(2, "", "c", "p", "a", -1);
    let (status, _, err) = parse_error(data.bytes().as_ptr(), data.len());
    // magic, version, empty VIN and three 1-byte strings come first.
    let time_offset = 17 + 4 + 1 + 3 * 2;
    assert_eq!(
        (status, err.code, err.offset),
        (BRC_E_INVALID_HEADER, BRC_E_INVALID_HEADER, time_offset)
    );

    let data = File::new();
    let (status, _, _) = parse_error(data.bytes().as_ptr(), 40);
    assert_eq!(status, BRC_E_TRUNCATED_HEADER);
}

#[test]
fn accepts_null_data_only_when_empty() {
    let (status, rec, err) = parse_error(null(), 0);
    assert_eq!((status, rec, err.code), (BRC_E_EMPTY, null_mut(), BRC_E_EMPTY));
    let (status, rec, err) = parse_error(null(), 1);
    assert_eq!(
        (status, rec, err.code),
        (BRC_E_INVALID_ARGUMENT, null_mut(), BRC_E_INVALID_ARGUMENT)
    );
}

#[test]
fn rejects_null_pointers() {
    let data = File::new();
    // SAFETY: NULL where the API allows it.
    unsafe {
        assert_eq!(
            brc_parse(data.bytes().as_ptr(), data.len(), null_mut(), null_mut()),
            BRC_E_INVALID_ARGUMENT
        );
        let mut rec = null_mut();
        assert_eq!(brc_parse(b"x".as_ptr(), 1, &mut rec, null_mut()), BRC_E_NOT_BRC);

        let mut channel = std::mem::zeroed();
        assert_eq!(brc_channel_at(null(), 0, &mut channel), BRC_E_INVALID_ARGUMENT);
        assert_eq!(brc_channel_count(null()), 0);
        assert_eq!(brc_dtc_count(null()), 0);
        assert_eq!(brc_diagnostic_count(null()), 0);
        brc_recording_header(null(), null_mut());
        brc_recording_end(null(), null_mut());
        brc_recording_free(null_mut());
    }
}

#[test]
fn cuts_long_messages_at_a_character_boundary() {
    // 255 bytes fit; the 86th three-byte character would end at byte 258.
    let info = error_info(BRC_E_INVALID_HEADER, 0, &"あ".repeat(100));
    assert_eq!(message(&info), "あ".repeat(85));
    assert_eq!(info.message[255], 0);
}

#[test]
fn reports_the_abi_version() {
    assert_eq!(brc_abi_version(), 1);
}
