//! Errors, end states and diagnostics.

use std::collections::HashMap;
use std::fmt;

/// A problem that prevents parsing from starting.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The file could not be read ([`parse_file`](crate::parse_file) only).
    Io(std::io::Error),
    /// The input is empty.
    Empty,
    /// The input does not start with the magic string of a `.brc` file.
    NotBrc,
    /// The input ends inside the header.
    TruncatedHeader,
    /// A header field is invalid: a string length prefix is malformed, or the
    /// start time is out of the representable range.
    InvalidHeader {
        /// Offset of the invalid field.
        offset: u64,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        todo!()
    }
}

/// How reading the records ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum End {
    /// The input ended exactly at a record boundary.
    Complete,
    /// The input ended inside a record.
    Truncated {
        /// Offset of the incomplete record.
        offset: u64,
    },
    /// A record has a tag this library does not know. The records after it
    /// cannot be located, because records carry no length.
    UnknownTag {
        /// Offset of the record.
        offset: u64,
        /// The unknown tag.
        tag: u32,
    },
    /// A record holds an invalid value: a malformed string length prefix, or
    /// a DTC time out of the representable range.
    Malformed {
        /// Offset of the record.
        offset: u64,
    },
}

/// Something worth noting that did not stop reading.
///
/// Repeated occurrences of the same kind for the same channel are merged into
/// one diagnostic that keeps the first offset and counts the occurrences.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Diagnostic {
    /// What was noticed.
    pub kind: DiagnosticKind,
    /// Offset of the first occurrence: the field for header problems and
    /// invalid strings, the record for channel problems.
    pub offset: u64,
    /// The channel concerned, if any.
    pub channel: Option<u32>,
    /// Number of occurrences.
    pub count: u32,
}

/// The kind of a [`Diagnostic`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DiagnosticKind {
    /// The format version is not 2; reading continued as version 2.
    UnsupportedVersion(i32),
    /// A string is not valid UTF-8; invalid bytes were replaced with U+FFFD.
    InvalidUtf8,
    /// Values of a channel appeared before its definition.
    ValueBeforeDefinition,
    /// A channel was defined again; the later definition was kept.
    Redefinition,
    /// The time of a value is earlier than the time of the previous value of
    /// the same channel.
    NonMonotonicTime,
}

/// Collects diagnostics, merging repeated occurrences (see [`Diagnostic`]).
#[derive(Debug, Default)]
pub(crate) struct Diagnostics {
    list: Vec<Diagnostic>,
    index: HashMap<(DiagnosticKind, Option<u32>), usize>,
}

impl Diagnostics {
    /// Records one occurrence.
    pub(crate) fn add(&mut self, kind: DiagnosticKind, offset: usize, channel: Option<u32>) {
        todo!()
    }

    /// The diagnostics in order of first occurrence.
    pub(crate) fn as_slice(&self) -> &[Diagnostic] {
        todo!()
    }

    /// Combines two collections into one list ordered by offset.
    pub(crate) fn merge(self, other: Diagnostics) -> Vec<Diagnostic> {
        todo!()
    }
}
