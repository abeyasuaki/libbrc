using System.Buffers.Binary;
using System.Text;

namespace LibBrc.Tests;

/// <summary>Builds synthetic <c>.brc</c> files.</summary>
internal sealed class BrcFile
{
    /// <summary>2026-01-02T03:04:05 as .NET ticks and as nanoseconds since 1970.</summary>
    public const long StartTicks = 639_029_198_450_000_000;
    public const long StartNs = 1_767_323_045_000_000_000;

    /// <summary>Length of the header written by <see cref="BrcFile()"/>.</summary>
    public const int HeaderLength = 63;

    private readonly List<byte> _bytes = [];

    /// <summary>A file with the header of the format spec test vector.</summary>
    public BrcFile()
        : this(2, "", "My car", "Generic OBD-II", "OBDLink LX", StartTicks)
    {
    }

    public BrcFile(int version, string vin, string carName, string profile, string adapter, long ticks)
    {
        Text("CARSCANNERRECORD").I32(version).Text(vin).Text(carName).Text(profile).Text(adapter).I64(ticks);
    }

    public int Length => _bytes.Count;

    public byte[] Bytes => [.. _bytes];

    public BrcFile Raw(params byte[] bytes)
    {
        _bytes.AddRange(bytes);
        return this;
    }

    public BrcFile SensorDef(uint id, string name, string shortName, int unitCode) =>
        U32(0x00D5_6190).U32(id).Text(name).Text(shortName).I32(unitCode);

    public BrcFile Value(double t, uint id, double value) => U32(0x0127_4350).F64(t).U32(id).F64(value);

    public BrcFile Gps(double t, double lat, double lon) => U32(0x1F76_FB5C).F64(t).F64(lat).F64(lon);

    public BrcFile Dtc(long ticks, string json) => U32(0x16E1_3228).I64(ticks).Text(json);

    public BrcFile U32(uint value)
    {
        Span<byte> bytes = stackalloc byte[4];
        BinaryPrimitives.WriteUInt32LittleEndian(bytes, value);
        return Raw(bytes.ToArray());
    }

    private BrcFile I32(int value) => U32((uint)value);

    private BrcFile I64(long value)
    {
        Span<byte> bytes = stackalloc byte[8];
        BinaryPrimitives.WriteInt64LittleEndian(bytes, value);
        return Raw(bytes.ToArray());
    }

    private BrcFile F64(double value) => I64(BitConverter.DoubleToInt64Bits(value));

    /// <summary>A string with a 7-bit encoded length prefix.</summary>
    private BrcFile Text(string text)
    {
        byte[] utf8 = Encoding.UTF8.GetBytes(text);
        for (uint n = (uint)utf8.Length; ; n >>= 7)
        {
            if (n < 0x80)
            {
                _bytes.Add((byte)n);
                break;
            }
            _bytes.Add((byte)(n | 0x80));
        }
        return Raw(utf8);
    }
}
