namespace LibBrc.Tests;

public class ParseTests
{
    private const int ValueLength = 24;

    [Fact]
    public void ReadsTheHeader()
    {
        var header = Brc.Parse(new BrcFile().Bytes).Header;

        Assert.Equal(2, header.Version);
        Assert.Equal("", header.Vin);
        Assert.Equal("My car", header.CarName);
        Assert.Equal("Generic OBD-II", header.Profile);
        Assert.Equal("OBDLink LX", header.Adapter);
        Assert.Equal(BrcFile.StartNs, header.StartTimeNs);
        Assert.Equal(new DateTime(2026, 1, 2, 3, 4, 5, DateTimeKind.Unspecified), header.StartTime);
        Assert.Equal(DateTimeKind.Unspecified, header.StartTime.Kind);
    }

    [Fact]
    public void ReadsNonAsciiStrings()
    {
        var file = new BrcFile(2, "", "私の自動車", "p", "a", BrcFile.StartTicks)
            .SensorDef(0, "電圧 (ELM327)", "電圧", 10);

        var recording = Brc.Parse(file.Bytes);

        Assert.Equal("私の自動車", recording.Header.CarName);
        Assert.Equal(new BrcChannelDef("電圧 (ELM327)", "電圧", 10), recording.Channels[0].Definition);
    }

    [Fact]
    public void CollectsValuesPerChannel()
    {
        var file = new BrcFile()
            .SensorDef(12, "Engine speed", "RPM", 6)
            .Value(1.0, 12, 800.0)
            .SensorDef(13, "Vehicle speed", "Speed", 1)
            .Value(1.0, 13, 0.0)
            .Value(2.0, 12, 900.0)
            .Value(2.0, 13, double.NaN);

        var recording = Brc.Parse(file.Bytes);

        Assert.Equal([12u, 13u], recording.Channels.Select(c => c.Id));
        var rpm = recording.FindChannel(12)!;
        Assert.Equal(new BrcChannelDef("Engine speed", "RPM", 6), rpm.Definition);
        Assert.Equal([1.0, 2.0], rpm.T);
        Assert.Equal([800.0, 900.0], rpm.Value);
        Assert.True(double.IsNaN(recording.FindChannel(13)!.Value[1]));
        Assert.Null(recording.FindChannel(14));
        Assert.Null(recording.Gps);
        Assert.Empty(recording.Dtcs);
        Assert.Empty(recording.Diagnostics);
        Assert.True(recording.IsComplete);
        Assert.Equal(new BrcEnd(BrcEndKind.Complete, 0, 0), recording.End);
    }

    [Fact]
    public void CollectsGpsFixesAndDtcEvents()
    {
        var file = new BrcFile()
            .Gps(18.7, 35.0, 139.0)
            .Gps(19.7, 35.001, 139.002)
            .Dtc(BrcFile.StartTicks + 1, """{"code":"P0100"}""");

        var recording = Brc.Parse(file.Bytes);

        var gps = recording.Gps!;
        Assert.Equal([18.7, 19.7], gps.T);
        Assert.Equal([35.0, 35.001], gps.Lat);
        Assert.Equal([139.0, 139.002], gps.Lon);
        Assert.Equal([new BrcDtcEvent(BrcFile.StartNs + 100, """{"code":"P0100"}""")], recording.Dtcs);
    }

    [Fact]
    public void KeepsValuesWithoutADefinitionAndReportsThem()
    {
        var file = new BrcFile().Value(1.0, 9, 1.0).Value(0.5, 9, 2.0);

        var recording = Brc.Parse(file.Bytes);

        var channel = recording.FindChannel(9)!;
        Assert.Null(channel.Definition);
        Assert.Equal([1.0, 2.0], channel.Value);
        Assert.Equal(
            [
                new BrcDiagnostic(BrcDiagnosticKind.ValueBeforeDefinition, BrcFile.HeaderLength, 9, 2, 0),
                new BrcDiagnostic(BrcDiagnosticKind.NonMonotonicTime, BrcFile.HeaderLength + ValueLength, 9, 1, 0),
            ],
            recording.Diagnostics);
    }

    [Fact]
    public void ReportsOtherVersions()
    {
        var file = new BrcFile(3, "", "c", "p", "a", BrcFile.StartTicks);

        var recording = Brc.Parse(file.Bytes);

        Assert.Equal(3, recording.Header.Version);
        Assert.Equal([new BrcDiagnostic(BrcDiagnosticKind.UnsupportedVersion, 17, null, 1, 3)], recording.Diagnostics);
    }

    [Fact]
    public void ReturnsTheRecordsBeforeAnUnknownTag()
    {
        var file = new BrcFile().Value(1.0, 1, 1.0).U32(0xDEAD_BEEF).Value(2.0, 1, 2.0);

        var recording = Brc.Parse(file.Bytes);

        Assert.Equal([1.0], recording.FindChannel(1)!.Value);
        Assert.False(recording.IsComplete);
        Assert.Equal(new BrcEnd(BrcEndKind.UnknownTag, BrcFile.HeaderLength + ValueLength, 0xDEAD_BEEF), recording.End);
    }

    [Fact]
    public void ReportsATruncatedLastRecord()
    {
        var bytes = new BrcFile().Value(1.0, 1, 1.0).Value(2.0, 1, 2.0).Bytes;

        var recording = Brc.Parse(bytes.AsSpan(0, bytes.Length - 1));

        Assert.Equal(new BrcEnd(BrcEndKind.Truncated, BrcFile.HeaderLength + ValueLength, 0), recording.End);
    }

    [Theory]
    [InlineData(new byte[0], BrcErrorCode.Empty, "the input is empty")]
    [InlineData(new byte[] { 0x50, 0x4B, 0x03, 0x04 }, BrcErrorCode.NotBrc, "the input is not a .brc file")]
    [InlineData(new byte[] { 0x10, 0x43, 0x41 }, BrcErrorCode.TruncatedHeader, "the input ends inside the header")]
    public void ThrowsOnHeaderErrors(byte[] data, BrcErrorCode code, string message)
    {
        var exception = Assert.Throws<BrcException>(() => Brc.Parse(data));

        Assert.Equal(code, exception.Code);
        Assert.Equal(0, exception.Offset);
        Assert.Equal(message, exception.Message);
    }

    [Fact]
    public void ThrowsOnAStartTimeOutOfRange()
    {
        var file = new BrcFile(2, "", "c", "p", "a", -1);

        var exception = Assert.Throws<BrcException>(() => Brc.Parse(file.Bytes));

        // magic, version, empty VIN and three 1-byte strings come first.
        const int timeOffset = 17 + 4 + 1 + 3 * 2;
        Assert.Equal(BrcErrorCode.InvalidHeader, exception.Code);
        Assert.Equal(timeOffset, exception.Offset);
        Assert.Equal($"invalid header field at offset {timeOffset}", exception.Message);
    }

    [Fact]
    public void ParsesFiles()
    {
        string path = Path.GetTempFileName();
        try
        {
            File.WriteAllBytes(path, new BrcFile().Value(1.0, 1, 1.0).Bytes);
            Assert.Single(Brc.ParseFile(path).Channels);
        }
        finally
        {
            File.Delete(path);
        }
    }

    [Fact]
    public void ThrowsIOExceptionsForUnreadableFiles()
    {
        string path = Path.Combine(Path.GetTempPath(), $"{Guid.NewGuid()}.brc");

        Assert.Throws<FileNotFoundException>(() => Brc.ParseFile(path));
    }
}
