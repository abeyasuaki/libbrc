# libbrc

libbrc reads the `.brc` recordings that the Car Scanner OBD-II app writes
while it logs a drive. It returns the raw data of a recording: the header,
the values of every sensor channel with their times, the GPS track, and DTC
events.

libbrc is an independent project and is not affiliated with the developers of
Car Scanner.

The library has three layers:

| Layer | Where | Use it from |
|---|---|---|
| Rust crate `brc` | [`crates/brc`](crates/brc) | Rust |
| C API (`brc.dll`, `brc.h`) | [`crates/brc-ffi`](crates/brc-ffi) | C, C++ and any language with a C FFI |
| .NET wrapper `LibBrc` | [`bindings/csharp`](bindings/csharp) | C# and other .NET 10 languages |

## Features

- Reads a whole recording into one pair of arrays (times and values) per
  channel, or returns the records one by one in file order (Rust only).
- Never panics or crashes on bad input. A recording that is cut short or
  damaged still returns everything read before the problem, with the reason
  and the byte offset where reading stopped.
- Reports irregularities that do not stop reading, such as values that appear
  before their channel's definition, as diagnostics.
- Converts the record times to Unix time.
- The Rust core has no dependencies and no `unsafe` code.

libbrc returns the data as recorded. It does not resample channels onto a
common time base, convert unit codes into unit names, or interpret DTC
details.

## Quick start

### Rust

```rust
let recording = brc::parse_file("drive.brc")?;
for channel in recording.channels() {
    let name = channel.def.as_ref().map_or("(no definition)", |def| def.name.as_str());
    println!("{} {}: {} values", channel.id, name, channel.value.len());
}
```

See [docs/rust.md](docs/rust.md).

### C

```c
brc_recording *rec;
brc_error err;
if (brc_parse(data, len, &rec, &err) != BRC_OK) {
    fprintf(stderr, "%s\n", err.message);
    return 1;
}
printf("%zu channels\n", brc_channel_count(rec));
brc_recording_free(rec);
```

See [docs/c.md](docs/c.md).

### C#

```csharp
using LibBrc;

var recording = Brc.ParseFile("drive.brc");
foreach (var channel in recording.Channels)
{
    string name = channel.Definition?.Name ?? "(no definition)";
    Console.WriteLine($"{channel.Id} {name}: {channel.Value.Length} values");
}
```

See [docs/csharp.md](docs/csharp.md).

## Documentation

- [What a recording contains](docs/recordings.md): the header, channels,
  times, GPS, DTC events, diagnostics and how reading ends. Read this first;
  it applies to all three layers.
- [Using libbrc from Rust](docs/rust.md)
- [Using libbrc from C](docs/c.md)
- [Using libbrc from C#](docs/csharp.md)
- [Architecture](docs/architecture.md): how the code is organized, for
  contributors.

## Building

Requirements:

- Rust 1.96 or later.
- For the .NET wrapper: the .NET 10 SDK.
- For the C test program: Visual Studio with the C++ build tools.

```powershell
cargo build --release
```

This builds the Rust crate and the C API. On Windows, the C API is written to
`target/release/` as `brc.dll`, its import library `brc.dll.lib`, and the
static library `brc.lib`. The C runtime is linked statically, so `brc.dll`
needs only DLLs that ship with Windows.

```powershell
dotnet build bindings/csharp/LibBrc.slnx
```

This builds the .NET wrapper. It runs `cargo build --release -p brc-ffi`
first and copies `brc.dll` next to the assembly. To package it:

```powershell
dotnet pack bindings/csharp/LibBrc/LibBrc.csproj
```

The package contains `brc.dll` for Windows x64 only.

## Testing

```powershell
cargo test --workspace
```

```powershell
dotnet test --solution bindings/csharp/LibBrc.slnx
```

```powershell
./crates/brc-ffi/tests/c/run.ps1
```

The last command builds a C program with MSVC and checks the C API through
`brc.h` and `brc.dll`.

The tests use synthetic recordings. To also check a real one, set
`LIBBRC_SAMPLE` to its path before running `cargo test` or `dotnet test`, or
pass the path to `run.ps1`. Recordings can contain personal data, such as a
GPS track, so the repository includes none.

## Platforms

The Rust crate is portable. The C API and the .NET wrapper are built and
tested on Windows x64, and the NuGet package contains only the Windows x64
`brc.dll`, so .NET applications must run as x64 processes.

## Acknowledgments

libbrc was written with reference to these projects, which also read Car
Scanner recordings:

| Project | Language | License |
|---|---|---|
| [Exerra/carscanner-parser](https://github.com/Exerra/carscanner-parser) | TypeScript | MIT |
| [rorph/BRC](https://github.com/rorph/BRC) | Python | None stated |
| [zatakon/car_scanner_brc_parser](https://github.com/zatakon/car_scanner_brc_parser) | Python | MIT |

They were used only as sources of information about the file format; no
code was copied from them. The license texts of the MIT-licensed projects
are in [`third-party-licenses`](third-party-licenses).

## License

Licensed under either of

- the MIT License ([LICENSE-MIT](LICENSE-MIT)), or
- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)),

at your option.
