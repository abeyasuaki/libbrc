//! Decoding the header and the records in file order.

use std::iter::FusedIterator;

use crate::cursor::{Cursor, Fail, Text};
use crate::error::{Diagnostic, DiagnosticKind, Diagnostics, End, Error};
use crate::recording::Header;
use crate::time::dotnet_ticks_to_ns;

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
        check_magic(data)?;
        let mut cursor = Cursor::new(data);
        let mut diagnostics = Diagnostics::default();
        let header = Self::read_header(&mut cursor, &mut diagnostics)?;
        Ok((header, Self { cursor, end: None, diagnostics }))
    }

    /// How reading ended; `None` until the iterator has returned `None`.
    pub fn end(&self) -> Option<&End> {
        self.end.as_ref()
    }

    /// Diagnostics about the format version and invalid UTF-8 found so far.
    ///
    /// Diagnostics about channels are produced by [`parse`](crate::parse).
    pub fn diagnostics(&self) -> &[Diagnostic] {
        self.diagnostics.as_slice()
    }

    /// Reads the remaining records and returns how reading ended, with the
    /// diagnostics.
    pub(crate) fn finish(mut self) -> (End, Diagnostics) {
        // Every call to `next` either returns a record or sets `end`.
        let end = loop {
            if let Some(end) = self.end {
                break end;
            }
            self.next();
        };
        (end, self.diagnostics)
    }

    /// Reads the header; the magic string has already been checked.
    fn read_header(
        cursor: &mut Cursor<'_>,
        diagnostics: &mut Diagnostics,
    ) -> Result<Header, Error> {
        cursor.bytes(MAGIC.len()).map_err(|_| Error::TruncatedHeader)?;

        let version_pos = cursor.pos();
        let version = cursor.i32().map_err(|fail| header_error(fail, version_pos))?;
        if version != SUPPORTED_VERSION {
            diagnostics.add(DiagnosticKind::UnsupportedVersion(version), version_pos as u64, None);
        }

        let mut text = || {
            let pos = cursor.pos();
            let text = cursor.text().map_err(|fail| header_error(fail, pos))?;
            if !text.valid {
                diagnostics.add(DiagnosticKind::InvalidUtf8, pos as u64, None);
            }
            Ok::<_, Error>(text.value)
        };
        let vin = text()?;
        let car_name = text()?;
        let profile = text()?;
        let adapter = text()?;

        let time_pos = cursor.pos();
        let ticks = cursor.i64().map_err(|fail| header_error(fail, time_pos))?;
        let start_time_ns =
            dotnet_ticks_to_ns(ticks).ok_or(Error::InvalidHeader { offset: time_pos as u64 })?;

        Ok(Header { version, vin, car_name, profile, adapter, start_time_ns })
    }

    /// Reads the record at the cursor. On failure, returns how reading ends.
    fn read_record(&mut self) -> Result<Located<Record>, End> {
        let start = self.cursor.pos();
        if self.cursor.is_at_end() {
            return Err(End::Complete);
        }
        let offset = start as u64;
        let fail = |fail: Fail| match fail {
            Fail::Truncated => End::Truncated { offset },
            Fail::Invalid => End::Malformed { offset },
        };

        let cursor = &mut self.cursor;
        // Invalid UTF-8 is reported only once the record is complete.
        let mut invalid_utf8 = Vec::new();
        let mut text = |cursor: &mut Cursor<'_>| {
            let pos = cursor.pos();
            let Text { value, valid } = cursor.text().map_err(fail)?;
            if !valid {
                invalid_utf8.push(pos);
            }
            Ok(value)
        };

        let tag = cursor.u32().map_err(fail)?;
        let (item, channel) = match tag {
            TAG_SENSOR_DEF => {
                let id = cursor.u32().map_err(fail)?;
                let name = text(cursor)?;
                let short_name = text(cursor)?;
                let unit_code = cursor.i32().map_err(fail)?;
                (Record::SensorDef { id, name, short_name, unit_code }, Some(id))
            }
            TAG_VALUE => {
                let t = cursor.f64().map_err(fail)?;
                let id = cursor.u32().map_err(fail)?;
                let value = cursor.f64().map_err(fail)?;
                (Record::Value { t, id, value }, None)
            }
            TAG_GPS => {
                let t = cursor.f64().map_err(fail)?;
                let lat = cursor.f64().map_err(fail)?;
                let lon = cursor.f64().map_err(fail)?;
                (Record::Gps { t, lat, lon }, None)
            }
            TAG_DTC => {
                let ticks = cursor.i64().map_err(fail)?;
                let time_ns = dotnet_ticks_to_ns(ticks).ok_or(End::Malformed { offset })?;
                let json = text(cursor)?;
                (Record::Dtc { time_ns, json }, None)
            }
            tag => return Err(End::UnknownTag { offset, tag }),
        };

        for pos in invalid_utf8 {
            self.diagnostics.add(DiagnosticKind::InvalidUtf8, pos as u64, channel);
        }
        // Only inputs over 4 GiB can hold longer records.
        let len = u32::try_from(self.cursor.pos() - start).unwrap_or(u32::MAX);
        Ok(Located { offset, len, item })
    }
}

impl Iterator for Reader<'_> {
    type Item = Located<Record>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.end.is_some() {
            return None;
        }
        match self.read_record() {
            Ok(record) => Some(record),
            Err(end) => {
                self.end = Some(end);
                None
            }
        }
    }
}

impl FusedIterator for Reader<'_> {}

/// Checks the magic string at the start of the input.
fn check_magic(data: &[u8]) -> Result<(), Error> {
    if data.is_empty() {
        return Err(Error::Empty);
    }
    let n = data.len().min(MAGIC.len());
    if data[..n] != MAGIC[..n] {
        return Err(Error::NotBrc);
    }
    if n < MAGIC.len() {
        return Err(Error::TruncatedHeader);
    }
    Ok(())
}

/// The error for a header field at `offset` that could not be read.
fn header_error(fail: Fail, offset: usize) -> Error {
    match fail {
        Fail::Truncated => Error::TruncatedHeader,
        Fail::Invalid => Error::InvalidHeader { offset: offset as u64 },
    }
}
