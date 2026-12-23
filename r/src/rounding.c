/* R scalar entry point. All arithmetic is in the C library. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <errno.h>
#include <inttypes.h>
#include <math.h>
#include <stdio.h>
#include "ricemath_rounding.h"

static double number(SEXP value, const char *name)
{
    if (XLENGTH(value) != 1 || (TYPEOF(value) != REALSXP && TYPEOF(value) != INTSXP))
        Rf_error("%s: must be one number", name);
    if (TYPEOF(value) == INTSXP && INTEGER(value)[0] == NA_INTEGER)
        return NA_REAL;
    return Rf_asReal(value);
}

static double count(SEXP value, const char *name, double low, double high)
{
    double v = number(value, name);
    if (!R_FINITE(v) || v < low || v > high || trunc(v) != v)
        Rf_error("%s: must be a whole number in [%.0f, %.0f]", name, low, high);
    return v;
}

static int64_t integer64(SEXP value, const char *name)
{
    if (TYPEOF(value) != STRSXP)
        return (int64_t) count(value, name, -9007199254740991.0, 9007199254740991.0);
    if (XLENGTH(value) != 1 || STRING_ELT(value, 0) == NA_STRING)
        Rf_error("%s: must be one signed 64-bit decimal string", name);
    const char *text = CHAR(STRING_ELT(value, 0));
    const char *digit = text;
    if (*digit == '-' || *digit == '+') ++digit;
    if (*digit == '\0') Rf_error("%s: must contain decimal digits", name);
    for (; *digit != '\0'; ++digit)
        if (*digit < '0' || *digit > '9') Rf_error("%s: must contain decimal digits", name);
    errno = 0;
    char *end = NULL;
    intmax_t result = strtoimax(text, &end, 10);
    if (errno == ERANGE || *end != '\0' || result < INT64_MIN || result > INT64_MAX)
        Rf_error("%s: must fit a signed 64-bit integer", name);
    return (int64_t) result;
}

static void check(int32_t status, const rm_rounding_detail *info)
{
    if (status != 0)
        Rf_error("%s: %s (status %d)", (const char *) info->argument,
                 (const char *) info->reason, (int) status);
}

static SEXP rounding_call(SEXP operation, SEXP x, SEXP arg, SEXP mode, SEXP reading)
{
    int op = (int) count(operation, "operation", 0, 10);
    int32_t m = (int32_t) count(mode, "mode", 0, 6);
    int32_t r = (int32_t) count(reading, "reading", 0, 1);
    rm_rounding_detail info = {0};
    int32_t status = 0;
    if (op == 10) {
        int64_t a = integer64(x, "a"), b = integer64(arg, "b"), out = 0;
        status = rm_rounding_divide_rounded(a, b, m, &out, &info);
        check(status, &info);
        char text[32];
        (void) snprintf(text, sizeof text, "%" PRId64, out);
        return Rf_mkString(text);
    }
    double value = number(x, "x"), out = 0;
    float out32 = 0;
    if (op < 2) {
        int32_t d = (int32_t) count(arg, "decimals", INT32_MIN, INT32_MAX);
        status = op == 0 ? rm_rounding_round_decimals(value, d, m, r, &out, &info)
                         : rm_rounding_round_decimals_f32((float) value, d, m, r, &out32, &info);
    } else if (op < 4) {
        uint32_t d = (uint32_t) count(arg, "figures", 0, UINT32_MAX);
        status = op == 2 ? rm_rounding_round_significant(value, d, m, r, &out, &info)
                         : rm_rounding_round_significant_f32((float) value, d, m, r, &out32, &info);
    } else if (op < 6) {
        double step = number(arg, "step");
        status = op == 4 ? rm_rounding_round_to_multiple(value, step, m, r, &out, &info)
                         : rm_rounding_round_to_multiple_f32((float) value, (float) step, m, r, &out32, &info);
    } else {
        uint32_t d = (uint32_t) count(arg, "decimals", 0, UINT32_MAX);
        uint8_t text[1420];
        size_t needed = 0;
        switch (op) {
        case 6: status = rm_rounding_write_fixed(value, d, m, r, text, sizeof text, &needed, &info); break;
        case 7: status = rm_rounding_write_fixed_f32((float) value, d, m, r, text, sizeof text, &needed, &info); break;
        case 8: status = rm_rounding_write_scientific(value, d, m, r, text, sizeof text, &needed, &info); break;
        default: status = rm_rounding_write_scientific_f32((float) value, d, m, r, text, sizeof text, &needed, &info); break;
        }
        check(status, &info);
        SEXP result = PROTECT(Rf_mkCharLen((const char *) text, (int) needed));
        SEXP answer = Rf_ScalarString(result);
        UNPROTECT(1);
        return answer;
    }
    check(status, &info);
    return Rf_ScalarReal(op % 2 == 0 ? out : (double) out32);
}

static const R_CallMethodDef calls[] = {
    {"C_rounding_call", (DL_FUNC) &rounding_call, 5},
    {NULL, NULL, 0}
};

void R_init_ricemathrounding(DllInfo *dll);
void R_init_ricemathrounding(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
    R_forceSymbols(dll, TRUE);
}
