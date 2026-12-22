/* Calls each C export with a small exact value. */
#include "ricemath_rounding.h"
#include <assert.h>
#include <string.h>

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

int main(void) {
    scalar_exports();
    text_exports();
    return 0;
}
