using System.Runtime.InteropServices;

namespace LibBrc;

/// <summary>Declarations of the C API in <c>brc.h</c>.</summary>
internal static unsafe partial class Native
{
    private const string Library = "brc";

    /// <summary><c>BRC_ABI_VERSION</c> of the <c>brc.h</c> these declarations follow.</summary>
    internal const uint AbiVersion = 1;

    internal const int Ok = 0;

    [StructLayout(LayoutKind.Sequential)]
    internal struct Error
    {
        public int Code;
        public ulong Offset;
        public fixed byte Message[256];
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct Str
    {
        public byte* Ptr;
        public nuint Len;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct Header
    {
        public int Version;
        public Str Vin;
        public Str CarName;
        public Str Profile;
        public Str Adapter;
        public long StartTimeNs;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct Channel
    {
        public uint Id;
        public int HasDef;
        public Str Name;
        public Str ShortName;
        public int UnitCode;
        public nuint Len;
        public double* T;
        public double* Value;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct GpsTrack
    {
        public nuint Len;
        public double* T;
        public double* Lat;
        public double* Lon;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct Dtc
    {
        public long TimeNs;
        public Str Json;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct Diagnostic
    {
        public int Kind;
        public uint Count;
        public ulong Offset;
        public int HasChannel;
        public uint Channel;
        public long Detail;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct End
    {
        public int Kind;
        public ulong Offset;
        public uint Tag;
    }

    [LibraryImport(Library, EntryPoint = "brc_parse")]
    internal static partial int Parse(byte* data, nuint len, nint* rec, Error* err);

    [LibraryImport(Library, EntryPoint = "brc_recording_free")]
    internal static partial void Free(nint rec);

    [LibraryImport(Library, EntryPoint = "brc_recording_header")]
    internal static partial void GetHeader(nint rec, Header* header);

    [LibraryImport(Library, EntryPoint = "brc_channel_count")]
    internal static partial nuint ChannelCount(nint rec);

    [LibraryImport(Library, EntryPoint = "brc_channel_at")]
    internal static partial int ChannelAt(nint rec, nuint index, Channel* channel);

    [LibraryImport(Library, EntryPoint = "brc_recording_gps")]
    internal static partial int GetGps(nint rec, GpsTrack* gps);

    [LibraryImport(Library, EntryPoint = "brc_dtc_count")]
    internal static partial nuint DtcCount(nint rec);

    [LibraryImport(Library, EntryPoint = "brc_dtc_at")]
    internal static partial int DtcAt(nint rec, nuint index, Dtc* dtc);

    [LibraryImport(Library, EntryPoint = "brc_diagnostic_count")]
    internal static partial nuint DiagnosticCount(nint rec);

    [LibraryImport(Library, EntryPoint = "brc_diagnostic_at")]
    internal static partial int DiagnosticAt(nint rec, nuint index, Diagnostic* diagnostic);

    [LibraryImport(Library, EntryPoint = "brc_recording_end")]
    internal static partial void GetEnd(nint rec, End* end);

    [LibraryImport(Library, EntryPoint = "brc_abi_version")]
    internal static partial uint GetAbiVersion();
}
