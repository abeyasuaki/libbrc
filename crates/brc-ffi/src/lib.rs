//! C API of the `brc` crate. The C declarations are in `include/brc.h`; the
//! types here mirror them and keep their C names.
//!
//! Panics never cross the API: the core never panics, and a panic inside an
//! `extern "C"` function aborts the process instead of unwinding.

#![allow(non_camel_case_types)]

use core::ffi::c_char;

use brc_core::{Diagnostic, End, Error, Recording};

/// Version of this ABI (`BRC_ABI_VERSION`).
pub const BRC_ABI_VERSION: u32 = 1;

/// Status code (`brc_status`).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum brc_status {
    /// Success.
    BRC_OK = 0,
    /// A required pointer is NULL.
    BRC_E_INVALID_ARGUMENT = 1,
    /// Reserved: allocation failure currently aborts the process.
    BRC_E_NO_MEMORY = 2,
    /// The input is empty.
    BRC_E_EMPTY = 3,
    /// The input is not a `.brc` file.
    BRC_E_NOT_BRC = 4,
    /// The input ends inside the header.
    BRC_E_TRUNCATED_HEADER = 5,
    /// A header field is invalid.
    BRC_E_INVALID_HEADER = 6,
    /// No such channel, or no GPS track.
    BRC_E_NOT_FOUND = 7,
    /// Index or time out of range.
    BRC_E_OUT_OF_RANGE = 8,
}

/// A diagnostic kind newer than the C header.
pub const BRC_DIAG_OTHER: i32 = 0;
/// See [`brc_core::DiagnosticKind::UnsupportedVersion`]; detail is the version.
pub const BRC_DIAG_UNSUPPORTED_VERSION: i32 = 1;
/// See [`brc_core::DiagnosticKind::InvalidUtf8`].
pub const BRC_DIAG_INVALID_UTF8: i32 = 2;
/// See [`brc_core::DiagnosticKind::ValueBeforeDefinition`].
pub const BRC_DIAG_VALUE_BEFORE_DEFINITION: i32 = 3;
/// See [`brc_core::DiagnosticKind::Redefinition`].
pub const BRC_DIAG_REDEFINITION: i32 = 4;
/// See [`brc_core::DiagnosticKind::NonMonotonicTime`].
pub const BRC_DIAG_NON_MONOTONIC_TIME: i32 = 5;

/// See [`End::Complete`].
pub const BRC_END_COMPLETE: i32 = 0;
/// See [`End::Truncated`].
pub const BRC_END_TRUNCATED: i32 = 1;
/// See [`End::UnknownTag`].
pub const BRC_END_UNKNOWN_TAG: i32 = 2;
/// See [`End::Malformed`].
pub const BRC_END_MALFORMED: i32 = 3;

/// Details of a failed [`brc_parse`] (`brc_error`).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct brc_error {
    /// Status code.
    pub code: brc_status,
    /// Offset of the invalid field, if any.
    pub offset: u64,
    /// NUL-terminated UTF-8 message.
    pub message: [c_char; 256],
}

/// UTF-8 string owned by the recording, also NUL-terminated (`brc_str`).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct brc_str {
    /// First byte.
    pub ptr: *const c_char,
    /// Length in bytes, without the terminating NUL.
    pub len: usize,
}

/// The header (`brc_header`).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct brc_header {
    /// Format version.
    pub version: i32,
    /// Vehicle identification number.
    pub vin: brc_str,
    /// Vehicle name.
    pub car_name: brc_str,
    /// Vehicle profile.
    pub profile: brc_str,
    /// Adapter name.
    pub adapter: brc_str,
    /// Local wall-clock start time, nanoseconds since 1970-01-01.
    pub start_time_ns: i64,
}

/// A channel (`brc_channel`).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct brc_channel {
    /// Channel ID.
    pub id: u32,
    /// 0 if values appeared without a definition.
    pub has_def: i32,
    /// Name; empty without a definition.
    pub name: brc_str,
    /// Short name; empty without a definition.
    pub short_name: brc_str,
    /// Raw unit code; 0 without a definition.
    pub unit_code: i32,
    /// Number of values.
    pub len: usize,
    /// Seconds since the start, as recorded.
    pub t: *const f64,
    /// Values.
    pub value: *const f64,
}

/// The GPS fixes (`brc_gps_track`).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct brc_gps_track {
    /// Number of fixes, at least 1.
    pub len: usize,
    /// Seconds since the start.
    pub t: *const f64,
    /// Latitudes in decimal degrees.
    pub lat: *const f64,
    /// Longitudes in decimal degrees.
    pub lon: *const f64,
}

/// A DTC event, experimental (`brc_dtc`).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct brc_dtc {
    /// Local wall-clock time, nanoseconds since 1970-01-01.
    pub time_ns: i64,
    /// Raw JSON.
    pub json: brc_str,
}

/// A diagnostic (`brc_diagnostic`).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct brc_diagnostic {
    /// `BRC_DIAG_*`.
    pub kind: i32,
    /// Number of occurrences.
    pub count: u32,
    /// Offset of the first occurrence.
    pub offset: u64,
    /// Whether `channel` is valid.
    pub has_channel: i32,
    /// Channel ID.
    pub channel: u32,
    /// Kind-specific detail, e.g. the version.
    pub detail: i64,
}

/// How reading the records ended (`brc_end`).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct brc_end {
    /// `BRC_END_*`.
    pub kind: i32,
    /// Offset of the record concerned.
    pub offset: u64,
    /// The unknown tag, for `BRC_END_UNKNOWN_TAG` only.
    pub tag: u32,
}

/// A parsed recording with NUL-terminated copies of its strings
/// (opaque `brc_recording`).
#[derive(Debug)]
pub struct brc_recording {
    recording: Recording,
    /// vin, car_name, profile and adapter.
    header: [Box<[u8]>; 4],
    /// Name and short name of each channel, empty without a definition.
    names: Vec<[Box<[u8]>; 2]>,
    /// JSON of each DTC event.
    dtc_json: Vec<Box<[u8]>>,
}

impl brc_recording {
    fn new(recording: Recording) -> Self {
        todo!()
    }

    fn channel(&self, index: usize) -> brc_channel {
        todo!()
    }
}

/// Copies `s` and appends a NUL byte.
fn nul_terminated(s: &str) -> Box<[u8]> {
    todo!()
}

/// A view of a string made by [`nul_terminated`].
fn str_view(bytes: &[u8]) -> brc_str {
    todo!()
}

fn status_of(error: &Error) -> brc_status {
    todo!()
}

fn diagnostic_view(diagnostic: &Diagnostic) -> brc_diagnostic {
    todo!()
}

fn end_view(end: &End) -> brc_end {
    todo!()
}

/// Fills `*err`, truncating the message at a character boundary.
fn write_error(err: &mut brc_error, code: brc_status, offset: u64, message: &str) {
    todo!()
}

/// Parses `len` bytes at `data` (see `brc.h`).
///
/// # Safety
///
/// `data` must point to `len` readable bytes (or may be NULL if `len` is 0),
/// `out` must be NULL or writable, and `err` must be NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_parse(
    data: *const u8,
    len: usize,
    out: *mut *mut brc_recording,
    err: *mut brc_error,
) -> brc_status {
    todo!()
}

/// Releases a handle; NULL is ignored.
///
/// # Safety
///
/// `rec` must be NULL or a handle returned by [`brc_parse`] that has not been
/// released.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_recording_free(rec: *mut brc_recording) {
    todo!()
}

/// Writes the header to `*out`; does nothing if a pointer is NULL.
///
/// # Safety
///
/// `rec` must be NULL or a live handle, and `out` must be NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_recording_header(rec: *const brc_recording, out: *mut brc_header) {
    todo!()
}

/// Unix time in nanoseconds of the record time `t` (see `brc.h`).
///
/// # Safety
///
/// `rec` must be NULL or a live handle, and `out` must be NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_unix_ns(
    rec: *const brc_recording,
    t: f64,
    utc_offset_seconds: i32,
    out: *mut i64,
) -> brc_status {
    todo!()
}

/// Number of channels; 0 if `rec` is NULL.
///
/// # Safety
///
/// `rec` must be NULL or a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_channel_count(rec: *const brc_recording) -> usize {
    todo!()
}

/// Writes the channel at `index` to `*out`.
///
/// # Safety
///
/// `rec` must be NULL or a live handle, and `out` must be NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_channel_at(
    rec: *const brc_recording,
    index: usize,
    out: *mut brc_channel,
) -> brc_status {
    todo!()
}

/// Writes the channel with the given ID to `*out`.
///
/// # Safety
///
/// `rec` must be NULL or a live handle, and `out` must be NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_channel_by_id(
    rec: *const brc_recording,
    id: u32,
    out: *mut brc_channel,
) -> brc_status {
    todo!()
}

/// Writes the GPS track to `*out`; `BRC_E_NOT_FOUND` if there is none.
///
/// # Safety
///
/// `rec` must be NULL or a live handle, and `out` must be NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_recording_gps(
    rec: *const brc_recording,
    out: *mut brc_gps_track,
) -> brc_status {
    todo!()
}

/// Number of DTC events; 0 if `rec` is NULL.
///
/// # Safety
///
/// `rec` must be NULL or a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_dtc_count(rec: *const brc_recording) -> usize {
    todo!()
}

/// Writes the DTC event at `index` to `*out`.
///
/// # Safety
///
/// `rec` must be NULL or a live handle, and `out` must be NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_dtc_at(
    rec: *const brc_recording,
    index: usize,
    out: *mut brc_dtc,
) -> brc_status {
    todo!()
}

/// Number of diagnostics; 0 if `rec` is NULL.
///
/// # Safety
///
/// `rec` must be NULL or a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_diagnostic_count(rec: *const brc_recording) -> usize {
    todo!()
}

/// Writes the diagnostic at `index` to `*out`.
///
/// # Safety
///
/// `rec` must be NULL or a live handle, and `out` must be NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_diagnostic_at(
    rec: *const brc_recording,
    index: usize,
    out: *mut brc_diagnostic,
) -> brc_status {
    todo!()
}

/// Writes how reading ended to `*out`; does nothing if a pointer is NULL.
///
/// # Safety
///
/// `rec` must be NULL or a live handle, and `out` must be NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_recording_end(rec: *const brc_recording, out: *mut brc_end) {
    todo!()
}

/// Version of this ABI ([`BRC_ABI_VERSION`]).
#[unsafe(no_mangle)]
pub extern "C" fn brc_abi_version() -> u32 {
    todo!()
}
