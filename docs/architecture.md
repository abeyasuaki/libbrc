# Architecture

This page describes how the code is organized and why. It is meant for
contributors; to use the library, start with the [README](../README.md).

## Layers

```text
  .NET application          C / C++ application          Rust application
         |                          |                            |
  LibBrc (C#, .NET 10)              |                            |
  bindings/csharp                   |                            |
         |  P/Invoke                |                            |
         +----------> brc.dll / brc.lib (C API) <-- brc.h        |
                      crates/brc-ffi                             |
                             |                                   |
                             +-------------> brc (Rust core) <---+
                                             crates/brc
```

All parsing happens in the Rust core. The C API wraps the core's result in a
handle, and the .NET wrapper copies the C API's result into managed objects.
Each layer adds only what its language needs.

## Repository layout

| Path | Contents |
|---|---|
| `Cargo.toml` | Cargo workspace with the two crates, shared package settings and lints. |
| `.cargo/config.toml` | Links the C runtime statically on Windows (`+crt-static`). |
| `rustfmt.toml` | Formatting settings. |
| `global.json` | Selects Microsoft.Testing.Platform for `dotnet test`. |
| `crates/brc/` | The Rust core. |
| `crates/brc-ffi/` | The C API: Rust source, `include/brc.h`, and a C test program in `tests/c/`. |
| `bindings/csharp/` | The .NET wrapper (`LibBrc`) and its tests (`LibBrc.Tests`). |
| `docs/` | This documentation. |

## Rust core (`crates/brc`)

The core has no dependencies and no `unsafe` code (`#![forbid(unsafe_code)]`).
It never panics on any input: every read is bounds-checked, every length is
validated before use, and arithmetic on values from the file is checked.

### Modules

| Module | Responsibility |
|---|---|
| `cursor` | `Cursor`, a read position in a byte slice. Reads little-endian integers and floats, and strings with a 7-bit encoded length prefix. Each read fails as `Truncated` (the input ends too early) or `Invalid` (the bytes cannot be valid). |
| `time` | Conversions between .NET ticks and nanoseconds since 1970, and the rounding of record times to ticks. |
| `reader` | `Reader`: checks the signature, reads the header, then decodes one record per iteration. Defines `Record` and `Located`. |
| `recording` | `Recording` and its parts (`Header`, `Channel`, `GpsTrack`, ...), and the crate-private `Collector`, which builds a `Recording` from records. |
| `error` | `Error`, `End`, `Diagnostic`, and the crate-private `Diagnostics`, which merges repeated occurrences. |
| `lib.rs` | The public API: re-exports, `parse` and `parse_file`. |

### Data flow

```text
bytes --> Reader::new --> Header
              |
              v
          Reader (Iterator<Item = Located<Record>>) --> Collector::push --> ...
              |                                                              |
              v                                                              v
          End + reader Diagnostics ----------------------------------> Recording
                                       Collector::finish (merges diagnostics)
```

`parse` is `Reader` and `Collector` put together:

1. `Reader::new` checks the signature and reads the header. A problem here
   is an `Error`, and parsing stops.
2. Each call to `Reader::next` decodes one record. A record is returned only
   once all its fields have been read; when a record cannot be read, the
   iterator stores the `End` and returns `None` from then on.
3. `Collector::push` adds each record to its channel, the GPS track or the
   DTC list, and records the channel diagnostics.
4. `Collector::finish` merges the reader's diagnostics with its own, ordered
   by offset, into the `Recording`.

Channels are kept in a `Vec` in order of first appearance, with a
`HashMap<u32, usize>` from ID to position for `Recording::channel`.

### Three levels of problems

A recording that is cut short or slightly irregular still holds useful data,
so problems are reported at three levels instead of failing as a whole:

| Level | Type | Effect |
|---|---|---|
| The header cannot be read | `Error` | Nothing is returned. |
| A record cannot be read | `End` | Reading stops; everything before it is returned. Records have no length field, so the records after it cannot be found. |
| Something is irregular but readable | `Diagnostic` | Reading continues. |

The reader produces the diagnostics it can see in a single record (an
unsupported version, invalid UTF-8); the collector produces those that need
the history of a channel (values before a definition, redefinitions, times
that go backwards). `Diagnostics` keeps one entry per kind and channel with
the first offset and a count, so a damaged recording cannot produce millions
of entries.

Invalid UTF-8 in a record is reported only after the whole record has been
read, so that a record cut off by the end of the input leaves no diagnostic
behind.

### Strings and lengths

A string's length prefix is limited to 5 bytes and to `i32::MAX`, as .NET
writes it. A prefix that breaks these limits is `Invalid`. A length longer
than the rest of the input is `Truncated`, and is detected before any memory
is allocated, so a corrupt length cannot cause a large allocation.

### Times

The start time is stored as .NET ticks (100 ns units since 0001-01-01). It is
converted to nanoseconds since 1970 with checked arithmetic, so a value with
the `DateTime` kind bits set, or one outside the `i64` nanosecond range, is
rejected instead of wrapping around. `Header::unix_ns` rounds the record time
to ticks and computes in `i128`, so it is exact for every input and fails
only when the result does not fit in `i64`.

### Compatibility

The public enums and data structs are `#[non_exhaustive]`, so new record
types, diagnostics, end kinds and fields can be added without a breaking
change.

## C API (`crates/brc-ffi`)

The crate's library is named `brc`, so it builds `brc.dll`, `brc.dll.lib` and
`brc.lib`. It depends on the core under the name `brc_core`.

- `include/brc.h` is written by hand. `src/lib.rs` declares the same types
  with `#[repr(C)]` and their C names.
- `brc_recording`, the opaque handle, owns the core's `Recording` together
  with NUL-terminated copies of every string. The accessor functions return
  views (`brc_str`, `brc_channel`, ...) that point into the handle, so no
  data is copied after parsing.
- All functions that take a handle go through two helpers: `read_into`,
  which checks the pointers, computes the value and writes it to `*out`, and
  `count`.
- Error messages are cut at a UTF-8 character boundary to fit
  `brc_error.message`.
- Panics are not caught. The core does not panic, and a panic inside an
  `extern "C"` function aborts the process instead of unwinding into C.
- `.cargo/config.toml` links the C runtime statically, so `brc.dll` needs no
  Visual C++ Redistributable.

The struct layouts are checked three times: by Rust tests (`src/tests.rs`),
by the C test program (`tests/c/test_brc.c`, compiled against `brc.h`), and
by the .NET tests.

## .NET wrapper (`bindings/csharp`)

| File | Contents |
|---|---|
| `Native.cs` | `LibraryImport` declarations and blittable structs that mirror `brc.h`. |
| `Brc.cs` | `Parse` and `ParseFile`: checks the ABI version, calls `brc_parse`, copies the result, and frees the handle in a `finally` block. |
| `BrcRecording.cs`, `BrcHeader.cs`, ... | The public types. |
| `LibBrc.csproj` | Runs `cargo build --release -p brc-ffi` before building, and copies `brc.dll` to the output and into the package under `runtimes/win-x64/native/`. |

Copying everything at once costs little memory and frees users from managing
native memory or disposing objects. Because the handle is gone after
`Parse`, `BrcHeader.UnixNs` is implemented again in C#, with the same
rounding (half away from zero) and range checks as the Rust code.

## Tests

| Location | What it covers |
|---|---|
| `crates/brc/src/*.rs` | Unit tests of the cursor, time conversion and diagnostics. |
| `crates/brc/tests/common/mod.rs` | A builder for synthetic recordings, shared by the tests below and by the C API tests. |
| `crates/brc/tests/header.rs`, `records.rs`, `parse.rs` | Header, record and channel handling, including every error, end and diagnostic. |
| `crates/brc/tests/robustness.rs` | Truncation at every byte, and deterministic random mutations, checking that reading never panics and stays consistent. |
| `crates/brc/tests/sample.rs` | A real recording named by `LIBBRC_SAMPLE`; skipped without it. |
| `crates/brc-ffi/src/tests.rs` | Struct layouts and every C function, called from Rust. |
| `crates/brc-ffi/tests/c/` | The same through `brc.h` and `brc.dll`, built with MSVC by `run.ps1`. |
| `bindings/csharp/LibBrc.Tests/` | The .NET wrapper, with xUnit v3. |

The random mutation tests stand in for coverage-guided fuzzing, which would
need a nightly toolchain; they run with `cargo test` on stable Rust.
