//! Decoding the header and the records in file order.

use std::iter::FusedIterator;

use crate::cursor::{Cursor, Fail, Text};
use crate::error::{Diagnostic, DiagnosticKind, Diagnostics, End, Error};
use crate::recording::Header;

/// The magic string with its length prefix.
const MAGIC: &[u8; 17] = b"\x10CARSCANNERRECORD";

/// The only format version observed so far.
const SUPPORTED_VERSION: i32 = 2;

const TAG_SENSOR_DEF: u32 = 0x00D5_6190;
const TAG_VALUE: u32 = 0x0127_4350;
const TAG_GPS: u32 = 0x1F76_FB5C;
const TAG_DTC: u32 = 0x16E1_3228;

/// A record as stored in the file.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Record {
    /// Definition of a channel.
    SensorDef {
        /// Channel ID.
        id: u32,
        /// Name, in the display language of the app.
        name: String,
        /// Short name.
        short_name: String,
        /// Raw unit code.
        unit_code: i32,
    },
    /// One value of a channel.
    Value {
        /// Seconds since the start of the recording.
        t: f64,
        /// Channel ID.
        id: u32,
        /// The value; may be infinite or NaN.
        value: f64,
    },
    /// One GPS fix.
    Gps {
        /// Seconds since the start of the recording.
        t: f64,
        /// Latitude in decimal degrees.
        lat: f64,
        /// Longitude in decimal degrees.
        lon: f64,
    },
    /// A diagnostic trouble code event (experimental: not yet seen in real
    /// recordings).
    Dtc {
        /// Time of the event, in nanoseconds since 1970-01-01T00:00:00
        /// (local wall-clock time).
        time_ns: i64,
        /// Details as a raw JSON string.
        json: String,
    },
}

/// An item with its position in the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Located<T> {
    /// Offset of the record's tag.
    pub offset: u64,
    /// Length of the record in bytes, including the tag.
    pub len: u32,
    /// The item.
    pub item: T,
}

/// Returns the records of a recording in file order.
///
/// The iterator ends at the end of the input or at the first record that
/// cannot be read; [`Reader::end`] then tells which.
#[derive(Debug)]
pub struct Reader<'a> {
    cursor: Cursor<'a>,
    end: Option<End>,
    diagnostics: Diagnostics,
}

impl<'a> Reader<'a> {
    /// Reads the header and returns it with a reader positioned at the first
    /// record.
    ///
    /// # Errors
    ///
    /// Returns an error if the header cannot be read.
    pub fn new(data: &'a [u8]) -> Result<(Header, Self), Error> {
        todo!()
    }

    /// How reading ended; `None` until the iterator has returned `None`.
    pub fn end(&self) -> Option<&End> {
        todo!()
    }

    /// Diagnostics about the format version and invalid UTF-8 found so far.
    ///
    /// Diagnostics about channels are produced by [`parse`](crate::parse).
    pub fn diagnostics(&self) -> &[Diagnostic] {
        todo!()
    }

    /// Reads the remaining records and returns how reading ended, with the
    /// diagnostics.
    pub(crate) fn finish(self) -> (End, Diagnostics) {
        todo!()
    }

    /// Reads the header fields after checking the magic string.
    fn read_header(cursor: &mut Cursor<'_>, diagnostics: &mut Diagnostics) -> Result<Header, Error> {
        todo!()
    }

    /// Reads the record at the cursor. On failure, returns how reading ends.
    fn read_record(&mut self) -> Result<Located<Record>, End> {
        todo!()
    }
}

impl Iterator for Reader<'_> {
    type Item = Located<Record>;

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}

impl FusedIterator for Reader<'_> {}
