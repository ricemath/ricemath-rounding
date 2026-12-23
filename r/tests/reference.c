/* Independent C calls for binary32 forms that have no fixture results. */
#include <R.h>
#include <Rinternals.h>
#include "ricemath_rounding.h"

SEXP rounding_reference(SEXP x, SEXP decimals, SEXP mode, SEXP reading, SEXP operation);
SEXP rounding_reference(SEXP x, SEXP decimals, SEXP mode, SEXP reading, SEXP operation)
{
    uint8_t out[1420];
    size_t needed = 0;
    rm_rounding_detail info = {0};
    float value = (float) Rf_asReal(x);
    int op = Rf_asInteger(operation);
    double arg = Rf_asReal(decimals);
    uint32_t d = op == 1 ? 0 : (uint32_t) arg;
    int32_t m = (int32_t) Rf_asInteger(mode), r = (int32_t) Rf_asInteger(reading);
    if (op < 2) {
        float result = 0;
        int32_t status = op == 0
            ? rm_rounding_round_significant_f32(value, d, m, r, &result, &info)
            : rm_rounding_round_to_multiple_f32(value, (float) arg, m, r, &result, &info);
        if (status != 0) Rf_error("C status %d", (int) status);
        return Rf_ScalarReal((double) result);
    }
    int32_t status = op == 3
        ? rm_rounding_write_scientific_f32(value, d, m, r, out, sizeof out, &needed, &info)
        : rm_rounding_write_fixed_f32(value, d, m, r, out, sizeof out, &needed, &info);
    if (status != 0) Rf_error("C status %d", (int) status);
    SEXP text = PROTECT(Rf_mkCharLen((const char *) out, (int) needed));
    SEXP result = Rf_ScalarString(text);
    UNPROTECT(1);
    return result;
}
