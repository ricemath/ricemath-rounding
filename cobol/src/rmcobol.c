/* Shim for COBOL. GnuCOBOL passes a COMP-1 item BY VALUE as a C double, so the
   five float32 entries of capi/include/ricemath_rounding.h cannot be called
   with CALL directly. Each function here takes the float BY REFERENCE and calls
   the C function of the same name with the prefix rm_cobol_ in place of rm_rounding_. */
#include <stddef.h>
#include <stdint.h>

#include "../../capi/include/ricemath_rounding.h"

int32_t rm_cobol_round_decimals_f32(const float *x, int32_t decimals, int32_t mode,
    int32_t reading, float *out, rm_rounding_detail *info);
int32_t rm_cobol_round_significant_f32(const float *x, uint32_t figures, int32_t mode,
    int32_t reading, float *out, rm_rounding_detail *info);
int32_t rm_cobol_round_to_multiple_f32(const float *x, const float *step, int32_t mode,
    int32_t reading, float *out, rm_rounding_detail *info);
int32_t rm_cobol_write_fixed_f32(const float *x, uint32_t decimals, int32_t mode,
    int32_t reading, uint8_t *out, size_t capacity, size_t *needed,
    rm_rounding_detail *info);
int32_t rm_cobol_write_scientific_f32(const float *x, uint32_t decimals, int32_t mode,
    int32_t reading, uint8_t *out, size_t capacity, size_t *needed,
    rm_rounding_detail *info);

int32_t rm_cobol_round_decimals_f32(const float *x, int32_t decimals, int32_t mode,
    int32_t reading, float *out, rm_rounding_detail *info) {
    return rm_rounding_round_decimals_f32(*x, decimals, mode, reading, out, info);
}

int32_t rm_cobol_round_significant_f32(const float *x, uint32_t figures, int32_t mode,
    int32_t reading, float *out, rm_rounding_detail *info) {
    return rm_rounding_round_significant_f32(*x, figures, mode, reading, out, info);
}

int32_t rm_cobol_round_to_multiple_f32(const float *x, const float *step, int32_t mode,
    int32_t reading, float *out, rm_rounding_detail *info) {
    return rm_rounding_round_to_multiple_f32(*x, *step, mode, reading, out, info);
}

int32_t rm_cobol_write_fixed_f32(const float *x, uint32_t decimals, int32_t mode,
    int32_t reading, uint8_t *out, size_t capacity, size_t *needed,
    rm_rounding_detail *info) {
    return rm_rounding_write_fixed_f32(*x, decimals, mode, reading, out, capacity,
        needed, info);
}

int32_t rm_cobol_write_scientific_f32(const float *x, uint32_t decimals, int32_t mode,
    int32_t reading, uint8_t *out, size_t capacity, size_t *needed,
    rm_rounding_detail *info) {
    return rm_rounding_write_scientific_f32(*x, decimals, mode, reading, out, capacity,
        needed, info);
}
