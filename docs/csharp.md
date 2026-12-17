# Using libbrc from C#

The .NET wrapper is the `LibBrc` library in [`bindings/csharp`](../bindings/csharp).
It targets .NET 10 and calls the C API in `brc.dll`. Read
[What a recording contains](recordings.md) for the meaning of the data.

## Adding the library

The package is not published on NuGet. Either reference the project:

```xml
<ItemGroup>
  <ProjectReference Include="..\libbrc\bindings\csharp\LibBrc\LibBrc.csproj" />
</ItemGroup>
```

or build the package and add it from a local folder:

```powershell
dotnet pack bindings/csharp/LibBrc/LibBrc.csproj -o ./packages
```

Building `LibBrc` runs `cargo build --release -p brc-ffi` first, so Rust must
be installed. To use a `brc.dll` that is already in `target/release/`, build
with `-p:BuildNative=false`.

`brc.dll` exists for Windows x64 only. It is copied next to your assembly
(or placed under `runtimes/win-x64/native/` in the package), and your
application must run as an x64 process. On Windows on Arm, run it as an x64
process under emulation.

## Parsing a recording

`Brc.ParseFile` reads a file and parses it; `Brc.Parse` parses bytes already
in memory (`ReadOnlySpan<byte>`). Both return a `BrcRecording`.

```csharp
using LibBrc;

var recording = Brc.ParseFile("drive.brc");

var header = recording.Header;
Console.WriteLine($"{header.CarName} / {header.Profile} / {header.Adapter}");
Console.WriteLine($"started at {header.StartTime} (local time of the device)");

foreach (var channel in recording.Channels)
{
    string name = channel.Definition?.Name ?? "(no definition)";
    Console.WriteLine($"{channel.Id,10} {name}: {channel.Value.Length} values");
}

if (recording.Gps is { } gps)
{
    Console.WriteLine($"{gps.T.Length} GPS fixes");
}

if (!recording.IsComplete)
{
    Console.Error.WriteLine($"reading stopped early: {recording.End}");
}
foreach (var diagnostic in recording.Diagnostics)
{
    Console.Error.WriteLine(diagnostic);
}
```

`Parse` copies the whole result into managed arrays and objects and releases
the native memory before it returns. A `BrcRecording` therefore needs no
disposal and holds no native resources. The library never modifies it after
parsing, so it can be read from several threads at the same time. The arrays
(`T`, `Value`, ...) are plain `double[]`; do not modify them if other code
reads the same recording.

### Looking up a channel

```csharp
if (recording.FindChannel(12) is { } rpm)
{
    double max = rpm.Value.Where(double.IsFinite).DefaultIfEmpty(double.NaN).Max();
    Console.WriteLine($"max {max}");
}
```

`T` and `Value` are `double[]` arrays of the same length.

### Converting times

`BrcHeader.StartTime` is the start time as a `DateTime` with
`DateTimeKind.Unspecified`, because it is the device's local time.
`StartTimeNs` is the same instant in nanoseconds since 1970-01-01T00:00:00.

`BrcHeader.UnixNs` converts a record time to Unix time in nanoseconds, given
the recording device's UTC offset. It returns `null` if the time is not
finite or the result is out of range.

```csharp
static void PrintWithUtcTime(BrcRecording recording, BrcChannel channel)
{
    var utcOffset = TimeSpan.FromHours(9); // the device was set to UTC+9
    for (int i = 0; i < channel.T.Length; i++)
    {
        long? ns = recording.Header.UnixNs(channel.T[i], utcOffset);
        string time = ns is long value
            ? DateTime.UnixEpoch.AddTicks(value / 100).ToString("O")
            : "(time out of range)";
        Console.WriteLine($"{time} {channel.Value[i]}");
    }
}
```

## Errors, ends and diagnostics

`Parse` and `ParseFile` throw `BrcException` only when the header cannot be
read. `Code` tells why, and `Offset` gives the offset of the invalid field for
`BrcErrorCode.InvalidHeader`.

```csharp
try
{
    var recording = Brc.ParseFile(path);
}
catch (BrcException e) when (e.Code == BrcErrorCode.NotBrc)
{
    Console.Error.WriteLine("not a .brc recording");
}
```

Other exceptions:

- `ParseFile` throws the usual `IOException`s, such as
  `FileNotFoundException`, if the file cannot be read.
- `DllNotFoundException` or `BadImageFormatException` means that `brc.dll`
  could not be loaded: it is not next to the application, or the process is
  not x64.
- `InvalidOperationException` means that the `brc.dll` found has a different
  ABI version than the wrapper expects.

Problems after the header are reported by `BrcRecording.End` (a `BrcEnd`)
and `BrcRecording.Diagnostics` (a list of `BrcDiagnostic`). `IsComplete` is
true when `End.Kind` is `BrcEndKind.Complete`.

`BrcDiagnostic` has `Kind`, `Offset`, `Channel` (null when no channel is
concerned), `Count`, and `Detail`, which holds the version for
`BrcDiagnosticKind.UnsupportedVersion`. A kind added to the native library
after the wrapper was built appears as `BrcDiagnosticKind.Other`.

## API summary

| Type | Members |
|---|---|
| `Brc` | `Parse(ReadOnlySpan<byte>)`, `ParseFile(string)` |
| `BrcRecording` | `Header`, `Channels`, `FindChannel(id)`, `Gps`, `Dtcs`, `Diagnostics`, `End`, `IsComplete` |
| `BrcHeader` | `Version`, `Vin`, `CarName`, `Profile`, `Adapter`, `StartTimeNs`, `StartTime`, `UnixNs(t, utcOffset)` |
| `BrcChannel` | `Id`, `Definition`, `T`, `Value` |
| `BrcChannelDef` | `Name`, `ShortName`, `UnitCode` |
| `BrcGpsTrack` | `T`, `Lat`, `Lon` |
| `BrcDtcEvent` | `TimeNs`, `Json` (experimental) |
| `BrcDiagnostic` | `Kind`, `Offset`, `Channel`, `Count`, `Detail` |
| `BrcEnd` | `Kind`, `Offset`, `Tag` |
| `BrcException` | `Code`, `Offset`, `Message` |

`BrcChannelDef`, `BrcDtcEvent`, `BrcDiagnostic` and `BrcEnd` are records, so
they compare by value and print their contents.
