# What a recording contains

This page describes the data libbrc returns. The names here are those of the
Rust crate; the C API and the .NET wrapper return the same data under the
names listed in [the table at the end](#names-in-each-layer).

## Overview

A recording holds a header followed by records. libbrc reads the whole
recording and returns:

- the **header**: the vehicle, the adapter and the start time;
- the **channels**: for each sensor, its definition and all its values with
  their times;
- the **GPS track**, if the recording has GPS fixes;
- the **DTC events** (experimental);
- the **diagnostics**: irregularities that did not stop reading;
- the **end**: whether reading reached the end of the input, and if not, why
  and where it stopped.

A header that cannot be read is an error, and nothing else is returned. Any
problem after the header only stops reading, and everything read before it
is returned.

## Header

| Field | Meaning |
|---|---|
| `version` | Format version. All known recordings have version 2. |
| `vin` | Vehicle identification number; may be empty. |
| `car_name` | Vehicle name given by the user. |
| `profile` | Vehicle profile selected in the app. |
| `adapter` | OBD adapter name. |
| `start_time_ns` | Start of the recording, in nanoseconds since 1970-01-01T00:00:00 of the recording device's **local** time. |

A version other than 2 does not stop reading: libbrc reads the recording as
version 2 and reports an `UnsupportedVersion` diagnostic.

## Times

Record times are seconds since the start of the recording, as `f64`
(`double`) values. They are stored rounded to 100 ns.

The start time is the local wall-clock time of the device that made the
recording, not UTC, and the header does not record the device's time zone.
To get a point in time, pass the device's UTC offset to `unix_ns`:

```text
unix_ns(t, utc_offset_seconds) = start_time_ns + t - utc_offset_seconds   (in nanoseconds)
```

`t` is first rounded to the nearest 100 ns, halfway values away from zero.
The result is `None` (null in C# and `BRC_E_OUT_OF_RANGE` in C) if `t` is not
finite or the result does not fit in a signed 64-bit integer. Pass an offset
of 0 to treat the local time as UTC, for example to show wall-clock times.

## Channels

Each sensor the app logged is a **channel**, identified by a 32-bit ID.

| Field | Meaning |
|---|---|
| `id` | Channel ID. |
| `def` | The channel's definition, or none if the recording has values for the channel but no definition. |
| `def.name` | Name, in the display language the app was set to. |
| `def.short_name` | Short name. |
| `def.unit_code` | Unit, as the app's raw integer code. libbrc does not map codes to unit names. |
| `t` | Times of the values, in seconds since the start, in file order. |
| `value` | The values, in file order. They may include infinities and NaN. |

`t` and `value` always have the same length. The channels are listed in the
order in which each first appeared in the recording, as a definition or as a
value. Names depend on the app's language, so use the ID to match channels
across recordings.

Values are kept in file order, even where the times of a channel go
backwards; libbrc reports that as a `NonMonotonicTime` diagnostic and does
not sort. Channels are not resampled: each has its own times.

## GPS track

GPS fixes are kept apart from the channels, as three arrays of equal length:
`t` (seconds since the start), `lat` and `lon` (decimal degrees). A recording
without any fix has no GPS track at all, rather than an empty one.

## DTC events

A DTC (diagnostic trouble code) event has a time, in nanoseconds since
1970-01-01T00:00:00 local time, and its details as a raw JSON string. Support
is **experimental**: DTC records have not been seen in real recordings, so
their decoding is untested against real data.

## Diagnostics

Diagnostics report irregularities that did not stop reading.

| Kind | Meaning | Offset points at |
|---|---|---|
| `UnsupportedVersion` | The format version is not 2; reading continued as version 2. Carries the version. | the version field |
| `InvalidUtf8` | A string is not valid UTF-8; invalid bytes were replaced with U+FFFD. | the string |
| `ValueBeforeDefinition` | Values of a channel appeared before its definition, or without any. The values are kept. | the record |
| `Redefinition` | A channel was defined again. The later definition is kept. | the record |
| `NonMonotonicTime` | The time of a value is earlier than that of the previous value of the same channel. | the record |

Repeated occurrences of one kind for one channel are merged into a single
diagnostic that keeps the offset of the first occurrence and counts them. A
diagnostic about a channel names the channel. The diagnostics are ordered by
offset.

New kinds may be added in later versions; handle unknown kinds.

## How reading ends

Records have no length field, so reading has to stop at the first record it
cannot decode. The **end** tells where and why:

| End | Meaning |
|---|---|
| `Complete` | The input ended exactly after a record. |
| `Truncated` | The input ended inside a record, for example because the file was copied while the app was still writing it. |
| `UnknownTag` | A record has a type libbrc does not know. Carries the tag. |
| `Malformed` | A record holds an invalid value, such as a malformed string length. |

Except for `Complete`, the end carries the offset of the record that stopped
reading. The records before it are returned in full; a partly read record is
never returned.

To check that a recording is exactly as expected, check that reading ended
as `Complete` and that there are no diagnostics.

## Errors

These problems stop parsing before any record is read:

| Error | Meaning |
|---|---|
| I/O error | The file could not be read (when parsing a file by path). |
| Empty | The input is empty. |
| Not a recording | The input does not start with the signature of a `.brc` recording. |
| Truncated header | The input ends inside the header. |
| Invalid header | A header field is invalid: a malformed string length, or a start time out of the representable range. Carries the field's offset. |

## Names in each layer

| Data | Rust (`brc`) | C (`brc.h`) | .NET (`LibBrc`) |
|---|---|---|---|
| Parse | `parse`, `parse_file` | `brc_parse` | `Brc.Parse`, `Brc.ParseFile` |
| Recording | `Recording` | `brc_recording *` | `BrcRecording` |
| Header | `Header` | `brc_header` | `BrcHeader` |
| Start time | `start_time_ns` | `start_time_ns` | `StartTimeNs`, `StartTime` |
| Unix time | `Header::unix_ns` | `brc_unix_ns` | `BrcHeader.UnixNs` |
| Channel | `Channel` | `brc_channel` | `BrcChannel` |
| Definition | `ChannelDef` | fields of `brc_channel` with `has_def` | `BrcChannelDef` |
| GPS track | `GpsTrack` | `brc_gps_track` | `BrcGpsTrack` |
| DTC event | `DtcEvent` | `brc_dtc` | `BrcDtcEvent` |
| Diagnostic | `Diagnostic`, `DiagnosticKind` | `brc_diagnostic`, `BRC_DIAG_*` | `BrcDiagnostic`, `BrcDiagnosticKind` |
| End | `End` | `brc_end`, `BRC_END_*` | `BrcEnd`, `BrcEndKind` |
| Error | `Error` | `brc_status`, `brc_error` | `BrcException`, `BrcErrorCode` |
