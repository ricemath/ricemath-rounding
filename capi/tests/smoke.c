/* Calls each C export with a small exact value. */
#include "ricemath_rounding.h"
#include <assert.h>
#include <string.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>

static void scalar_exports(void) {
    double out = 0.0;
    float small = 0.0F;
    int64_t integer = 0;
    rm_rounding_detail detail = {0};
    assert(rm_rounding_round_decimals(1.25, 1, 0, 0, &out, &detail) == 0);
    assert(out == 1.2);
    assert(detail.kind == 0);
    assert(rm_rounding_round_decimals_f32(1.25F, 1, 0, 0, &small, NULL) == 0);
    assert(small == 1.2F);
    assert(rm_rounding_round_significant(1.25, 2U, 0, 0, &out, NULL) == 0);
    assert(out == 1.2);
    assert(rm_rounding_round_significant_f32(1.25F, 2U, 0, 0, &small, NULL) == 0);
    assert(small == 1.2F);
    assert(rm_rounding_round_to_multiple(1.25, 0.5, 0, 0, &out, NULL) == 0);
    assert(out == 1.0);
    assert(rm_rounding_round_to_multiple_f32(1.25F, 0.5F, 0, 0, &small, NULL) == 0);
    assert(small == 1.0F);
    assert(rm_rounding_divide_rounded(7, 2, 0, &integer, NULL) == 0);
    assert(integer == 4);
    assert(rm_rounding_divide_rounded(7, 0, 0, &integer, &detail) == 1);
    assert(integer == 4);
    assert(detail.kind == 1);
    assert(strcmp((const char *)detail.argument, "b") == 0);
}

static void text_exports(void) {
    uint8_t out[32] = {0};
    size_t needed = 0;
    assert(rm_rounding_write_fixed(1.25, 2U, 0, 0, out, sizeof out, &needed, NULL) == 0);
    assert(needed == 4U && memcmp(out, "1.25", needed) == 0);
    assert(rm_rounding_write_fixed_f32(1.25F, 2U, 0, 0, out, sizeof out, &needed, NULL) == 0);
    assert(needed == 4U && memcmp(out, "1.25", needed) == 0);
    assert(rm_rounding_write_scientific(1.25, 2U, 0, 0, out, sizeof out, &needed, NULL) == 0);
    assert(needed == 6U && memcmp(out, "1.25e0", needed) == 0);
    assert(rm_rounding_write_scientific_f32(1.25F, 2U, 0, 0, out, sizeof out, &needed, NULL) == 0);
    assert(needed == 6U && memcmp(out, "1.25e0", needed) == 0);
    assert(rm_rounding_write_fixed(1.25, 2U, 0, 0, NULL, 0U, &needed, NULL) == 0);
    assert(needed == 4U);
}


/* Replay fresh oracle values through the C ABI, including each writer capacity. */
static int32_t fresh_mode(const char *name) {
    const char *const names[] = {"half_even", "half_up", "half_down", "up", "down", "ceiling", "floor"};
    for (int32_t i = 0; i < 7; ++i) {
        if (strcmp(name, names[i]) == 0) { return i; }
    }
    assert(0);
    return -1;
}

static void input_detail(int32_t status, const rm_rounding_detail *detail, const char *name) {
    assert(status == 1 && detail->kind == 1);
    assert(strcmp((const char *)detail->argument, name) == 0);
}

static void check_buffer(const uint8_t *buffer, size_t length, size_t capacity,
                         size_t needed, size_t reported, int32_t status, const char *want) {
    assert(reported == (capacity < needed ? SIZE_MAX : needed));
    assert(status == (capacity < needed ? 2 : 0));
    assert(buffer[0] == '!');
    for (size_t j = capacity + 1U; j < length; ++j) { assert(buffer[j] == '!'); }
    if (status == 0) { assert(memcmp(buffer + 1, want, needed) == 0); return; }
    for (size_t j = 1U; j <= capacity; ++j) { assert(buffer[j] == '!'); }
}

static void fresh_text_64(char *const c[8], double x, int32_t m, int32_t r) {
    rm_rounding_detail detail = {0};
    int32_t (*call)(double, uint32_t, int32_t, int32_t, uint8_t *, size_t, size_t *, rm_rounding_detail *) =
        strcmp(c[0], "write_fixed") == 0 ? rm_rounding_write_fixed : rm_rounding_write_scientific;
    uint32_t d = (uint32_t)strtoul(c[3], NULL, 10);
    size_t needed = 0;
    assert(call(x, d, m, r, NULL, 0U, &needed, &detail) == 0);
    assert(needed == strlen(c[6]));
    const size_t sizes[] = {0U, 1U, needed - 1U, needed};
    for (size_t i = 0; i < 4U; ++i) {
        uint8_t buffer[4096];
        size_t capacity = sizes[i];
        assert(needed + 2U < sizeof buffer);
        memset(buffer, '!', sizeof buffer);
        /* On a short buffer the ABI preserves needed; query it first. */
        size_t reported = SIZE_MAX;
        int32_t status = call(x, d, m, r, buffer + 1, capacity, &reported, &detail);
        check_buffer(buffer, sizeof buffer, capacity, needed, reported, status, c[6]);
    }
}


static void fresh_64(char *const c[8]) {
    double x = strtod(c[2], NULL);
    int32_t m = fresh_mode(c[4]);
    int32_t r = strcmp(c[5], "shortest") == 0 ? 1 : 0;
    double out = 19;
    rm_rounding_detail detail = {0};
    int32_t status;
    if (strncmp(c[0], "write_", 6U) == 0) {
        fresh_text_64(c, x, m, r);
        return;
    }
    if (strcmp(c[0], "round_decimals") == 0) {
        status = rm_rounding_round_decimals(x, (int32_t)strtol(c[3], NULL, 10), m, r, &out, &detail);
    } else if (strcmp(c[0], "round_significant") == 0) {
        status = rm_rounding_round_significant(x, (uint32_t)strtoul(c[3], NULL, 10), m, r, &out, &detail);
    } else {
        assert(strcmp(c[0], "round_to_multiple") == 0);
        status = rm_rounding_round_to_multiple(x, strtod(c[3], NULL), m, r, &out, &detail);
    }
    if (strcmp(c[6], "overflow") == 0) {
        assert(status == 3 && detail.kind == 3);
        assert(strcmp((const char *)detail.argument, c[0]) == 0);
    } else {
        double want = strtod(c[6], NULL);
        assert(status == 0);
        uint64_t got_bits = 0;
        uint64_t want_bits = 0;
        memcpy(&got_bits, &out, sizeof out);
        memcpy(&want_bits, &want, sizeof want);
        assert(got_bits == want_bits);
    }
}

static void input_64(void) {
    double out = 19;
    const double bad[] = {NAN, INFINITY, -INFINITY};
    rm_rounding_detail detail = {0};
    uint8_t buffer[32];
    size_t needed = 0;
    for (size_t i = 0; i < 3U; ++i) {
        input_detail(rm_rounding_round_decimals(bad[i], 1, 0, 0, &out, &detail), &detail, "x");
        input_detail(rm_rounding_round_significant(bad[i], 1U, 0, 0, &out, &detail), &detail, "x");
        input_detail(rm_rounding_round_to_multiple(bad[i], 1, 0, 0, &out, &detail), &detail, "x");
        input_detail(rm_rounding_write_fixed(bad[i], 1U, 0, 0, buffer, sizeof buffer, &needed, &detail), &detail, "x");
        input_detail(rm_rounding_write_scientific(bad[i], 1U, 0, 0, buffer, sizeof buffer, &needed, &detail), &detail, "x");
    }
    const int32_t decimals[] = {1101, -1101, INT32_MIN, INT32_MAX};
    for (size_t i = 0; i < 4U; ++i) {
        input_detail(rm_rounding_round_decimals(1, decimals[i], 0, 0, &out, &detail), &detail, "decimals");
    }
    input_detail(rm_rounding_round_significant(1, 0U, 0, 0, &out, &detail), &detail, "figures");
    const double steps[] = {0, -1, NAN, INFINITY, -INFINITY};
    for (size_t i = 0; i < 5U; ++i) {
        input_detail(rm_rounding_round_to_multiple(1, steps[i], 0, 0, &out, &detail), &detail, "step");
    }
    input_detail(rm_rounding_write_fixed(1, 1101U, 0, 0, buffer, sizeof buffer, &needed, &detail), &detail, "decimals");
    input_detail(rm_rounding_write_scientific(1, 1101U, 0, 0, buffer, sizeof buffer, &needed, &detail), &detail, "decimals");
}

static void fresh_text_32(char *const c[8], float x, int32_t m, int32_t r) {
    rm_rounding_detail detail = {0};
    int32_t (*call)(float, uint32_t, int32_t, int32_t, uint8_t *, size_t, size_t *, rm_rounding_detail *) =
        strcmp(c[0], "write_fixed") == 0 ? rm_rounding_write_fixed_f32 : rm_rounding_write_scientific_f32;
    uint32_t d = (uint32_t)strtoul(c[3], NULL, 10);
    size_t needed = 0;
    assert(call(x, d, m, r, NULL, 0U, &needed, &detail) == 0);
    assert(needed == strlen(c[6]));
    const size_t sizes[] = {0U, 1U, needed - 1U, needed};
    for (size_t i = 0; i < 4U; ++i) {
        uint8_t buffer[4096];
        size_t capacity = sizes[i];
        assert(needed + 2U < sizeof buffer);
        memset(buffer, '!', sizeof buffer);
        /* On a short buffer the ABI preserves needed; query it first. */
        size_t reported = SIZE_MAX;
        int32_t status = call(x, d, m, r, buffer + 1, capacity, &reported, &detail);
        check_buffer(buffer, sizeof buffer, capacity, needed, reported, status, c[6]);
    }
}


static void fresh_32(char *const c[8]) {
    float x = strtof(c[2], NULL);
    int32_t m = fresh_mode(c[4]);
    int32_t r = strcmp(c[5], "shortest") == 0 ? 1 : 0;
    float out = 19;
    rm_rounding_detail detail = {0};
    int32_t status;
    if (strncmp(c[0], "write_", 6U) == 0) {
        fresh_text_32(c, x, m, r);
        return;
    }
    if (strcmp(c[0], "round_decimals") == 0) {
        status = rm_rounding_round_decimals_f32(x, (int32_t)strtol(c[3], NULL, 10), m, r, &out, &detail);
    } else if (strcmp(c[0], "round_significant") == 0) {
        status = rm_rounding_round_significant_f32(x, (uint32_t)strtoul(c[3], NULL, 10), m, r, &out, &detail);
    } else {
        assert(strcmp(c[0], "round_to_multiple") == 0);
        status = rm_rounding_round_to_multiple_f32(x, strtof(c[3], NULL), m, r, &out, &detail);
    }
    if (strcmp(c[6], "overflow") == 0) {
        assert(status == 3 && detail.kind == 3);
        assert(strcmp((const char *)detail.argument, c[0]) == 0);
    } else {
        float want = strtof(c[6], NULL);
        assert(status == 0);
        uint32_t got_bits = 0;
        uint32_t want_bits = 0;
        memcpy(&got_bits, &out, sizeof out);
        memcpy(&want_bits, &want, sizeof want);
        assert(got_bits == want_bits);
    }
}

static void input_32(void) {
    float out = 19;
    const float bad[] = {NAN, INFINITY, -INFINITY};
    rm_rounding_detail detail = {0};
    uint8_t buffer[32];
    size_t needed = 0;
    for (size_t i = 0; i < 3U; ++i) {
        input_detail(rm_rounding_round_decimals_f32(bad[i], 1, 0, 0, &out, &detail), &detail, "x");
        input_detail(rm_rounding_round_significant_f32(bad[i], 1U, 0, 0, &out, &detail), &detail, "x");
        input_detail(rm_rounding_round_to_multiple_f32(bad[i], 1, 0, 0, &out, &detail), &detail, "x");
        input_detail(rm_rounding_write_fixed_f32(bad[i], 1U, 0, 0, buffer, sizeof buffer, &needed, &detail), &detail, "x");
        input_detail(rm_rounding_write_scientific_f32(bad[i], 1U, 0, 0, buffer, sizeof buffer, &needed, &detail), &detail, "x");
    }
    const int32_t decimals[] = {1101, -1101, INT32_MIN, INT32_MAX};
    for (size_t i = 0; i < 4U; ++i) {
        input_detail(rm_rounding_round_decimals_f32(1, decimals[i], 0, 0, &out, &detail), &detail, "decimals");
    }
    input_detail(rm_rounding_round_significant_f32(1, 0U, 0, 0, &out, &detail), &detail, "figures");
    const float steps[] = {0, -1, NAN, INFINITY, -INFINITY};
    for (size_t i = 0; i < 5U; ++i) {
        input_detail(rm_rounding_round_to_multiple_f32(1, steps[i], 0, 0, &out, &detail), &detail, "step");
    }
    input_detail(rm_rounding_write_fixed_f32(1, 1101U, 0, 0, buffer, sizeof buffer, &needed, &detail), &detail, "decimals");
    input_detail(rm_rounding_write_scientific_f32(1, 1101U, 0, 0, buffer, sizeof buffer, &needed, &detail), &detail, "decimals");
}

static void fresh_integer(char *const c[8]) {
    int64_t out = 0;
    rm_rounding_detail detail = {0};
    int32_t status = rm_rounding_divide_rounded((int64_t)strtoll(c[2], NULL, 10),
        (int64_t)strtoll(c[3], NULL, 10), fresh_mode(c[4]), &out, &detail);
    if (strcmp(c[6], "overflow") == 0) {
        assert(status == 3);
        assert(detail.kind == 3);
        assert(strcmp((const char *)detail.argument, "divide_rounded") == 0);
        return;
    }
    assert(status == 0);
    int64_t want = (int64_t)strtoll(c[6], NULL, 10);
    assert(out == want);
}

static unsigned int fresh_row(char *line) {
    char *c[8];
    c[0] = strtok(line, "\t");
    assert(c[0] != NULL);
    for (size_t i = 1; i < 8U; ++i) { c[i] = strtok(NULL, "\t"); assert(c[i] != NULL); }
    if (strcmp(c[1], "i64") == 0) { fresh_integer(c); return 1U << 10; }
    const char *const names[] = {"round_decimals", "round_significant", "round_to_multiple", "write_fixed", "write_scientific"};
    int small = strcmp(c[1], "f32") == 0;
    assert(small || strcmp(c[1], "f64") == 0);
    if (small) { fresh_32(c); } else { fresh_64(c); }
    for (unsigned int i = 0; i < 5U; ++i) {
        if (strcmp(c[0], names[i]) == 0) { return 1U << (i + (small ? 5U : 0U)); }
    }
    assert(0);
    return 0;
}

static void strip_newline(char *line, size_t length) {
    for (size_t i = 0; i < length; ++i) {
        if (line[i] == '\0') { return; }
        if (line[i] == '\r' || line[i] == '\n') { line[i] = '\0'; return; }
    }
    assert(0);
}

static void fresh_points(void) {
    FILE *points = fopen("tests/sverif/generated/fresh_points.tsv", "r");
    char line[8192];
    size_t count = 0;
    unsigned int surfaces = 0;
    assert(points != NULL);
    const char *header = fgets(line, (int)sizeof line, points);
    assert(header != NULL);
    header = fgets(line, (int)sizeof line, points);
    assert(header != NULL);
    while (fgets(line, (int)sizeof line, points) != NULL) {
        strip_newline(line, sizeof line);
        surfaces |= fresh_row(line);
        ++count;
    }
    int read_error = ferror(points);
    int close_error = fclose(points);
    assert(read_error == 0);
    assert(close_error == 0);
    assert(count > 0);
    assert(surfaces == 2047U);
    input_64();
    input_32();
    printf("C: replayed %zu fresh points; all 11 surfaces, writer capacities and input errors passed\n", count);
}

static void number_forms(void) {
    rm_ratio r = {-1, -1};
    rm_ratio x = {15, 2};
    rm_ratio step = {1, 2};
    rm_rounding_detail detail;
    assert(rm_rounding_round_to_multiple_ratio(x, step, 6, 0, &r, NULL) == 0);
    assert(r.num == 15 && r.den == 2);
    assert(rm_rounding_round_to_multiple_i64(7, 2, 6, 0, &r, NULL) == 0);
    assert(r.num == 6 && r.den == 1);
    /* 2^53 + 1 does not go through double: an error, and the output stays. */
    r.num = -1;
    assert(rm_rounding_round_to_multiple_i64(INT64_C(9007199254740993), 2, 6, 0, &r, &detail) == 1);
    assert(r.num == -1 && strcmp((const char *)detail.argument, "x") == 0);
    x.den = 0;
    assert(rm_rounding_round_to_multiple_ratio(x, step, 6, 0, &r, NULL) == 1);
}

int main(void) {
    number_forms();
    fresh_points();
    scalar_exports();
    text_exports();
    return 0;
}
