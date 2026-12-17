//! The parsed recording and the collection of records into channels.

use std::collections::HashMap;

use crate::error::{Diagnostic, DiagnosticKind, Diagnostics, End};
use crate::reader::{Located, Record};
use crate::time::{NS_PER_SECOND, NS_PER_TICK, seconds_to_ticks};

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
        let ticks = seconds_to_ticks(t)?;
        // Exact in i128; only the result has to fit in i64.
        let ns = i128::from(self.start_time_ns) + i128::from(ticks) * i128::from(NS_PER_TICK)
            - i128::from(utc_offset_seconds) * i128::from(NS_PER_SECOND);
        i64::try_from(ns).ok()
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
        &self.header
    }

    /// The channels, in order of the first appearance of their definition or
    /// value.
    pub fn channels(&self) -> &[Channel] {
        &self.channels
    }

    /// The channel with the given ID.
    pub fn channel(&self, id: u32) -> Option<&Channel> {
        self.index.get(&id).map(|&index| &self.channels[index])
    }

    /// The GPS fixes; `None` if the file has no GPS record.
    pub fn gps(&self) -> Option<&GpsTrack> {
        self.gps.as_ref()
    }

    /// The DTC events (experimental).
    pub fn dtcs(&self) -> &[DtcEvent] {
        &self.dtcs
    }

    /// The diagnostics, in order of first occurrence.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// How reading the records ended.
    pub fn end(&self) -> &End {
        &self.end
    }

    /// Whether the records ended exactly at the end of the input.
    pub fn is_complete(&self) -> bool {
        self.end == End::Complete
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
        let offset = record.offset;
        match record.item {
            Record::SensorDef { id, name, short_name, unit_code } => {
                let channel = self.channel_mut(id);
                let redefined = channel.def.is_some();
                channel.def = Some(ChannelDef { name, short_name, unit_code });
                if redefined {
                    self.diagnostics.add(DiagnosticKind::Redefinition, offset, Some(id));
                }
            }
            Record::Value { t, id, value } => {
                let channel = self.channel_mut(id);
                let undefined = channel.def.is_none();
                let backwards = channel.t.last().is_some_and(|&last| t < last);
                channel.t.push(t);
                channel.value.push(value);
                if undefined {
                    self.diagnostics.add(DiagnosticKind::ValueBeforeDefinition, offset, Some(id));
                }
                if backwards {
                    self.diagnostics.add(DiagnosticKind::NonMonotonicTime, offset, Some(id));
                }
            }
            Record::Gps { t, lat, lon } => {
                let gps = self.gps.get_or_insert_with(|| GpsTrack {
                    t: Vec::new(),
                    lat: Vec::new(),
                    lon: Vec::new(),
                });
                gps.t.push(t);
                gps.lat.push(lat);
                gps.lon.push(lon);
            }
            Record::Dtc { time_ns, json } => self.dtcs.push(DtcEvent { time_ns, json }),
        }
    }

    /// Builds the recording; `diagnostics` are those of the reader.
    pub(crate) fn finish(self, header: Header, end: End, diagnostics: Diagnostics) -> Recording {
        Recording {
            header,
            channels: self.channels,
            index: self.index,
            gps: self.gps,
            dtcs: self.dtcs,
            diagnostics: diagnostics.merge(self.diagnostics),
            end,
        }
    }

    /// The channel with the given ID, appended if it is new.
    fn channel_mut(&mut self, id: u32) -> &mut Channel {
        let index = *self.index.entry(id).or_insert_with(|| {
            self.channels.push(Channel { id, def: None, t: Vec::new(), value: Vec::new() });
            self.channels.len() - 1
        });
        &mut self.channels[index]
    }
}
