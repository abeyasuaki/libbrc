namespace LibBrc;

/// <summary>The GPS fixes of a recording; never empty.</summary>
public sealed class BrcGpsTrack
{
    internal BrcGpsTrack(double[] t, double[] lat, double[] lon)
    {
        T = t;
        Lat = lat;
        Lon = lon;
    }

    /// <summary>Seconds since the start of the recording.</summary>
    public double[] T { get; }

    /// <summary>Latitudes in decimal degrees.</summary>
    public double[] Lat { get; }

    /// <summary>Longitudes in decimal degrees.</summary>
    public double[] Lon { get; }
}
