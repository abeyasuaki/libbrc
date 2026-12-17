# Using libbrc from C

The C API is declared in [`crates/brc-ffi/include/brc.h`](../crates/brc-ffi/include/brc.h)
and implemented by the `brc-ffi` crate. It works from C, C++ (the header has
`extern "C"` guards) and any language that can call C functions. Read
[What a recording contains](recordings.md) for the meaning of the data.

## Building and linking

```powershell
cargo build --release -p brc-ffi
```

On Windows this writes to `target/release/`:

| File | Use |
|---|---|
| `brc.dll` | The library. Ship it next to your executable. |
| `brc.dll.lib` | Import library: link against it to use `brc.dll`. |
| `brc.lib` | Static library, to link libbrc into your executable instead. |

`brc.dll` links the C runtime statically and needs only DLLs that ship with
Windows; it does not need the Visual C++ Redistributable.

With MSVC, using the DLL:

```powershell
cl /I crates\brc-ffi\include app.c target\release\brc.dll.lib
```

To link the static library instead, compile with the static C runtime (`/MT`)
and add the system libraries it needs:

```powershell
cl /MT /I crates\brc-ffi\include app.c target\release\brc.lib kernel32.lib ntdll.lib userenv.lib ws2_32.lib dbghelp.lib
```

The list of system libraries can change with the Rust version. Print the
current one with:

```powershell
cargo rustc --release -p brc-ffi --crate-type staticlib -- --print native-static-libs
```

## How the API works

1. `brc_parse` parses a recording held in memory and returns a handle,
   `brc_recording *`.
2. Functions that take the handle read the result. Strings and arrays they
   return point into memory owned by the handle.
3. `brc_recording_free` releases the handle and everything it owns.

The handle does not refer to the input, so you can free the input buffer as
soon as `brc_parse` returns. A handle never changes, so several threads can
read it at the same time.

## Example

```c
#include <stdio.h>
#include <stdlib.h>

#include "brc.h"

/* Reads a whole file; returns NULL on failure. */
static uint8_t *read_file(const char *path, size_t *len);

int main(int argc, char **argv) {
    if (argc < 2 || brc_abi_version() != BRC_ABI_VERSION) {
        return 2;
    }

    size_t len;
    uint8_t *data = read_file(argv[1], &len);
    if (data == NULL) {
        return 1;
    }

    brc_recording *rec;
    brc_error err;
    brc_status status = brc_parse(data, len, &rec, &err);
    free(data); /* the handle keeps its own copy of everything */
    if (status != BRC_OK) {
        fprintf(stderr, "cannot parse: %s\n", err.message);
        return 1;
    }

    brc_header header;
    brc_recording_header(rec, &header);
    printf("%.*s / %.*s\n", (int)header.car_name.len, header.car_name.ptr,
           (int)header.adapter.len, header.adapter.ptr);

    for (size_t i = 0; i < brc_channel_count(rec); i++) {
        brc_channel channel;
        brc_channel_at(rec, i, &channel);
        printf("%10u %s: %zu values\n", channel.id,
               channel.has_def ? channel.name.ptr : "(no definition)", channel.len);
    }

    brc_gps_track gps;
    if (brc_recording_gps(rec, &gps) == BRC_OK) {
        printf("%zu GPS fixes\n", gps.len);
    }

    brc_end end;
    brc_recording_end(rec, &end);
    if (end.kind != BRC_END_COMPLETE) {
        fprintf(stderr, "reading stopped at offset %llu (kind %d)\n",
                (unsigned long long)end.offset, end.kind);
    }

    brc_recording_free(rec);
    return 0;
}
```

`read_file` is left out; any way of loading the file into memory works.

## Strings

A string is a `brc_str`: a pointer to UTF-8 bytes and their length in bytes.
The bytes are also followed by a NUL, so `ptr` can be passed to functions
that expect a C string. A string can, however, contain NUL bytes of its own,
so use `len` when the exact contents matter. A channel without a definition
has empty strings and a `unit_code` of 0.

## Arrays

`brc_channel` and `brc_gps_track` hold a length `len` and pointers to arrays
of `len` `double` values (`t` and `value`, or `t`, `lat` and `lon`). When
`len` is 0, do not dereference the pointers.

## Function reference

| Function | Returns |
|---|---|
| `brc_parse(data, len, &rec, &err)` | `BRC_OK` and a new handle in `rec`, or an error status with NULL in `rec` and the details in `err` (if not NULL). |
| `brc_recording_free(rec)` | Releases the handle. NULL is ignored. |
| `brc_recording_header(rec, &out)` | The header. |
| `brc_unix_ns(rec, t, utc_offset_seconds, &out)` | Unix time in nanoseconds of the record time `t`, or `BRC_E_OUT_OF_RANGE`. |
| `brc_channel_count(rec)` | Number of channels. |
| `brc_channel_at(rec, index, &out)` | The channel at `index`, or `BRC_E_OUT_OF_RANGE`. |
| `brc_channel_by_id(rec, id, &out)` | The channel with the ID, or `BRC_E_NOT_FOUND`. |
| `brc_recording_gps(rec, &out)` | The GPS track, or `BRC_E_NOT_FOUND` if there is none. |
| `brc_dtc_count(rec)` | Number of DTC events (experimental). |
| `brc_dtc_at(rec, index, &out)` | The DTC event at `index`, or `BRC_E_OUT_OF_RANGE`. |
| `brc_diagnostic_count(rec)` | Number of diagnostics. |
| `brc_diagnostic_at(rec, index, &out)` | The diagnostic at `index`, or `BRC_E_OUT_OF_RANGE`. |
| `brc_recording_end(rec, &out)` | How reading the records ended. |
| `brc_abi_version()` | The ABI version of the library. |

### NULL arguments

- `brc_parse` returns `BRC_E_INVALID_ARGUMENT` if `out` is NULL, or if `data`
  is NULL while `len` is not 0. With `len` 0, `data` may be NULL and the
  result is `BRC_E_EMPTY`. `err` may be NULL.
- The other functions that return `brc_status` return
  `BRC_E_INVALID_ARGUMENT` if `rec` or `out` is NULL.
- The `brc_*_count` functions return 0 if `rec` is NULL, and the functions
  that return `void` then do nothing.

On failure, a function leaves `*out` unchanged (except `brc_parse`, which
stores NULL).

## Status codes

| Code | Value | Meaning |
|---|---|---|
| `BRC_OK` | 0 | Success. |
| `BRC_E_INVALID_ARGUMENT` | 1 | A required pointer is NULL. |
| `BRC_E_NO_MEMORY` | 2 | Reserved. An allocation failure currently aborts the process. |
| `BRC_E_EMPTY` | 3 | The input is empty. |
| `BRC_E_NOT_BRC` | 4 | The input is not a `.brc` recording. |
| `BRC_E_TRUNCATED_HEADER` | 5 | The input ends inside the header. |
| `BRC_E_INVALID_HEADER` | 6 | A header field is invalid; `brc_error.offset` gives its offset. |
| `BRC_E_NOT_FOUND` | 7 | No such channel, or no GPS track. |
| `BRC_E_OUT_OF_RANGE` | 8 | Index out of range, or a time that cannot be converted. |

`brc_error.message` is a NUL-terminated UTF-8 description in English.

## Diagnostics and the end

`brc_diagnostic.kind` is one of the `BRC_DIAG_*` constants.
`BRC_DIAG_OTHER` (0) stands for a kind added to the library after your copy
of `brc.h`. `has_channel` tells whether `channel` is set, and `detail` holds
the version for `BRC_DIAG_UNSUPPORTED_VERSION`.

`brc_end.kind` is one of the `BRC_END_*` constants. `offset` is the offset
of the record that stopped reading (0 for `BRC_END_COMPLETE`), and `tag` is
set for `BRC_END_UNKNOWN_TAG` only.

## Compatibility

`BRC_ABI_VERSION` in `brc.h` is the ABI version the header describes, and
`brc_abi_version()` returns the version of the loaded library. Check that
they are equal before using the library: a difference means that the header
and the library do not match.

Inside the library, a Rust panic would abort the process rather than unwind
into C. The parser is written not to panic on any input.
