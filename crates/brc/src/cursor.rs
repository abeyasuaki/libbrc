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

/// Maximum number of bytes of a 7-bit encoded length.
const MAX_LEN7_BYTES: u32 = 5;

/// Maximum string length (.NET stores it as `int`).
const MAX_LEN: u64 = i32::MAX as u64;

/// A read position in the input.
///
/// When a read fails, the position is left unspecified; callers stop reading.
#[derive(Debug, Clone)]
pub(crate) struct Cursor<'a> {
    data: &'a [u8],
    /// Invariant: `pos <= data.len()`.
    pos: usize,
}

impl<'a> Cursor<'a> {
    /// Starts at the beginning of `data`.
    pub(crate) fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// Offset of the next byte to read.
    pub(crate) fn pos(&self) -> usize {
        self.pos
    }

    /// Whether all bytes have been read.
    pub(crate) fn is_at_end(&self) -> bool {
        self.pos == self.data.len()
    }

    /// The bytes not read yet.
    fn rest(&self) -> &'a [u8] {
        &self.data[self.pos..]
    }

    /// Reads `n` bytes.
    pub(crate) fn bytes(&mut self, n: usize) -> Result<&'a [u8], Fail> {
        let bytes = self.rest().get(..n).ok_or(Fail::Truncated)?;
        self.pos += n;
        Ok(bytes)
    }

    /// Reads `N` bytes.
    fn array<const N: usize>(&mut self) -> Result<[u8; N], Fail> {
        let (bytes, _) = self.rest().split_first_chunk::<N>().ok_or(Fail::Truncated)?;
        self.pos += N;
        Ok(*bytes)
    }

    pub(crate) fn u32(&mut self) -> Result<u32, Fail> {
        self.array().map(u32::from_le_bytes)
    }

    pub(crate) fn i32(&mut self) -> Result<i32, Fail> {
        self.array().map(i32::from_le_bytes)
    }

    pub(crate) fn i64(&mut self) -> Result<i64, Fail> {
        self.array().map(i64::from_le_bytes)
    }

    pub(crate) fn f64(&mut self) -> Result<f64, Fail> {
        self.array().map(f64::from_le_bytes)
    }

    /// Reads a string length: a 7-bit encoded integer (unsigned LEB128, as
    /// written by .NET `BinaryWriter`) of at most 5 bytes and at most
    /// `i32::MAX`. Anything longer or larger is `Invalid`.
    pub(crate) fn len7(&mut self) -> Result<usize, Fail> {
        let mut value = 0u64;
        for i in 0..MAX_LEN7_BYTES {
            let [byte] = self.array()?;
            value |= u64::from(byte & 0x7F) << (7 * i);
            if byte & 0x80 == 0 {
                return if value <= MAX_LEN {
                    usize::try_from(value).map_err(|_| Fail::Invalid)
                } else {
                    Err(Fail::Invalid)
                };
            }
        }
        Err(Fail::Invalid)
    }

    /// Reads a length-prefixed UTF-8 string. A length beyond the end of the
    /// input is `Truncated`.
    pub(crate) fn text(&mut self) -> Result<Text, Fail> {
        let len = self.len7()?;
        let bytes = self.bytes(len)?;
        Ok(match std::str::from_utf8(bytes) {
            Ok(s) => Text { value: s.to_owned(), valid: true },
            Err(_) => Text { value: String::from_utf8_lossy(bytes).into_owned(), valid: false },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn len7(bytes: &[u8]) -> Result<usize, Fail> {
        Cursor::new(bytes).len7()
    }

    #[test]
    fn len7_accepts_one_to_five_bytes() {
        assert_eq!(len7(&[0x00]), Ok(0));
        assert_eq!(len7(&[0x0F]), Ok(15));
        assert_eq!(len7(&[0x7F]), Ok(127));
        assert_eq!(len7(&[0x80, 0x01]), Ok(128));
        assert_eq!(len7(&[0xC8, 0x01]), Ok(200));
        assert_eq!(len7(&[0xAC, 0x02]), Ok(300));
        assert_eq!(len7(&[0xFF, 0xFF, 0xFF, 0xFF, 0x07]), Ok(i32::MAX as usize));
    }

    #[test]
    fn len7_rejects_values_beyond_i32() {
        assert_eq!(len7(&[0x80, 0x80, 0x80, 0x80, 0x08]), Err(Fail::Invalid));
        assert_eq!(len7(&[0xFF, 0xFF, 0xFF, 0xFF, 0x7F]), Err(Fail::Invalid));
    }

    #[test]
    fn len7_rejects_more_than_five_bytes() {
        assert_eq!(len7(&[0x80, 0x80, 0x80, 0x80, 0x80, 0x00]), Err(Fail::Invalid));
    }

    #[test]
    fn len7_reports_truncation() {
        assert_eq!(len7(&[]), Err(Fail::Truncated));
        assert_eq!(len7(&[0x80]), Err(Fail::Truncated));
        assert_eq!(len7(&[0xFF, 0xFF, 0xFF, 0xFF]), Err(Fail::Truncated));
    }

    #[test]
    fn reads_little_endian_values() {
        let mut bytes = vec![0x90, 0x61, 0xD5, 0x00, 0xFE, 0xFF, 0xFF, 0xFF];
        bytes.extend_from_slice(&[0xB7, 0xE6, 0x33, 0x45, 0x25, 0x86, 0x2A, 0x40]);
        bytes.extend_from_slice(&(-2i64).to_le_bytes());
        let mut cursor = Cursor::new(&bytes);
        assert_eq!(cursor.u32(), Ok(0x00D5_6190));
        assert_eq!(cursor.i32(), Ok(-2));
        assert_eq!(cursor.f64(), Ok(13.2620031));
        assert_eq!(cursor.i64(), Ok(-2));
        assert!(cursor.is_at_end());
        assert_eq!(cursor.u32(), Err(Fail::Truncated));
    }

    #[test]
    fn reads_strings_by_byte_length() {
        // "電圧" is 2 characters and 6 bytes.
        let mut bytes = vec![0x06];
        bytes.extend_from_slice("電圧".as_bytes());
        bytes.push(0x00);
        let mut cursor = Cursor::new(&bytes);
        assert_eq!(cursor.text(), Ok(Text { value: "電圧".into(), valid: true }));
        assert_eq!(cursor.text(), Ok(Text { value: String::new(), valid: true }));
        assert_eq!(cursor.pos(), bytes.len());
    }

    #[test]
    fn reads_strings_with_two_byte_lengths() {
        let mut bytes = vec![0xAC, 0x02];
        bytes.extend(std::iter::repeat_n(b'a', 300));
        assert_eq!(Cursor::new(&bytes).text().map(|t| t.value.len()), Ok(300));
    }

    #[test]
    fn replaces_invalid_utf8() {
        let text = Cursor::new(&[0x02, 0xFF, b'A']).text();
        assert_eq!(text, Ok(Text { value: "\u{FFFD}A".into(), valid: false }));
    }

    #[test]
    fn reports_strings_beyond_the_input_as_truncated() {
        assert_eq!(Cursor::new(&[0x03, b'a', b'b']).text(), Err(Fail::Truncated));
        // A huge but valid length must not be trusted for allocation.
        assert_eq!(Cursor::new(&[0xFF, 0xFF, 0xFF, 0xFF, 0x07, b'a']).text(), Err(Fail::Truncated));
    }
}
