using System.Text;

namespace LibBrc;

/// <summary>Parses the <c>.brc</c> recordings of the Car Scanner OBD-II app.</summary>
public static unsafe class Brc
{
    /// <summary>Parses a whole recording held in memory.</summary>
    /// <remarks>
    /// Problems after the header do not throw; they are reported by
    /// <see cref="BrcRecording.End"/> and <see cref="BrcRecording.Diagnostics"/>.
    /// </remarks>
    /// <exception cref="BrcException">The header cannot be read.</exception>
    public static BrcRecording Parse(ReadOnlySpan<byte> data)
    {
        CheckAbiVersion();
        nint rec;
        Native.Error error;
        int status;
        fixed (byte* bytes = data)
        {
            status = Native.Parse(bytes, (nuint)data.Length, &rec, &error);
        }
        if (status != Native.Ok)
        {
            var message = new ReadOnlySpan<byte>(error.Message, 256);
            // brc.dll always terminates the message; without a NUL, keep
            // the whole buffer rather than hide the error.
            int nul = message.IndexOf((byte)0);
            if (nul >= 0)
            {
                message = message[..nul];
            }
            throw new BrcException((BrcErrorCode)error.Code, (long)error.Offset, Encoding.UTF8.GetString(message));
        }

        try
        {
            return Copy(rec);
        }
        finally
        {
            Native.Free(rec);
        }
    }

    /// <summary>Reads a file and parses it with <see cref="Parse"/>.</summary>
    /// <exception cref="IOException">The file cannot be read.</exception>
    /// <exception cref="BrcException">The header cannot be read.</exception>
    public static BrcRecording ParseFile(string path) => Parse(File.ReadAllBytes(path));

    private static void CheckAbiVersion()
    {
        uint version = Native.GetAbiVersion();
        if (version != Native.AbiVersion)
        {
            throw new InvalidOperationException(
                $"brc.dll has ABI version {version}, but this wrapper needs {Native.AbiVersion}.");
        }
    }

    /// <summary>Copies everything out of a native recording.</summary>
    private static BrcRecording Copy(nint rec)
    {
        Native.Header h;
        Native.GetHeader(rec, &h);
        var header = new BrcHeader(h.Version, String(h.Vin), String(h.CarName), String(h.Profile), String(h.Adapter), h.StartTimeNs);

        var channels = new BrcChannel[Count(Native.ChannelCount(rec))];
        for (int i = 0; i < channels.Length; i++)
        {
            Native.Channel c;
            Check(Native.ChannelAt(rec, (nuint)i, &c));
            var definition = c.HasDef != 0 ? new BrcChannelDef(String(c.Name), String(c.ShortName), c.UnitCode) : null;
            channels[i] = new BrcChannel(c.Id, definition, Doubles(c.T, c.Len), Doubles(c.Value, c.Len));
        }

        Native.GpsTrack g;
        var gps = Native.GetGps(rec, &g) == Native.Ok
            ? new BrcGpsTrack(Doubles(g.T, g.Len), Doubles(g.Lat, g.Len), Doubles(g.Lon, g.Len))
            : null;

        var dtcs = new BrcDtcEvent[Count(Native.DtcCount(rec))];
        for (int i = 0; i < dtcs.Length; i++)
        {
            Native.Dtc d;
            Check(Native.DtcAt(rec, (nuint)i, &d));
            dtcs[i] = new BrcDtcEvent(d.TimeNs, String(d.Json));
        }

        var diagnostics = new BrcDiagnostic[Count(Native.DiagnosticCount(rec))];
        for (int i = 0; i < diagnostics.Length; i++)
        {
            Native.Diagnostic d;
            Check(Native.DiagnosticAt(rec, (nuint)i, &d));
            var kind = Enum.IsDefined((BrcDiagnosticKind)d.Kind) ? (BrcDiagnosticKind)d.Kind : BrcDiagnosticKind.Other;
            uint? channel = d.HasChannel != 0 ? d.Channel : null;
            diagnostics[i] = new BrcDiagnostic(kind, (long)d.Offset, channel, d.Count, d.Detail);
        }

        Native.End e;
        Native.GetEnd(rec, &e);
        var end = new BrcEnd((BrcEndKind)e.Kind, (long)e.Offset, e.Tag);

        return new BrcRecording(header, channels, gps, dtcs, diagnostics, end);
    }

    private static string String(Native.Str s) => Encoding.UTF8.GetString(s.Ptr, Count(s.Len));

    private static double[] Doubles(double* values, nuint len) => new ReadOnlySpan<double>(values, Count(len)).ToArray();

    private static int Count(nuint n) => checked((int)n);

    /// <summary>Calls on a valid handle with a valid index cannot fail.</summary>
    private static void Check(int status)
    {
        if (status != Native.Ok)
        {
            throw new InvalidOperationException($"brc.dll returned the unexpected status {status}.");
        }
    }
}
