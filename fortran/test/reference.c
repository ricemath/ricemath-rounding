/* Direct header calls supply results for the f32 writers without fixture rows. */
#include "../../capi/include/ricemath_rounding.h"

int32_t fortran_writer_reference(float x, uint32_t decimals, int32_t mode,
    int32_t reading, int32_t scientific, uint8_t *out, size_t capacity,
    size_t *needed, rm_rounding_detail *info);

int32_t fortran_writer_reference(float x, uint32_t decimals, int32_t mode,
    int32_t reading, int32_t scientific, uint8_t *out, size_t capacity,
    size_t *needed, rm_rounding_detail *info) {
    if (scientific != 0) {
        return rm_rounding_write_scientific_f32(x, decimals, mode, reading,
            out, capacity, needed, info);
    }
    return rm_rounding_write_fixed_f32(x, decimals, mode, reading,
        out, capacity, needed, info);
}
