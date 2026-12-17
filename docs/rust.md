# Using libbrc from Rust

The Rust crate is `brc`. It has no dependencies and no `unsafe` code. Read
[What a recording contains](recordings.md) for the meaning of the data.

## Adding the dependency

The crate is not published on crates.io. Depend on it through Git or a local
path:

```toml
[dependencies]
brc = { git = "https://github.com/abeyasuaki/libbrc" }
# or
brc = { path = "../libbrc/crates/brc" }
```

The crate needs Rust 1.96 or later.

## Parsing a recording

`parse_file` reads a file and parses it; `parse` parses bytes already in
memory. Both return a `Recording`.

```rust
use brc::{End, Recording};

fn main() -> Result<(), brc::Error> {
    let recording: Recording = brc::parse_file("drive.brc")?;

    let header = recording.header();
    println!("{} / {} / {}", header.car_name, header.profile, header.adapter);

    for channel in recording.channels() {
        match &channel.def {
            Some(def) => println!("{:>10} {} [{}]", channel.id, def.name, def.short_name),
            None => println!("{:>10} (no definition)", channel.id),
        }
        println!("{:>10} {} values", "", channel.value.len());
    }

    if let Some(gps) = recording.gps() {
        println!("{} GPS fixes", gps.t.len());
    }

    if *recording.end() != End::Complete {
        eprintln!("reading stopped early: {:?}", recording.end());
    }
    for diagnostic in recording.diagnostics() {
        eprintln!("{diagnostic:?}");
    }
    Ok(())
}
```

A `Recording` does not change after parsing and does not borrow the input,
so it can be kept, cloned, and shared between threads.

### Looking up a channel

`Recording::channel` finds a channel by ID:

```rust
if let Some(rpm) = recording.channel(12) {
    let max = rpm.value.iter().copied().filter(|v| v.is_finite()).fold(f64::NAN, f64::max);
    println!("max {max}");
}
```

`t` and `value` are parallel `Vec<f64>`s of the same length.

### Converting times

`Header::unix_ns` converts a record time to Unix time in nanoseconds. The
second argument is the recording device's UTC offset in seconds:

```rust
fn print_with_unix_time(recording: &brc::Recording, channel: &brc::Channel) {
    let utc_offset_seconds = 9 * 3600; // the device was set to UTC+9
    for (&t, &value) in channel.t.iter().zip(&channel.value) {
        match recording.header().unix_ns(t, utc_offset_seconds) {
            Some(ns) => println!("{ns} {value}"),
            None => println!("(time out of range) {value}"),
        }
    }
}
```

The crate also exports `dotnet_ticks_to_ns` and `ns_to_dotnet_ticks`, which
convert between nanoseconds since 1970-01-01 and .NET ticks (100 ns units
since 0001-01-01), the unit the recording stores its start time in.

## Errors, ends and diagnostics

`parse` and `parse_file` fail only when the header cannot be read:

```rust
match brc::parse(&bytes) {
    Ok(recording) => { /* ... */ }
    Err(brc::Error::NotBrc) => eprintln!("not a .brc recording"),
    Err(error) => eprintln!("{error}"),
}
```

`Error` implements `std::error::Error` and `Display`; `Error::Io` returns the
underlying `std::io::Error` as its source.

Problems after the header are reported by `Recording::end` (an `End`) and
`Recording::diagnostics` (a slice of `Diagnostic`). `is_complete` is a
shortcut for `end() == &End::Complete`.

`Error`, `End`, `DiagnosticKind` and `Record` are `#[non_exhaustive]`, so
`match` on them needs a wildcard arm, and later versions may add variants.
The data structs (`Header`, `Channel`, `ChannelDef`, `GpsTrack`, `DtcEvent`,
`Diagnostic`) are `#[non_exhaustive]` as well: read their public fields, but
do not construct them.

## Reading records one by one

`Reader` returns the records in file order, without collecting them into
channels. Use it to process records as they come, or to see the exact
sequence and the byte offset of each record.

```rust
use brc::{Reader, Record};

let bytes = std::fs::read("drive.brc")?;
let (header, mut reader) = Reader::new(&bytes)?;
println!("recording started at {} ns (local time)", header.start_time_ns);

for located in reader.by_ref() {
    match located.item {
        Record::SensorDef { id, name, .. } => println!("{:>8}: channel {id} is {name}", located.offset),
        Record::Value { t, id, value } => println!("{:>8}: {t:.3} s channel {id} = {value}", located.offset),
        Record::Gps { t, lat, lon } => println!("{:>8}: {t:.3} s at {lat}, {lon}", located.offset),
        Record::Dtc { json, .. } => println!("{:>8}: DTC {json}", located.offset),
        _ => {}
    }
}

println!("ended: {:?}", reader.end());
```

Each item is a `Located<Record>`: the record with its byte `offset` and its
length `len` in bytes. `Reader::end` returns `None` until the iterator has
returned `None`, and then how reading ended. The iterator is fused.

`Reader::diagnostics` reports only what the reader itself can see: an
unsupported version and invalid UTF-8. The diagnostics about channels
(`ValueBeforeDefinition`, `Redefinition`, `NonMonotonicTime`) are produced by
`parse` when it collects the records into channels.

`Reader` borrows the input, so the whole recording must be in memory. The
records it returns own their strings.

## API summary

| Item | Description |
|---|---|
| `parse(&[u8]) -> Result<Recording, Error>` | Parses a recording in memory. |
| `parse_file(path) -> Result<Recording, Error>` | Reads a file and parses it. |
| `Recording` | `header`, `channels`, `channel(id)`, `gps`, `dtcs`, `diagnostics`, `end`, `is_complete`. |
| `Header` | Header fields and `unix_ns(t, utc_offset_seconds)`. |
| `Channel`, `ChannelDef` | A channel's ID, definition, times and values. |
| `GpsTrack` | GPS times, latitudes and longitudes. |
| `DtcEvent` | DTC time and raw JSON (experimental). |
| `Diagnostic`, `DiagnosticKind` | Irregularities that did not stop reading. |
| `End` | How reading the records ended. |
| `Error` | Why the header could not be read. |
| `Reader`, `Record`, `Located` | Records in file order. |
| `dotnet_ticks_to_ns`, `ns_to_dotnet_ticks` | .NET tick conversions. |

Run `cargo doc --open -p brc` for the full API documentation.
