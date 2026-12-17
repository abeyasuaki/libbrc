//! Reader for the `.brc` recordings written by the Car Scanner OBD-II app.
//!
//! - [`parse`] reads a whole recording and collects the values into one pair
//!   of arrays per channel ([`Recording`]).
//! - [`Reader`] returns the records one by one in file order.
//!
//! No input makes the library panic. A header that cannot be read is
//! reported as an [`Error`]. Problems after the header are reported through
//! [`End`] and [`Diagnostic`], together with everything read before them.

#![forbid(unsafe_code)]

mod cursor;
mod error;
mod reader;
mod recording;
mod time;

use std::path::Path;

use recording::Collector;

pub use error::{Diagnostic, DiagnosticKind, End, Error};
pub use reader::{Located, Reader, Record};
pub use recording::{Channel, ChannelDef, DtcEvent, GpsTrack, Header, Recording};
pub use time::{dotnet_ticks_to_ns, ns_to_dotnet_ticks};

/// Parses a whole recording held in memory.
///
/// # Errors
///
/// Returns an error only if the header cannot be read. Problems after the
/// header are reported by [`Recording::end`] and [`Recording::diagnostics`].
pub fn parse(data: &[u8]) -> Result<Recording, Error> {
    let (header, mut reader) = Reader::new(data)?;
    let mut collector = Collector::default();
    for record in reader.by_ref() {
        collector.push(record);
    }
    let (end, diagnostics) = reader.finish();
    Ok(collector.finish(header, end, diagnostics))
}

/// Reads a file and parses it with [`parse`].
///
/// # Errors
///
/// Returns [`Error::Io`] if the file cannot be read, and otherwise the same
/// errors as [`parse`].
pub fn parse_file(path: impl AsRef<Path>) -> Result<Recording, Error> {
    let data = std::fs::read(path).map_err(Error::Io)?;
    parse(&data)
}
