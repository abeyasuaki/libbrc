//! The parsed recording and the collection of records into channels.

use std::collections::HashMap;

use crate::error::{Diagnostic, Diagnostics, End};
use crate::reader::{Located, Record};

/// The header of a recording.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Header {
    /// Format version (2 in all files seen so far).
    pub version: i32,
    /// Vehicle identification number; may be empty.
    pub vin: String,
    /// Vehicle name given by the user.
    pub car_name: String,
    /// Vehicle profile selected in the app.
    pub profile: String,
    /// OBD adapter name.
    pub adapter: String,
    /// Start of the recording, in nanoseconds since 1970-01-01T00:00:00 of
    /// the local wall-clock time of the recording device.
    pub start_time_ns: i64,
}

impl Header {
    /// Unix time in nanoseconds of the record time `t` (seconds since the
    /// start).
    ///
    /// `utc_offset_seconds` is the UTC offset of the recording device; pass 0
    /// to treat the local wall-clock time as UTC. Returns `None` if `t` is not
    /// finite or the result is out of range.
    pub fn unix_ns(&self, t: f64, utc_offset_seconds: i32) -> Option<i64> {
        todo!()
    }
}

/// The values of one channel.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Channel {
    /// Channel ID.
    pub id: u32,
    /// Definition; `None` if values appeared without a definition.
    pub def: Option<ChannelDef>,
    /// Seconds since the start of the recording, as recorded, in file order.
    pub t: Vec<f64>,
    /// Values, in file order; may contain infinities and NaN.
    pub value: Vec<f64>,
}

/// The definition of a channel.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ChannelDef {
    /// Name, in the display language of the app.
    pub name: String,
    /// Short name.
    pub short_name: String,
    /// Raw unit code.
    pub unit_code: i32,
}

/// The GPS fixes of a recording; never empty.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct GpsTrack {
    /// Seconds since the start of the recording.
    pub t: Vec<f64>,
    /// Latitudes in decimal degrees.
    pub lat: Vec<f64>,
    /// Longitudes in decimal degrees.
    pub lon: Vec<f64>,
}

/// A diagnostic trouble code event (experimental: not yet seen in real
/// recordings).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DtcEvent {
    /// Time of the event, in nanoseconds since 1970-01-01T00:00:00 (local
    /// wall-clock time).
    pub time_ns: i64,
    /// Details as a raw JSON string.
    pub json: String,
}

/// A parsed recording. It does not change after parsing.
#[derive(Debug, Clone)]
pub struct Recording {
    header: Header,
    channels: Vec<Channel>,
    index: HashMap<u32, usize>,
    gps: Option<GpsTrack>,
    dtcs: Vec<DtcEvent>,
    diagnostics: Vec<Diagnostic>,
    end: End,
}

impl Recording {
    /// The header.
    pub fn header(&self) -> &Header {
        todo!()
    }

    /// The channels, in order of the first appearance of their definition or
    /// value.
    pub fn channels(&self) -> &[Channel] {
        todo!()
    }

    /// The channel with the given ID.
    pub fn channel(&self, id: u32) -> Option<&Channel> {
        todo!()
    }

    /// The GPS fixes; `None` if the file has no GPS record.
    pub fn gps(&self) -> Option<&GpsTrack> {
        todo!()
    }

    /// The DTC events (experimental).
    pub fn dtcs(&self) -> &[DtcEvent] {
        todo!()
    }

    /// The diagnostics, in order of first occurrence.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        todo!()
    }

    /// How reading the records ended.
    pub fn end(&self) -> &End {
        todo!()
    }

    /// Whether the records ended exactly at the end of the input.
    pub fn is_complete(&self) -> bool {
        todo!()
    }
}

/// Collects records into channels.
#[derive(Debug, Default)]
pub(crate) struct Collector {
    channels: Vec<Channel>,
    index: HashMap<u32, usize>,
    gps: Option<GpsTrack>,
    dtcs: Vec<DtcEvent>,
    diagnostics: Diagnostics,
}

impl Collector {
    /// Adds one record.
    pub(crate) fn push(&mut self, record: Located<Record>) {
        todo!()
    }

    /// Builds the recording.
    pub(crate) fn finish(self, header: Header, end: End, diagnostics: Diagnostics) -> Recording {
        todo!()
    }

    /// The channel with the given ID, created at the end if it is new.
    fn channel_mut(&mut self, id: u32) -> (&mut Channel, bool) {
        todo!()
    }
}
