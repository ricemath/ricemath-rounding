/* Test helper for the COBOL tests. It parses text and compares bit patterns,
   which COBOL cannot do exactly. It also calls the f32 writers of the header
   to give reference text. */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "../../capi/include/ricemath_rounding.h"

int32_t rm_cob_parse_f64(const char *text, double *out);
int32_t rm_cob_parse_f32(const char *text, float *out);
int32_t rm_cob_parse_i64(const char *text, int64_t *out);
int32_t rm_cob_same_f64(const double *a, const double *b);
int32_t rm_cob_same_f32(const float *a, const float *b);
int32_t rm_cob_ref_write_f32(const float *x, uint32_t decimals, int32_t mode,
    int32_t reading, int32_t scientific, uint8_t *out, size_t capacity,
    size_t *needed, rm_rounding_detail *info);

/* The text ends at a space or a zero byte. */
int32_t rm_cob_parse_f64(const char *text, double *out) {
    *out = strtod(text, NULL);
    return 0;
}

int32_t rm_cob_parse_f32(const char *text, float *out) {
    *out = (float)strtod(text, NULL);
    return 0;
}

int32_t rm_cob_parse_i64(const char *text, int64_t *out) {
    *out = (int64_t)strtoll(text, NULL, 10);
    return 0;
}

int32_t rm_cob_same_f64(const double *a, const double *b) {
    return memcmp(a, b, sizeof *a) == 0 ? 1 : 0;
}

int32_t rm_cob_same_f32(const float *a, const float *b) {
    return memcmp(a, b, sizeof *a) == 0 ? 1 : 0;
}

int32_t rm_cob_ref_write_f32(const float *x, uint32_t decimals, int32_t mode,
    int32_t reading, int32_t scientific, uint8_t *out, size_t capacity,
    size_t *needed, rm_rounding_detail *info) {
    if (scientific != 0) {
        return rm_rounding_write_scientific_f32(*x, decimals, mode, reading,
            out, capacity, needed, info);
    }
    return rm_rounding_write_fixed_f32(*x, decimals, mode, reading,
        out, capacity, needed, info);
}
