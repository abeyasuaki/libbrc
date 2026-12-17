//! Conversion between .NET ticks, nanoseconds and record times.
//!
//! Absolute times are nanoseconds since 1970-01-01T00:00:00 in the local
//! wall-clock time of the recording device. The file stores them as .NET
//! ticks: 100-nanosecond units since 0001-01-01T00:00:00.

/// .NET ticks at 1970-01-01T00:00:00.
const UNIX_EPOCH_TICKS: i64 = 621_355_968_000_000_000;

/// Nanoseconds per .NET tick.
pub(crate) const NS_PER_TICK: i64 = 100;

/// Ticks per second.
const TICKS_PER_SECOND: f64 = 10_000_000.0;

/// Converts .NET ticks to nanoseconds since 1970-01-01T00:00:00.
///
/// Returns `None` if the result does not fit in `i64` (before 1677-09-21 or
/// after 2262-04-11). This includes every value whose top two bits, which
/// `DateTime.ToBinary` uses for the kind, are not zero.
pub fn dotnet_ticks_to_ns(ticks: i64) -> Option<i64> {
    todo!()
}

/// Converts nanoseconds since 1970-01-01T00:00:00 to .NET ticks.
///
/// This is the inverse of [`dotnet_ticks_to_ns`]. Nanoseconds that are not a
/// multiple of 100 are rounded down to the tick that contains them.
pub fn ns_to_dotnet_ticks(ns: i64) -> i64 {
    todo!()
}

/// Converts a record time in seconds to whole ticks, rounding to the nearest
/// tick (record times are stored rounded to ticks).
///
/// Returns `None` if `t` is not finite or the time in nanoseconds would not
/// fit in `i64`.
pub(crate) fn seconds_to_ticks(t: f64) -> Option<i64> {
    todo!()
}
