//! Errors, end states and diagnostics.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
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
        match self {
            Error::Io(error) => write!(f, "cannot read the file: {error}"),
            Error::Empty => f.write_str("the input is empty"),
            Error::NotBrc => f.write_str("the input is not a .brc file"),
            Error::TruncatedHeader => f.write_str("the input ends inside the header"),
            Error::InvalidHeader { offset } => write!(f, "invalid header field at offset {offset}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(error) => Some(error),
            _ => None,
        }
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
        match self.index.entry((kind, channel)) {
            Entry::Occupied(entry) => {
                let diagnostic = &mut self.list[*entry.get()];
                diagnostic.count = diagnostic.count.saturating_add(1);
            }
            Entry::Vacant(entry) => {
                entry.insert(self.list.len());
                self.list.push(Diagnostic { kind, offset: offset as u64, channel, count: 1 });
            }
        }
    }

    /// The diagnostics in order of first occurrence.
    pub(crate) fn as_slice(&self) -> &[Diagnostic] {
        &self.list
    }

    /// Combines two collections into one list ordered by offset.
    pub(crate) fn merge(self, other: Diagnostics) -> Vec<Diagnostic> {
        let mut list = self.list;
        list.extend(other.list);
        list.sort_by_key(|diagnostic| diagnostic.offset);
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_repeated_occurrences() {
        let mut diagnostics = Diagnostics::default();
        diagnostics.add(DiagnosticKind::NonMonotonicTime, 100, Some(1));
        diagnostics.add(DiagnosticKind::NonMonotonicTime, 200, Some(2));
        diagnostics.add(DiagnosticKind::NonMonotonicTime, 300, Some(1));
        diagnostics.add(DiagnosticKind::Redefinition, 400, Some(1));
        let summary: Vec<_> =
            diagnostics.as_slice().iter().map(|d| (d.kind, d.offset, d.channel, d.count)).collect();
        assert_eq!(
            summary,
            [
                (DiagnosticKind::NonMonotonicTime, 100, Some(1), 2),
                (DiagnosticKind::NonMonotonicTime, 200, Some(2), 1),
                (DiagnosticKind::Redefinition, 400, Some(1), 1),
            ]
        );
    }

    #[test]
    fn merges_two_collections_by_offset() {
        let mut first = Diagnostics::default();
        first.add(DiagnosticKind::InvalidUtf8, 50, None);
        first.add(DiagnosticKind::InvalidUtf8, 250, Some(7));
        let mut second = Diagnostics::default();
        second.add(DiagnosticKind::ValueBeforeDefinition, 100, Some(7));
        let offsets: Vec<_> = first.merge(second).iter().map(|d| d.offset).collect();
        assert_eq!(offsets, [50, 100, 250]);
    }
}
