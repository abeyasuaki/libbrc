/*
 * brc.h - C API of libbrc, a reader for the .brc recordings of the
 * Car Scanner OBD-II app.
 *
 * Usage:
 *   1. brc_parse() parses a whole file held in memory and returns a handle.
 *   2. The brc_recording_* and brc_*_at functions read the result. Pointers
 *      they return (strings and arrays) point into the handle and stay valid
 *      until brc_recording_free().
 *   3. brc_recording_free() releases the handle.
 *
 * A parsed recording never changes, so it can be read from several threads
 * at the same time. Strings are UTF-8 with an explicit length; they are also
 * NUL-terminated, but may contain NUL bytes taken from the file.
 *
 * NULL arguments: the functions that take a handle and return brc_status
 * return BRC_E_INVALID_ARGUMENT if `rec` or `out` is NULL, and leave `*out`
 * unchanged on any failure. The brc_*_count() functions return 0, and the
 * functions that return void do nothing, if a pointer is NULL. brc_parse()
 * describes its own rules.
 */
#ifndef BRC_H
#define BRC_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Version of this ABI; compare with brc_abi_version(). */
#define BRC_ABI_VERSION 1

/* Opaque handle to a parsed recording. */
typedef struct brc_recording brc_recording;

typedef enum brc_status {
    BRC_OK = 0,
    BRC_E_INVALID_ARGUMENT = 1,  /* a required pointer is NULL */
    BRC_E_NO_MEMORY = 2,         /* reserved: allocation failure currently aborts */
    BRC_E_EMPTY = 3,             /* the input is empty */
    BRC_E_NOT_BRC = 4,           /* the input is not a .brc file */
    BRC_E_TRUNCATED_HEADER = 5,  /* the input ends inside the header */
    BRC_E_INVALID_HEADER = 6,    /* a header field is invalid */
    BRC_E_NOT_FOUND = 7,         /* no such channel, or no GPS track */
    BRC_E_OUT_OF_RANGE = 8       /* index or time out of range */
} brc_status;

/* Details of a failed brc_parse(). */
typedef struct brc_error {
    brc_status code;
    uint64_t   offset;          /* offset of the invalid field, if any */
    char       message[256];    /* NUL-terminated UTF-8 */
} brc_error;

/* UTF-8 string owned by the recording; also NUL-terminated. */
typedef struct brc_str {
    const char *ptr;
    size_t      len;            /* in bytes, without the terminating NUL */
} brc_str;

/*
 * Parses `len` bytes at `data`. On success, stores a new handle in `*out`.
 * On failure, stores NULL in `*out` and, if `err` is not NULL, the details
 * in `*err`. Problems after the header do not fail; see brc_recording_end()
 * and brc_diagnostic_at().
 *
 * `out` must not be NULL, and `data` may be NULL only if `len` is 0 (which
 * fails with BRC_E_EMPTY); otherwise returns BRC_E_INVALID_ARGUMENT.
 */
brc_status brc_parse(const uint8_t *data, size_t len, brc_recording **out, brc_error *err);

/* Releases a handle; NULL is ignored. */
void brc_recording_free(brc_recording *rec);

typedef struct brc_header {
    int32_t version;
    brc_str vin, car_name, profile, adapter;
    int64_t start_time_ns;      /* local wall-clock time, nanoseconds since 1970-01-01 */
} brc_header;

/* Does nothing if `rec` or `out` is NULL. */
void brc_recording_header(const brc_recording *rec, brc_header *out);

/*
 * Unix time in nanoseconds of the record time `t` (seconds since the start).
 * `utc_offset_seconds` is the UTC offset of the recording device; pass 0 to
 * treat the local wall-clock time as UTC. Returns BRC_E_OUT_OF_RANGE if `t`
 * is not finite or the result does not fit in int64_t.
 */
brc_status brc_unix_ns(const brc_recording *rec, double t, int32_t utc_offset_seconds, int64_t *out);

typedef struct brc_channel {
    uint32_t      id;
    int32_t       has_def;      /* 0 if values appeared without a definition */
    brc_str       name, short_name;   /* empty if has_def is 0 */
    int32_t       unit_code;    /* 0 if has_def is 0 */
    size_t        len;
    const double *t;            /* seconds since the start, as recorded */
    const double *value;
} brc_channel;

/*
 * Channels are in order of the first appearance of their definition or value.
 * brc_channel_count() returns 0 if `rec` is NULL.
 */
size_t     brc_channel_count(const brc_recording *rec);
brc_status brc_channel_at(const brc_recording *rec, size_t index, brc_channel *out);
brc_status brc_channel_by_id(const brc_recording *rec, uint32_t id, brc_channel *out);

typedef struct brc_gps_track {
    size_t        len;          /* at least 1 */
    const double *t, *lat, *lon;
} brc_gps_track;

/* Returns BRC_E_NOT_FOUND if the recording has no GPS track. */
brc_status brc_recording_gps(const brc_recording *rec, brc_gps_track *out);

/* DTC events are experimental: they have not been seen in real recordings. */
typedef struct brc_dtc {
    int64_t time_ns;            /* local wall-clock time, nanoseconds since 1970-01-01 */
    brc_str json;
} brc_dtc;

/* Returns 0 if `rec` is NULL. */
size_t     brc_dtc_count(const brc_recording *rec);
brc_status brc_dtc_at(const brc_recording *rec, size_t index, brc_dtc *out);

#define BRC_DIAG_OTHER                   0  /* a kind newer than this header */
#define BRC_DIAG_UNSUPPORTED_VERSION     1  /* detail: the version */
#define BRC_DIAG_INVALID_UTF8            2
#define BRC_DIAG_VALUE_BEFORE_DEFINITION 3
#define BRC_DIAG_REDEFINITION            4
#define BRC_DIAG_NON_MONOTONIC_TIME      5

typedef struct brc_diagnostic {
    int32_t  kind;              /* BRC_DIAG_* */
    uint32_t count;             /* number of occurrences */
    uint64_t offset;            /* offset of the first occurrence */
    int32_t  has_channel;
    uint32_t channel;
    int64_t  detail;            /* kind-specific, e.g. the version for BRC_DIAG_UNSUPPORTED_VERSION */
} brc_diagnostic;

/* Returns 0 if `rec` is NULL. */
size_t     brc_diagnostic_count(const brc_recording *rec);
brc_status brc_diagnostic_at(const brc_recording *rec, size_t index, brc_diagnostic *out);

#define BRC_END_COMPLETE    0   /* the input ended at a record boundary */
#define BRC_END_TRUNCATED   1   /* the input ended inside the record at offset */
#define BRC_END_UNKNOWN_TAG 2   /* the record at offset has an unknown tag */
#define BRC_END_MALFORMED   3   /* the record at offset is invalid */

typedef struct brc_end {
    int32_t  kind;              /* BRC_END_* */
    uint64_t offset;
    uint32_t tag;               /* valid for BRC_END_UNKNOWN_TAG only */
} brc_end;

/* Does nothing if `rec` or `out` is NULL. */
void brc_recording_end(const brc_recording *rec, brc_end *out);

uint32_t brc_abi_version(void);

#ifdef __cplusplus
}
#endif

#endif /* BRC_H */
