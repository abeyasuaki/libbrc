//! Builds synthetic `.brc` files for the tests.

#![allow(dead_code)]

pub const TAG_SENSOR_DEF: u32 = 0x00D5_6190;
pub const TAG_VALUE: u32 = 0x0127_4350;
pub const TAG_GPS: u32 = 0x1F76_FB5C;
pub const TAG_DTC: u32 = 0x16E1_3228;

/// 2026-01-02T03:04:05 as .NET ticks and as nanoseconds since 1970.
pub const START_TICKS: i64 = 639_029_198_450_000_000;
pub const START_NS: i64 = 1_767_323_045_000_000_000;

/// The header test vector of the format spec (chapter 3).
pub const HEADER_VECTOR: [u8; 63] = [
    0x10, 0x43, 0x41, 0x52, 0x53, 0x43, 0x41, 0x4E, 0x4E, 0x45, 0x52, 0x52, 0x45, 0x43, 0x4F, 0x52,
    0x44, 0x02, 0x00, 0x00, 0x00, 0x00, 0x06, 0x4D, 0x79, 0x20, 0x63, 0x61, 0x72, 0x0E, 0x47, 0x65,
    0x6E, 0x65, 0x72, 0x69, 0x63, 0x20, 0x4F, 0x42, 0x44, 0x2D, 0x49, 0x49, 0x0A, 0x4F, 0x42, 0x44,
    0x4C, 0x69, 0x6E, 0x6B, 0x20, 0x4C, 0x58, 0x80, 0x00, 0xB7, 0x96, 0xAB, 0x49, 0xDE, 0x08,
];

/// Encodes a string length as a 7-bit encoded integer.
pub fn len7(mut n: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    loop {
        let low = (n & 0x7F) as u8;
        n >>= 7;
        if n == 0 {
            bytes.push(low);
            return bytes;
        }
        bytes.push(low | 0x80);
    }
}

/// Encodes a length-prefixed string.
pub fn text(bytes: &[u8]) -> Vec<u8> {
    let mut out = len7(bytes.len());
    out.extend_from_slice(bytes);
    out
}

/// A synthetic file, built field by field.
#[derive(Debug, Clone, Default)]
pub struct File {
    bytes: Vec<u8>,
}

impl File {
    /// A file with the header of the format spec test vector.
    pub fn new() -> Self {
        Self::with_header(2, "", "My car", "Generic OBD-II", "OBDLink LX", START_TICKS)
    }

    pub fn with_header(
        version: i32,
        vin: &str,
        car_name: &str,
        profile: &str,
        adapter: &str,
        ticks: i64,
    ) -> Self {
        Self::default()
            .raw(&text(b"CARSCANNERRECORD"))
            .raw(&version.to_le_bytes())
            .raw(&text(vin.as_bytes()))
            .raw(&text(car_name.as_bytes()))
            .raw(&text(profile.as_bytes()))
            .raw(&text(adapter.as_bytes()))
            .raw(&ticks.to_le_bytes())
    }

    pub fn raw(mut self, bytes: &[u8]) -> Self {
        self.bytes.extend_from_slice(bytes);
        self
    }

    pub fn sensor_def(self, id: u32, name: &str, short_name: &str, unit_code: i32) -> Self {
        self.sensor_def_bytes(id, name.as_bytes(), short_name.as_bytes(), unit_code)
    }

    pub fn sensor_def_bytes(self, id: u32, name: &[u8], short_name: &[u8], unit_code: i32) -> Self {
        self.raw(&TAG_SENSOR_DEF.to_le_bytes())
            .raw(&id.to_le_bytes())
            .raw(&text(name))
            .raw(&text(short_name))
            .raw(&unit_code.to_le_bytes())
    }

    pub fn value(self, t: f64, id: u32, value: f64) -> Self {
        self.raw(&TAG_VALUE.to_le_bytes())
            .raw(&t.to_le_bytes())
            .raw(&id.to_le_bytes())
            .raw(&value.to_le_bytes())
    }

    pub fn gps(self, t: f64, lat: f64, lon: f64) -> Self {
        self.raw(&TAG_GPS.to_le_bytes())
            .raw(&t.to_le_bytes())
            .raw(&lat.to_le_bytes())
            .raw(&lon.to_le_bytes())
    }

    pub fn dtc(self, ticks: i64, json: &str) -> Self {
        self.raw(&TAG_DTC.to_le_bytes()).raw(&ticks.to_le_bytes()).raw(&text(json.as_bytes()))
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}
