/* Independent C calls for binary32 writers, which have no fixture results. */
#include <R.h>
#include <Rinternals.h>
#include "ricemath_rounding.h"

SEXP rounding_reference(SEXP x, SEXP decimals, SEXP mode, SEXP reading, SEXP scientific);
SEXP rounding_reference(SEXP x, SEXP decimals, SEXP mode, SEXP reading, SEXP scientific)
{
    uint8_t out[1420];
    size_t needed = 0;
    rm_rounding_detail info = {0};
    float value = (float) Rf_asReal(x);
    uint32_t d = (uint32_t) Rf_asReal(decimals);
    int32_t m = (int32_t) Rf_asInteger(mode), r = (int32_t) Rf_asInteger(reading);
    int32_t status = Rf_asLogical(scientific)
        ? rm_rounding_write_scientific_f32(value, d, m, r, out, sizeof out, &needed, &info)
        : rm_rounding_write_fixed_f32(value, d, m, r, out, sizeof out, &needed, &info);
    if (status != 0) Rf_error("C status %d", (int) status);
    SEXP text = PROTECT(Rf_mkCharLen((const char *) out, (int) needed));
    SEXP result = Rf_ScalarString(text);
    UNPROTECT(1);
    return result;
}
