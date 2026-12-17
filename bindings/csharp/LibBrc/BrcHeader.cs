namespace LibBrc;

/// <summary>The header of a recording.</summary>
public sealed class BrcHeader
{
    private const long NsPerTick = 100;

    internal BrcHeader(int version, string vin, string carName, string profile, string adapter, long startTimeNs)
    {
        Version = version;
        Vin = vin;
        CarName = carName;
        Profile = profile;
        Adapter = adapter;
        StartTimeNs = startTimeNs;
    }

    /// <summary>Format version (2 in all files seen so far).</summary>
    public int Version { get; }

    /// <summary>Vehicle identification number; may be empty.</summary>
    public string Vin { get; }

    /// <summary>Vehicle name given by the user.</summary>
    public string CarName { get; }

    /// <summary>Vehicle profile selected in the app.</summary>
    public string Profile { get; }

    /// <summary>OBD adapter name.</summary>
    public string Adapter { get; }

    /// <summary>
    /// Start of the recording, in nanoseconds since 1970-01-01T00:00:00 of the
    /// local wall-clock time of the recording device.
    /// </summary>
    public long StartTimeNs { get; }

    /// <summary>
    /// The same instant as <see cref="StartTimeNs"/>, exactly, with
    /// <see cref="DateTimeKind.Unspecified"/>.
    /// </summary>
    public DateTime StartTime => new(StartTimeNs / NsPerTick + DateTime.UnixEpoch.Ticks, DateTimeKind.Unspecified);

    /// <summary>
    /// Unix time in nanoseconds of the record time <paramref name="t"/>
    /// (seconds since the start).
    /// </summary>
    /// <param name="t">Seconds since the start of the recording.</param>
    /// <param name="utcOffset">
    /// UTC offset of the recording device; <see cref="TimeSpan.Zero"/> treats
    /// the local wall-clock time as UTC.
    /// </param>
    /// <returns>
    /// <see langword="null"/> if <paramref name="t"/> is not finite or the
    /// result is out of range.
    /// </returns>
    public long? UnixNs(double t, TimeSpan utcOffset)
    {
        // Same as Header::unix_ns of the Rust crate: f64::round rounds half
        // away from zero, and the range check excludes 2^63.
        double ticks = Math.Round(t * TimeSpan.TicksPerSecond, MidpointRounding.AwayFromZero);
        if (!(ticks >= long.MinValue && ticks < long.MaxValue))
        {
            return null;
        }
        Int128 ns = StartTimeNs + (Int128)(long)ticks * NsPerTick - (Int128)utcOffset.Ticks * NsPerTick;
        return ns >= long.MinValue && ns <= long.MaxValue ? (long)ns : null;
    }
}
