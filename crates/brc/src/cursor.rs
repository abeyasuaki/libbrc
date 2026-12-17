//! Reading little-endian values and length-prefixed strings from a byte slice.

/// Why a read failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fail {
    /// The input ended before the value was complete.
    Truncated,
    /// The bytes cannot form a valid value (a malformed length prefix).
    Invalid,
}

/// A string read from the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Text {
    /// The decoded string; invalid UTF-8 is replaced with U+FFFD.
    pub(crate) value: String,
    /// Whether the bytes were valid UTF-8.
    pub(crate) valid: bool,
}

/// A read position in the input.
///
/// When a read fails, the position is left unspecified; callers stop reading.
#[derive(Debug, Clone)]
pub(crate) struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    /// Starts at the beginning of `data`.
    pub(crate) fn new(data: &'a [u8]) -> Self {
        todo!()
    }

    /// Offset of the next byte to read.
    pub(crate) fn pos(&self) -> usize {
        todo!()
    }

    /// Whether all bytes have been read.
    pub(crate) fn is_at_end(&self) -> bool {
        todo!()
    }

    /// Reads `N` bytes.
    fn array<const N: usize>(&mut self) -> Result<[u8; N], Fail> {
        todo!()
    }

    pub(crate) fn u32(&mut self) -> Result<u32, Fail> {
        todo!()
    }

    pub(crate) fn i32(&mut self) -> Result<i32, Fail> {
        todo!()
    }

    pub(crate) fn i64(&mut self) -> Result<i64, Fail> {
        todo!()
    }

    pub(crate) fn f64(&mut self) -> Result<f64, Fail> {
        todo!()
    }

    /// Reads a string length: a 7-bit encoded integer (unsigned LEB128, as
    /// written by .NET `BinaryWriter`) of at most 5 bytes and at most
    /// `i32::MAX`. A length beyond the end of the input is `Truncated`.
    pub(crate) fn len7(&mut self) -> Result<usize, Fail> {
        todo!()
    }

    /// Reads a length-prefixed UTF-8 string.
    pub(crate) fn text(&mut self) -> Result<Text, Fail> {
        todo!()
    }
}
