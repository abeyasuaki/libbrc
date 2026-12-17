namespace LibBrc;

/// <summary>A parsed recording, copied into managed memory.</summary>
public sealed class BrcRecording
{
    private readonly Dictionary<uint, BrcChannel> _channelsById;

    internal BrcRecording(
        BrcHeader header,
        IReadOnlyList<BrcChannel> channels,
        BrcGpsTrack? gps,
        IReadOnlyList<BrcDtcEvent> dtcs,
        IReadOnlyList<BrcDiagnostic> diagnostics,
        BrcEnd end)
    {
        Header = header;
        Channels = channels;
        Gps = gps;
        Dtcs = dtcs;
        Diagnostics = diagnostics;
        End = end;
        _channelsById = new Dictionary<uint, BrcChannel>(channels.Count);
        foreach (var channel in channels)
        {
            _channelsById.Add(channel.Id, channel);
        }
    }

    /// <summary>The header.</summary>
    public BrcHeader Header { get; }

    /// <summary>The channels, in order of the first appearance of their definition or value.</summary>
    public IReadOnlyList<BrcChannel> Channels { get; }

    /// <summary>The GPS fixes; <see langword="null"/> if the file has no GPS record.</summary>
    public BrcGpsTrack? Gps { get; }

    /// <summary>The DTC events (experimental: not yet seen in real recordings).</summary>
    public IReadOnlyList<BrcDtcEvent> Dtcs { get; }

    /// <summary>The diagnostics, in order of first occurrence.</summary>
    public IReadOnlyList<BrcDiagnostic> Diagnostics { get; }

    /// <summary>How reading the records ended.</summary>
    public BrcEnd End { get; }

    /// <summary>Whether the records ended exactly at the end of the input.</summary>
    public bool IsComplete => End.Kind == BrcEndKind.Complete;

    /// <summary>The channel with the given ID, or <see langword="null"/>.</summary>
    public BrcChannel? FindChannel(uint id) => _channelsById.GetValueOrDefault(id);
}
