namespace LibBrc;

/// <summary>The values of one channel.</summary>
public sealed class BrcChannel
{
    internal BrcChannel(uint id, BrcChannelDef? definition, double[] t, double[] value)
    {
        Id = id;
        Definition = definition;
        T = t;
        Value = value;
    }

    /// <summary>Channel ID.</summary>
    public uint Id { get; }

    /// <summary>Definition; <see langword="null"/> if values appeared without a definition.</summary>
    public BrcChannelDef? Definition { get; }

    /// <summary>Seconds since the start of the recording, as recorded, in file order.</summary>
    public double[] T { get; }

    /// <summary>Values, in file order; may contain infinities and NaN.</summary>
    public double[] Value { get; }
}

/// <summary>The definition of a channel.</summary>
/// <param name="Name">Name, in the display language of the app.</param>
/// <param name="ShortName">Short name.</param>
/// <param name="UnitCode">Raw unit code.</param>
public sealed record BrcChannelDef(string Name, string ShortName, int UnitCode);
