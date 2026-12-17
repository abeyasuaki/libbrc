namespace LibBrc.Tests;

/// <summary>
/// Checks against a real recording named by <c>LIBBRC_SAMPLE</c>. Recordings
/// hold private data (adapter addresses, GPS tracks), so none is part of the
/// repository; without the variable the test is skipped.
/// </summary>
public class SampleTests
{
    [Fact]
    public void ParsesTheSampleCompletely()
    {
        string? path = Environment.GetEnvironmentVariable("LIBBRC_SAMPLE");
        Assert.SkipWhen(path is null, "LIBBRC_SAMPLE is not set");

        var recording = Brc.ParseFile(path);

        Assert.True(recording.IsComplete);
        foreach (var channel in recording.Channels)
        {
            Assert.Equal(channel.T.Length, channel.Value.Length);
        }
        int values = recording.Channels.Sum(c => c.Value.Length);
        TestContext.Current.SendDiagnosticMessage(
            $"channels {recording.Channels.Count}, values {values}, gps {recording.Gps?.T.Length ?? 0}, " +
            $"dtcs {recording.Dtcs.Count}, diagnostics {recording.Diagnostics.Count}");
    }
}
