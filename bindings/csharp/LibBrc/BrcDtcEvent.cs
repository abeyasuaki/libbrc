namespace LibBrc;

/// <summary>A diagnostic trouble code event (experimental: not yet seen in real recordings).</summary>
/// <param name="TimeNs">Time of the event, in nanoseconds since 1970-01-01T00:00:00 (local wall-clock time).</param>
/// <param name="Json">Details as a raw JSON string.</param>
public sealed record BrcDtcEvent(long TimeNs, string Json);
