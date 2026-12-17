namespace LibBrc.Tests;

/// <summary>The same cases as the Rust tests of <c>Header::unix_ns</c>.</summary>
public class UnixNsTests
{
    private static readonly BrcHeader Header = Brc.Parse(new BrcFile().Bytes).Header;

    [Fact]
    public void ConvertsRecordTimesToUnixTime()
    {
        Assert.Equal(BrcFile.StartNs, Header.UnixNs(0.0, TimeSpan.Zero));
        Assert.Equal(BrcFile.StartNs + 13_262_003_100, Header.UnixNs(13.2620031, TimeSpan.Zero));
    }

    [Fact]
    public void SubtractsTheUtcOffset()
    {
        // A device at UTC+9 recorded 9 hours ahead of UTC.
        Assert.Equal(BrcFile.StartNs - 32_400_000_000_000, Header.UnixNs(0.0, TimeSpan.FromHours(9)));
        Assert.Equal(
            BrcFile.StartNs - 1_500_000_000 + 3_600_000_000_000,
            Header.UnixNs(-1.5, TimeSpan.FromHours(-1)));
    }

    [Fact]
    public void RoundsToTicksHalfAwayFromZero()
    {
        Assert.Equal(BrcFile.StartNs + 100, Header.UnixNs(0.5e-7, TimeSpan.Zero));
        Assert.Equal(BrcFile.StartNs - 100, Header.UnixNs(-0.5e-7, TimeSpan.Zero));
    }

    [Theory]
    [InlineData(double.NaN)]
    [InlineData(double.PositiveInfinity)]
    [InlineData(double.NegativeInfinity)]
    [InlineData(1e10)]
    [InlineData(1e30)]
    public void ReturnsNullOutOfRange(double t)
    {
        Assert.Null(Header.UnixNs(t, TimeSpan.Zero));
    }
}
