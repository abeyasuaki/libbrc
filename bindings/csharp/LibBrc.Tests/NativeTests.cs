using System.Runtime.CompilerServices;

namespace LibBrc.Tests;

/// <summary>The declarations in <c>Native.cs</c> against <c>brc.h</c> and <c>brc.dll</c>.</summary>
public class NativeTests
{
    [Fact]
    public void StructSizesMatchBrcH()
    {
        Assert.Equal(272, Unsafe.SizeOf<Native.Error>());
        Assert.Equal(16, Unsafe.SizeOf<Native.Str>());
        Assert.Equal(80, Unsafe.SizeOf<Native.Header>());
        Assert.Equal(72, Unsafe.SizeOf<Native.Channel>());
        Assert.Equal(32, Unsafe.SizeOf<Native.GpsTrack>());
        Assert.Equal(24, Unsafe.SizeOf<Native.Dtc>());
        Assert.Equal(32, Unsafe.SizeOf<Native.Diagnostic>());
        Assert.Equal(24, Unsafe.SizeOf<Native.End>());
    }

    [Fact]
    public void TheDllHasTheExpectedAbiVersion()
    {
        Assert.Equal(Native.AbiVersion, Native.GetAbiVersion());
    }
}
