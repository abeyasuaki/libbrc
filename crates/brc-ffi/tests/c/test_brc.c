/*
 * test_brc.c - checks the C API through brc.h and brc.dll.
 *
 * Usage: test_brc [file.brc]
 * With a file, also prints a summary of it.
 */
#define _CRT_SECURE_NO_WARNINGS
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "brc.h"

static int failures = 0;

#define CHECK(cond)                                                          \
    do {                                                                     \
        if (!(cond)) {                                                       \
            fprintf(stderr, "%s:%d: CHECK(%s) failed\n", __FILE__, __LINE__, \
                    #cond);                                                  \
            failures++;                                                      \
        }                                                                    \
    } while (0)

/* 2026-01-02T03:04:05 as .NET ticks and as nanoseconds since 1970. */
#define START_TICKS 639029198450000000LL
#define START_NS 1767323045000000000LL

/* ---- A synthetic file ------------------------------------------------- */

typedef struct buffer {
    uint8_t bytes[512];
    size_t len;
} buffer;

/* Every write goes through put(), which stops the program on overflow. */
static void put(buffer *b, const void *data, size_t n) {
    if (n > sizeof b->bytes - b->len) {
        fprintf(stderr, "the test file does not fit in the buffer\n");
        exit(2);
    }
    memcpy(b->bytes + b->len, data, n);
    b->len += n;
}

static void put_le(buffer *b, uint64_t v, size_t n) {
    for (size_t i = 0; i < n; i++) {
        uint8_t byte = (uint8_t)(v >> (8 * i));
        put(b, &byte, 1);
    }
}

static void put_f64(buffer *b, double v) {
    uint64_t bits;
    memcpy(&bits, &v, sizeof bits);
    put_le(b, bits, 8);
}

/* A string shorter than 128 bytes, with a 1-byte length prefix. */
static void put_str(buffer *b, const char *s) {
    size_t n = strlen(s);
    if (n >= 128) {
        fprintf(stderr, "put_str supports strings shorter than 128 bytes only\n");
        exit(2);
    }
    put_le(b, n, 1);
    put(b, s, n);
}

static void put_header(buffer *b) {
    put(b, "\x10" "CARSCANNERRECORD", 17);
    put_le(b, 2, 4);
    put_str(b, "");
    put_str(b, "My car");
    put_str(b, "Generic OBD-II");
    put_str(b, "OBDLink LX");
    put_le(b, (uint64_t)START_TICKS, 8);
}

static void put_sensor_def(buffer *b, uint32_t id, const char *name, const char *short_name,
                           int32_t unit_code) {
    put_le(b, 0x00D56190, 4);
    put_le(b, id, 4);
    put_str(b, name);
    put_str(b, short_name);
    put_le(b, (uint32_t)unit_code, 4);
}

static void put_value(buffer *b, double t, uint32_t id, double value) {
    put_le(b, 0x01274350, 4);
    put_f64(b, t);
    put_le(b, id, 4);
    put_f64(b, value);
}

static void put_gps(buffer *b, double t, double lat, double lon) {
    put_le(b, 0x1F76FB5C, 4);
    put_f64(b, t);
    put_f64(b, lat);
    put_f64(b, lon);
}

static void put_dtc(buffer *b, int64_t ticks, const char *json) {
    put_le(b, 0x16E13228, 4);
    put_le(b, (uint64_t)ticks, 8);
    put_str(b, json);
}

/* ---- Tests ------------------------------------------------------------- */

/* The layout must match the Rust declarations (see src/tests.rs). */
static void test_layout(void) {
    CHECK(sizeof(brc_status) == 4);
    CHECK(sizeof(brc_error) == 272 && offsetof(brc_error, message) == 16);
    CHECK(sizeof(brc_str) == 16);
    CHECK(sizeof(brc_header) == 80 && offsetof(brc_header, start_time_ns) == 72);
    CHECK(sizeof(brc_channel) == 72 && offsetof(brc_channel, len) == 48);
    CHECK(sizeof(brc_gps_track) == 32);
    CHECK(sizeof(brc_dtc) == 24);
    CHECK(sizeof(brc_diagnostic) == 32 && offsetof(brc_diagnostic, detail) == 24);
    CHECK(sizeof(brc_end) == 24 && offsetof(brc_end, tag) == 16);
    CHECK(brc_abi_version() == BRC_ABI_VERSION);
}

static int str_is(brc_str s, const char *expected) {
    return s.len == strlen(expected) && memcmp(s.ptr, expected, s.len) == 0 && s.ptr[s.len] == '\0';
}

static void test_recording(void) {
    buffer b = {0};
    put_header(&b);
    put_sensor_def(&b, 12, "Engine speed", "RPM", 6);
    put_value(&b, 1.0, 12, 800.0);
    size_t backwards = b.len;
    put_value(&b, 0.5, 12, 900.0);
    size_t undefined = b.len;
    put_value(&b, 1.0, 99, 1.5);
    put_gps(&b, 1.0, 35.0, 139.0);
    put_dtc(&b, START_TICKS, "{\"code\":\"P0100\"}");
    size_t unknown = b.len;
    put_le(&b, 0xDEADBEEF, 4);

    brc_recording *rec = NULL;
    CHECK(brc_parse(b.bytes, b.len, &rec, NULL) == BRC_OK);
    if (rec == NULL) {
        return;
    }

    brc_header header;
    brc_recording_header(rec, &header);
    CHECK(header.version == 2);
    CHECK(str_is(header.vin, ""));
    CHECK(str_is(header.car_name, "My car"));
    CHECK(str_is(header.profile, "Generic OBD-II"));
    CHECK(str_is(header.adapter, "OBDLink LX"));
    CHECK(header.start_time_ns == START_NS);

    int64_t ns = 0;
    CHECK(brc_unix_ns(rec, 1.5, 3600, &ns) == BRC_OK);
    CHECK(ns == START_NS + 1500000000LL - 3600000000000LL);
    CHECK(brc_unix_ns(rec, 1e10, 0, &ns) == BRC_E_OUT_OF_RANGE);

    brc_channel channel;
    CHECK(brc_channel_count(rec) == 2);
    CHECK(brc_channel_at(rec, 0, &channel) == BRC_OK);
    CHECK(channel.id == 12 && channel.has_def && channel.unit_code == 6);
    CHECK(str_is(channel.name, "Engine speed") && str_is(channel.short_name, "RPM"));
    CHECK(channel.len == 2);
    CHECK(channel.t[0] == 1.0 && channel.t[1] == 0.5);
    CHECK(channel.value[0] == 800.0 && channel.value[1] == 900.0);
    CHECK(brc_channel_by_id(rec, 99, &channel) == BRC_OK);
    CHECK(channel.id == 99 && !channel.has_def && str_is(channel.name, ""));
    CHECK(channel.len == 1 && channel.value[0] == 1.5);
    CHECK(brc_channel_at(rec, 2, &channel) == BRC_E_OUT_OF_RANGE);
    CHECK(brc_channel_by_id(rec, 13, &channel) == BRC_E_NOT_FOUND);

    brc_gps_track gps;
    CHECK(brc_recording_gps(rec, &gps) == BRC_OK);
    CHECK(gps.len == 1 && gps.t[0] == 1.0 && gps.lat[0] == 35.0 && gps.lon[0] == 139.0);

    brc_dtc dtc;
    CHECK(brc_dtc_count(rec) == 1);
    CHECK(brc_dtc_at(rec, 0, &dtc) == BRC_OK);
    CHECK(dtc.time_ns == START_NS && str_is(dtc.json, "{\"code\":\"P0100\"}"));

    brc_diagnostic diagnostic;
    CHECK(brc_diagnostic_count(rec) == 2);
    CHECK(brc_diagnostic_at(rec, 0, &diagnostic) == BRC_OK);
    CHECK(diagnostic.kind == BRC_DIAG_NON_MONOTONIC_TIME && diagnostic.offset == backwards);
    CHECK(diagnostic.has_channel && diagnostic.channel == 12 && diagnostic.count == 1);
    CHECK(brc_diagnostic_at(rec, 1, &diagnostic) == BRC_OK);
    CHECK(diagnostic.kind == BRC_DIAG_VALUE_BEFORE_DEFINITION && diagnostic.offset == undefined);
    CHECK(brc_diagnostic_at(rec, 2, &diagnostic) == BRC_E_OUT_OF_RANGE);

    brc_end end;
    brc_recording_end(rec, &end);
    CHECK(end.kind == BRC_END_UNKNOWN_TAG && end.offset == unknown && end.tag == 0xDEADBEEF);

    brc_recording_free(rec);
}

static void test_errors(void) {
    brc_recording *rec = (brc_recording *)&rec;
    brc_error err;
    CHECK(brc_parse((const uint8_t *)"PK", 2, &rec, &err) == BRC_E_NOT_BRC);
    CHECK(rec == NULL);
    CHECK(err.code == BRC_E_NOT_BRC && strcmp(err.message, "the input is not a .brc file") == 0);

    buffer b = {0};
    put_header(&b);
    CHECK(brc_parse(b.bytes, 40, &rec, &err) == BRC_E_TRUNCATED_HEADER);
    CHECK(brc_parse(NULL, 0, &rec, &err) == BRC_E_EMPTY);
    CHECK(brc_parse(NULL, 1, &rec, &err) == BRC_E_INVALID_ARGUMENT);
    CHECK(brc_parse(b.bytes, b.len, NULL, NULL) == BRC_E_INVALID_ARGUMENT);

    brc_channel channel;
    CHECK(brc_channel_at(NULL, 0, &channel) == BRC_E_INVALID_ARGUMENT);
    CHECK(brc_channel_count(NULL) == 0);
    brc_recording_free(NULL);
}

/* ---- Summary of a file -------------------------------------------------- */

static int summarize(const char *path) {
    FILE *f = fopen(path, "rb");
    if (f == NULL) {
        fprintf(stderr, "cannot open %s\n", path);
        return 1;
    }
    /* ftell returns -1 on failure, e.g. for files over 2 GiB on Windows. */
    long size = fseek(f, 0, SEEK_END) == 0 ? ftell(f) : -1L;
    if (size < 0 || fseek(f, 0, SEEK_SET) != 0) {
        fprintf(stderr, "cannot get the size of %s\n", path);
        fclose(f);
        return 1;
    }
    uint8_t *data = malloc(size > 0 ? (size_t)size : 1);
    if (data == NULL) {
        fprintf(stderr, "cannot allocate %ld bytes\n", size);
        fclose(f);
        return 1;
    }
    size_t len = fread(data, 1, (size_t)size, f);
    fclose(f);

    brc_recording *rec = NULL;
    brc_error err;
    brc_status status = brc_parse(data, len, &rec, &err);
    free(data);
    if (status != BRC_OK) {
        fprintf(stderr, "error %d at offset %llu: %s\n", (int)err.code,
                (unsigned long long)err.offset, err.message);
        return 1;
    }

    size_t channels = brc_channel_count(rec), defined = 0, values = 0;
    for (size_t i = 0; i < channels; i++) {
        brc_channel channel;
        brc_channel_at(rec, i, &channel);
        defined += channel.has_def != 0;
        values += channel.len;
    }
    brc_gps_track gps = {0};
    brc_recording_gps(rec, &gps);
    brc_end end;
    brc_recording_end(rec, &end);
    printf("channels %zu (defined %zu), values %zu, gps %zu, dtcs %zu, diagnostics %zu, end %d\n",
           channels, defined, values, gps.len, brc_dtc_count(rec), brc_diagnostic_count(rec),
           end.kind);
    brc_recording_free(rec);
    return 0;
}

int main(int argc, char **argv) {
    test_layout();
    test_recording();
    test_errors();
    if (failures != 0) {
        fprintf(stderr, "%d check(s) failed\n", failures);
        return 1;
    }
    printf("all checks passed\n");
    return argc > 1 ? summarize(argv[1]) : 0;
}
