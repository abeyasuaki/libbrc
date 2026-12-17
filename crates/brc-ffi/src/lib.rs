//! C API of the `brc` crate. The C declarations are in `include/brc.h`; the
//! types here mirror them and keep their C names.
//!
//! Panics never cross the API: the core never panics, and a panic inside an
//! `extern "C"` function aborts the process instead of unwinding.

#![allow(non_camel_case_types)]

use core::ffi::c_char;
use std::collections::HashMap;

use brc_core::{Channel, Diagnostic, DiagnosticKind, DtcEvent, End, Error, GpsTrack, Recording};
use brc_status::*;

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
    /// Name and short name of each channel by ID, empty without a definition.
    names: HashMap<u32, [Box<[u8]>; 2]>,
    /// JSON of each DTC event.
    dtc_json: Vec<Box<[u8]>>,
}

impl brc_recording {
    fn new(recording: Recording) -> Self {
        let h = recording.header();
        let header = [&h.vin, &h.car_name, &h.profile, &h.adapter].map(|s| nul_terminated(s));
        let names = recording
            .channels()
            .iter()
            .map(|channel| {
                let (name, short_name) = match &channel.def {
                    Some(def) => (def.name.as_str(), def.short_name.as_str()),
                    None => ("", ""),
                };
                (channel.id, [nul_terminated(name), nul_terminated(short_name)])
            })
            .collect();
        let dtc_json = recording.dtcs().iter().map(|event| nul_terminated(&event.json)).collect();
        Self { recording, header, names, dtc_json }
    }

    fn header_view(&self) -> brc_header {
        let [vin, car_name, profile, adapter] = &self.header;
        let header = self.recording.header();
        brc_header {
            version: header.version,
            vin: str_view(vin),
            car_name: str_view(car_name),
            profile: str_view(profile),
            adapter: str_view(adapter),
            start_time_ns: header.start_time_ns,
        }
    }

    fn channel_view(&self, channel: &Channel) -> brc_channel {
        let [name, short_name] = &self.names[&channel.id];
        brc_channel {
            id: channel.id,
            has_def: channel.def.is_some().into(),
            name: str_view(name),
            short_name: str_view(short_name),
            unit_code: channel.def.as_ref().map_or(0, |def| def.unit_code),
            len: channel.value.len(),
            t: channel.t.as_ptr(),
            value: channel.value.as_ptr(),
        }
    }

    fn dtc_view(&self, index: usize, event: &DtcEvent) -> brc_dtc {
        brc_dtc { time_ns: event.time_ns, json: str_view(&self.dtc_json[index]) }
    }
}

/// Copies `s` and appends a NUL byte.
fn nul_terminated(s: &str) -> Box<[u8]> {
    let mut bytes = Vec::with_capacity(s.len() + 1);
    bytes.extend_from_slice(s.as_bytes());
    bytes.push(0);
    bytes.into_boxed_slice()
}

/// A view of a string made by [`nul_terminated`].
fn str_view(bytes: &[u8]) -> brc_str {
    brc_str { ptr: bytes.as_ptr().cast(), len: bytes.len() - 1 }
}

fn gps_view(gps: &GpsTrack) -> brc_gps_track {
    brc_gps_track {
        len: gps.t.len(),
        t: gps.t.as_ptr(),
        lat: gps.lat.as_ptr(),
        lon: gps.lon.as_ptr(),
    }
}

/// The status code and offset of an error of [`brc_core::parse`].
fn status_of(error: &Error) -> (brc_status, u64) {
    match *error {
        Error::Empty => (BRC_E_EMPTY, 0),
        Error::NotBrc => (BRC_E_NOT_BRC, 0),
        Error::TruncatedHeader => (BRC_E_TRUNCATED_HEADER, 0),
        Error::InvalidHeader { offset } => (BRC_E_INVALID_HEADER, offset),
        // `parse` does no I/O, and a new kind of error gets its own code
        // when this crate is updated for it.
        _ => (BRC_E_INVALID_HEADER, 0),
    }
}

fn diagnostic_view(diagnostic: &Diagnostic) -> brc_diagnostic {
    let (kind, detail) = match diagnostic.kind {
        DiagnosticKind::UnsupportedVersion(version) => {
            (BRC_DIAG_UNSUPPORTED_VERSION, i64::from(version))
        }
        DiagnosticKind::InvalidUtf8 => (BRC_DIAG_INVALID_UTF8, 0),
        DiagnosticKind::ValueBeforeDefinition => (BRC_DIAG_VALUE_BEFORE_DEFINITION, 0),
        DiagnosticKind::Redefinition => (BRC_DIAG_REDEFINITION, 0),
        DiagnosticKind::NonMonotonicTime => (BRC_DIAG_NON_MONOTONIC_TIME, 0),
        _ => (BRC_DIAG_OTHER, 0),
    };
    brc_diagnostic {
        kind,
        count: diagnostic.count,
        offset: diagnostic.offset,
        has_channel: diagnostic.channel.is_some().into(),
        channel: diagnostic.channel.unwrap_or(0),
        detail,
    }
}

fn end_view(end: &End) -> brc_end {
    let (kind, offset, tag) = match *end {
        End::Complete => (BRC_END_COMPLETE, 0, 0),
        End::Truncated { offset } => (BRC_END_TRUNCATED, offset, 0),
        End::UnknownTag { offset, tag } => (BRC_END_UNKNOWN_TAG, offset, tag),
        End::Malformed { offset } => (BRC_END_MALFORMED, offset, 0),
        // A new kind of end gets its own code when this crate is updated
        // for it.
        _ => (BRC_END_MALFORMED, 0, 0),
    };
    brc_end { kind, offset, tag }
}

/// Error details, with the message cut at a character boundary to fit.
fn error_info(code: brc_status, offset: u64, message: &str) -> brc_error {
    let mut info = brc_error { code, offset, message: [0; 256] };
    // Keep the last byte for the terminating NUL.
    let message = &message[..message.floor_char_boundary(info.message.len() - 1)];
    for (dst, &src) in info.message.iter_mut().zip(message.as_bytes()) {
        *dst = src as c_char;
    }
    info
}

/// Reads a value from the handle and writes it to `*out`.
///
/// # Safety
///
/// `rec` must be NULL or a live handle, and `out` must be NULL or writable.
unsafe fn read_into<T>(
    rec: *const brc_recording,
    out: *mut T,
    read: impl FnOnce(&brc_recording) -> Result<T, brc_status>,
) -> brc_status {
    // SAFETY: the caller passes NULL or a live handle.
    let Some(rec) = (unsafe { rec.as_ref() }) else {
        return BRC_E_INVALID_ARGUMENT;
    };
    if out.is_null() {
        return BRC_E_INVALID_ARGUMENT;
    }
    match read(rec) {
        Ok(value) => {
            // SAFETY: `out` is not NULL, and the caller passes a writable
            // pointer.
            unsafe { out.write(value) };
            BRC_OK
        }
        Err(status) => status,
    }
}

/// Counts items of the handle; 0 if `rec` is NULL.
///
/// # Safety
///
/// `rec` must be NULL or a live handle.
unsafe fn count(rec: *const brc_recording, count: impl FnOnce(&Recording) -> usize) -> usize {
    // SAFETY: the caller passes NULL or a live handle.
    unsafe { rec.as_ref() }.map_or(0, |rec| count(&rec.recording))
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
    let parsed = if out.is_null() || (data.is_null() && len != 0) {
        Err((BRC_E_INVALID_ARGUMENT, 0, "a required pointer is NULL".to_owned()))
    } else {
        let data = if len == 0 {
            &[][..]
        } else {
            // SAFETY: `data` is not NULL, and the caller passes `len`
            // readable bytes.
            unsafe { std::slice::from_raw_parts(data, len) }
        };
        brc_core::parse(data).map_err(|error| {
            let (code, offset) = status_of(&error);
            (code, offset, error.to_string())
        })
    };
    let (handle, status, info) = match parsed {
        Ok(recording) => (Box::into_raw(Box::new(brc_recording::new(recording))), BRC_OK, None),
        Err((code, offset, message)) => {
            (std::ptr::null_mut(), code, Some(error_info(code, offset, &message)))
        }
    };
    if !out.is_null() {
        // SAFETY: `out` is not NULL, and the caller passes a writable pointer.
        unsafe { out.write(handle) };
    }
    if let Some(info) = info
        && !err.is_null()
    {
        // SAFETY: `err` is not NULL, and the caller passes a writable pointer.
        unsafe { err.write(info) };
    }
    status
}

/// Releases a handle; NULL is ignored.
///
/// # Safety
///
/// `rec` must be NULL or a handle returned by [`brc_parse`] that has not been
/// released.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_recording_free(rec: *mut brc_recording) {
    if !rec.is_null() {
        // SAFETY: the caller passes a handle made by `Box::into_raw` in
        // `brc_parse` that has not been released.
        drop(unsafe { Box::from_raw(rec) });
    }
}

/// Writes the header to `*out`; does nothing if a pointer is NULL.
///
/// # Safety
///
/// `rec` must be NULL or a live handle, and `out` must be NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_recording_header(rec: *const brc_recording, out: *mut brc_header) {
    // SAFETY: forwarded from the caller.
    unsafe { read_into(rec, out, |rec| Ok(rec.header_view())) };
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
    // SAFETY: forwarded from the caller.
    unsafe {
        read_into(rec, out, |rec| {
            rec.recording.header().unix_ns(t, utc_offset_seconds).ok_or(BRC_E_OUT_OF_RANGE)
        })
    }
}

/// Number of channels; 0 if `rec` is NULL.
///
/// # Safety
///
/// `rec` must be NULL or a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_channel_count(rec: *const brc_recording) -> usize {
    // SAFETY: forwarded from the caller.
    unsafe { count(rec, |recording| recording.channels().len()) }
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
    // SAFETY: forwarded from the caller.
    unsafe {
        read_into(rec, out, |rec| {
            let channel = rec.recording.channels().get(index).ok_or(BRC_E_OUT_OF_RANGE)?;
            Ok(rec.channel_view(channel))
        })
    }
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
    // SAFETY: forwarded from the caller.
    unsafe {
        read_into(rec, out, |rec| {
            let channel = rec.recording.channel(id).ok_or(BRC_E_NOT_FOUND)?;
            Ok(rec.channel_view(channel))
        })
    }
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
    // SAFETY: forwarded from the caller.
    unsafe { read_into(rec, out, |rec| rec.recording.gps().map(gps_view).ok_or(BRC_E_NOT_FOUND)) }
}

/// Number of DTC events; 0 if `rec` is NULL.
///
/// # Safety
///
/// `rec` must be NULL or a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_dtc_count(rec: *const brc_recording) -> usize {
    // SAFETY: forwarded from the caller.
    unsafe { count(rec, |recording| recording.dtcs().len()) }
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
    // SAFETY: forwarded from the caller.
    unsafe {
        read_into(rec, out, |rec| {
            let event = rec.recording.dtcs().get(index).ok_or(BRC_E_OUT_OF_RANGE)?;
            Ok(rec.dtc_view(index, event))
        })
    }
}

/// Number of diagnostics; 0 if `rec` is NULL.
///
/// # Safety
///
/// `rec` must be NULL or a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_diagnostic_count(rec: *const brc_recording) -> usize {
    // SAFETY: forwarded from the caller.
    unsafe { count(rec, |recording| recording.diagnostics().len()) }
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
    // SAFETY: forwarded from the caller.
    unsafe {
        read_into(rec, out, |rec| {
            rec.recording.diagnostics().get(index).map(diagnostic_view).ok_or(BRC_E_OUT_OF_RANGE)
        })
    }
}

/// Writes how reading ended to `*out`; does nothing if a pointer is NULL.
///
/// # Safety
///
/// `rec` must be NULL or a live handle, and `out` must be NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn brc_recording_end(rec: *const brc_recording, out: *mut brc_end) {
    // SAFETY: forwarded from the caller.
    unsafe { read_into(rec, out, |rec| Ok(end_view(rec.recording.end()))) };
}

/// Version of this ABI ([`BRC_ABI_VERSION`]).
#[unsafe(no_mangle)]
pub extern "C" fn brc_abi_version() -> u32 {
    BRC_ABI_VERSION
}

#[cfg(test)]
mod tests;
