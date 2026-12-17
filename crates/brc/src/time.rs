//! Conversion between .NET ticks, nanoseconds and record times.
//!
//! Absolute times are nanoseconds since 1970-01-01T00:00:00 in the local
//! wall-clock time of the recording device. The file stores them as .NET
//! ticks: 100-nanosecond units since 0001-01-01T00:00:00.

/// .NET ticks at 1970-01-01T00:00:00.
const UNIX_EPOCH_TICKS: i64 = 621_355_968_000_000_000;

/// Nanoseconds per .NET tick.
pub(crate) const NS_PER_TICK: i64 = 100;

/// Nanoseconds per second.
pub(crate) const NS_PER_SECOND: i64 = 1_000_000_000;

/// Ticks per second.
const TICKS_PER_SECOND: f64 = 10_000_000.0;

/// Converts .NET ticks to nanoseconds since 1970-01-01T00:00:00.
///
/// Returns `None` if the result does not fit in `i64` (before 1677-09-21 or
/// after 2262-04-11). This includes every value whose top two bits, which
/// `DateTime.ToBinary` uses for the kind, are not zero.
pub fn dotnet_ticks_to_ns(ticks: i64) -> Option<i64> {
    ticks.checked_sub(UNIX_EPOCH_TICKS)?.checked_mul(NS_PER_TICK)
}

/// Converts nanoseconds since 1970-01-01T00:00:00 to .NET ticks.
///
/// This is the inverse of [`dotnet_ticks_to_ns`]. Nanoseconds that are not a
/// multiple of 100 are rounded down to the tick that contains them.
pub fn ns_to_dotnet_ticks(ns: i64) -> i64 {
    // Cannot overflow: |ns / 100| < 2^63 / 100 and the epoch is far below 2^62.
    ns.div_euclid(NS_PER_TICK) + UNIX_EPOCH_TICKS
}

/// Converts a record time in seconds to whole ticks, rounding to the nearest
/// tick (record times are stored rounded to ticks).
///
/// Returns `None` if `t` is not finite or the ticks do not fit in `i64`.
pub(crate) fn seconds_to_ticks(t: f64) -> Option<i64> {
    let ticks = (t * TICKS_PER_SECOND).round();
    // `i64::MAX as f64` rounds up to 2^63, which the half-open range excludes.
    // NaN and infinities are outside the range too.
    (i64::MIN as f64..i64::MAX as f64).contains(&ticks).then_some(ticks as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-01-02T03:04:05, from the header test vector of the format spec.
    const TICKS_2026: i64 = 639_029_198_450_000_000;
    const NS_2026: i64 = 1_767_323_045_000_000_000;

    #[test]
    fn converts_ticks_to_ns() {
        assert_eq!(dotnet_ticks_to_ns(UNIX_EPOCH_TICKS), Some(0));
        assert_eq!(dotnet_ticks_to_ns(TICKS_2026), Some(NS_2026));
        assert_eq!(dotnet_ticks_to_ns(UNIX_EPOCH_TICKS - 1), Some(-100));
    }

    #[test]
    fn converts_ticks_at_both_ends_of_the_range() {
        let max = UNIX_EPOCH_TICKS + i64::MAX / NS_PER_TICK;
        let min = UNIX_EPOCH_TICKS + i64::MIN / NS_PER_TICK;
        assert_eq!(dotnet_ticks_to_ns(max), Some(i64::MAX / NS_PER_TICK * NS_PER_TICK));
        assert_eq!(dotnet_ticks_to_ns(max + 1), None);
        assert_eq!(dotnet_ticks_to_ns(min), Some(i64::MIN / NS_PER_TICK * NS_PER_TICK));
        assert_eq!(dotnet_ticks_to_ns(min - 1), None);
    }

    #[test]
    fn rejects_ticks_with_kind_bits() {
        assert_eq!(dotnet_ticks_to_ns(TICKS_2026 | 1 << 62), None);
        assert_eq!(dotnet_ticks_to_ns(TICKS_2026 | i64::MIN), None);
        assert_eq!(dotnet_ticks_to_ns(i64::MIN), None);
    }

    #[test]
    fn converts_ns_back_to_ticks() {
        for ticks in
            [UNIX_EPOCH_TICKS, TICKS_2026, UNIX_EPOCH_TICKS - 1, UNIX_EPOCH_TICKS + i64::MIN / 100]
        {
            assert_eq!(ns_to_dotnet_ticks(dotnet_ticks_to_ns(ticks).unwrap()), ticks);
        }
        assert_eq!(ns_to_dotnet_ticks(99), UNIX_EPOCH_TICKS);
        assert_eq!(ns_to_dotnet_ticks(-1), UNIX_EPOCH_TICKS - 1);
        assert_eq!(ns_to_dotnet_ticks(i64::MAX), UNIX_EPOCH_TICKS + i64::MAX / 100);
        assert_eq!(ns_to_dotnet_ticks(i64::MIN), UNIX_EPOCH_TICKS + i64::MIN / 100 - 1);
    }

    #[test]
    fn rounds_seconds_to_ticks() {
        assert_eq!(seconds_to_ticks(13.2620031), Some(132_620_031));
        assert_eq!(seconds_to_ticks(0.0), Some(0));
        assert_eq!(seconds_to_ticks(-1.5), Some(-15_000_000));
        assert_eq!(seconds_to_ticks(7211.8143334), Some(72_118_143_334));
    }

    #[test]
    fn rejects_unrepresentable_seconds() {
        assert_eq!(seconds_to_ticks(f64::NAN), None);
        assert_eq!(seconds_to_ticks(f64::INFINITY), None);
        assert_eq!(seconds_to_ticks(f64::NEG_INFINITY), None);
        assert_eq!(seconds_to_ticks(1e300), None);
        assert_eq!(seconds_to_ticks(9.3e11), None);
    }
}
