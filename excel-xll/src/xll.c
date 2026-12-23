/* The Excel add-in (XLL, 64-bit Windows DLL) over the static library of capi/. */
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <windows.h>

#include "ricemath_rounding.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
#define XLL_STR_MAX 255U
#define XLL_REG_ARGS 14

typedef int32_t (*xll_fn_i32)(double, int32_t, int32_t, int32_t, double *, rm_rounding_detail *);
typedef int32_t (*xll_fn_u32)(double, uint32_t, int32_t, int32_t, double *, rm_rounding_detail *);

typedef int32_t (*xll_fn_str)(double, uint32_t, int32_t, int32_t, uint8_t *, size_t, size_t *, rm_rounding_detail *);
typedef int32_t (*xll_fn_mul)(double, double, int32_t, int32_t, double *, rm_rounding_detail *);
typedef int32_t (*xll_fn_div)(int64_t, int64_t, int32_t, int64_t *, rm_rounding_detail *);

/* One result per thread: every UDF is registered thread safe. */
static _Thread_local XLOPER12 g_result;
static _Thread_local XCHAR g_info_text[XLL_STR_MAX + 1U];
static _Thread_local XCHAR g_text_result[XLL_STR_MAX + 1U];

/* Calls the Excel call-back. Returns xlretFailed when the host has none. */
static int excel12v(int xlfn, XLOPER12 *result, int count, XLOPER12 **opers)
{
    static xll_callback12 cached = NULL;
    if (cached == NULL) {
        HMODULE host = GetModuleHandleW(NULL);
        FARPROC found = (host == NULL) ? NULL : GetProcAddress(host, "MdCallBack12");
        cached = (xll_callback12)(void (*)(void))found;
    }
    if (cached == NULL) {
        return xlretFailed;
    }
    return cached(xlfn, count, opers, result);
}

/* Writes a counted wide string from narrow text. The buffer holds XLL_STR_MAX + 1 characters. */
static void set_str_prefixed(XLOPER12 *op, XCHAR *buf, const char *prefix, const char *text)
{
    size_t n = 0;
    for (size_t i = 0; n < XLL_STR_MAX && prefix[i] != '\0'; i++) {
        buf[n + 1U] = (XCHAR)(unsigned char)prefix[i];
        n++;
    }
    for (size_t i = 0; n < XLL_STR_MAX && text[i] != '\0'; i++) {
        buf[n + 1U] = (XCHAR)(unsigned char)text[i];
        n++;
    }
    buf[0] = (XCHAR)n;
    op->xltype = xltypeStr;
    op->val.str = buf;
}

static void set_str(XLOPER12 *op, XCHAR *buf, const char *text)
{
    set_str_prefixed(op, buf, "", text);
}

static void set_num(XLOPER12 *op, double value)
{
    op->xltype = xltypeNum;
    op->val.num = value;
}

static void set_missing(XLOPER12 *op)
{
    op->xltype = xltypeMissing;
    op->val.num = 0.0;
}

static XLOPER12 *error_result(int32_t code)
{
    g_result.xltype = xltypeErr;
    g_result.val.err = code;
    return &g_result;
}

static XLOPER12 *number_result(double value)
{
    set_num(&g_result, value);
    return &g_result;
}

/* A checked integer: the double holds a whole number inside the range. */
static bool to_i32(double v, int32_t *out)
{
    if (!(v >= -2147483648.0 && v <= 2147483647.0)) {
        return false;
    }
    const int32_t i = (int32_t)v;
    *out = i;
    return (double)i == v;
}

static bool to_u32(double v, uint32_t *out)
{
    if (!(v >= 0.0 && v <= 4294967295.0)) {
        return false;
    }
    const uint32_t i = (uint32_t)v;
    *out = i;
    return (double)i == v;
}

static XLOPER12 *finish(int32_t status, double value)
{
    if (status == 0) {
        return number_result(value);
    }
    return error_result(status == 1 ? xlerrNum : xlerrValue);
}

static XLOPER12 *call_I32(xll_fn_i32 fn, double x, double a, double m, double r)
{
    int32_t ai = 0;
    int32_t mi = 0;
    int32_t ri = 0;
    double out = 0.0;
    if (!to_i32(a, &ai) || !to_i32(m, &mi) || !to_i32(r, &ri)) {
        return error_result(xlerrNum);
    }
    const int32_t status = fn(x, ai, mi, ri, &out, NULL);
    return finish(status, out);
}

static XLOPER12 *call_U32(xll_fn_u32 fn, double x, double a, double m, double r)
{
    uint32_t au = 0;
    int32_t mi = 0;
    int32_t ri = 0;
    double out = 0.0;
    if (!to_u32(a, &au) || !to_i32(m, &mi) || !to_i32(r, &ri)) {
        return error_result(xlerrNum);
    }
    const int32_t status = fn(x, au, mi, ri, &out, NULL);
    return finish(status, out);
}

static XLOPER12 *call_STR(xll_fn_str fn, double x, double a, double m, double r)
{
    uint32_t au = 0;
    int32_t mi = 0;
    int32_t ri = 0;
    uint8_t buf[XLL_STR_MAX + 1U];
    size_t needed = 0;
    if (!to_u32(a, &au) || !to_i32(m, &mi) || !to_i32(r, &ri)) {
        return error_result(xlerrNum);
    }
    const int32_t status = fn(x, au, mi, ri, buf, XLL_STR_MAX, &needed, NULL);
    if (status != 0) {
        return finish(status, 0.0);
    }
    if (needed > XLL_STR_MAX) {
        return error_result(xlerrValue);
    }
    buf[needed] = 0U;
    set_str(&g_result, g_text_result, (const char *)buf);
    return &g_result;
}

static XLOPER12 *call_MUL(xll_fn_mul fn, double x, double a, double m, double r)
{
    int32_t mi = 0;
    int32_t ri = 0;
    double out = 0.0;
    if (!to_i32(m, &mi) || !to_i32(r, &ri)) {
        return error_result(xlerrNum);
    }
    const int32_t status = fn(x, a, mi, ri, &out, NULL);
    return finish(status, out);
}

/* A whole number up to 2^53 in absolute value is exact in a double. */
static bool to_i64(double v, int64_t *out)
{
    if (!(v >= -9007199254740992.0 && v <= 9007199254740992.0)) {
        return false;
    }
    const int64_t i = (int64_t)v;
    *out = i;
    return (double)i == v;
}

static XLOPER12 *call_DIV(xll_fn_div fn, double x, double a, double m, double r)
{
    int64_t xi = 0;
    int64_t ai = 0;
    int32_t mi = 0;
    int64_t out = 0;
    (void)r; /* no fourth argument: the registered shape has three */
    if (!to_i64(x, &xi) || !to_i64(a, &ai) || !to_i32(m, &mi)) {
        return error_result(xlerrNum);
    }
    const int32_t status = fn(xi, ai, mi, &out, NULL);
    return finish(status, (double)out);
}

/* Prototypes and bodies of the UDFs, from the list. */
#define XLL_UDF(cfn, id, name, shape, argtext, help, h0, h1, h2, h3) \
    XLL_EXPORT XLOPER12 *xll_##id(double x, double a, double m, double r);
#include "udf_list.h"
#undef XLL_UDF

#define XLL_UDF(cfn, id, name, shape, argtext, help, h0, h1, h2, h3) \
    XLOPER12 *xll_##id(double x, double a, double m, double r) /* NOLINT(bugprone-macro-parentheses): token pasting names the function */ \
    { \
        return call_##shape(cfn, x, a, m, r); \
    }
#include "udf_list.h"
#undef XLL_UDF

/* Registers one function. Returns true when Excel accepted the call. */
static bool register_one(const XLOPER12 *module, const char *const text[XLL_REG_ARGS - 1])
{
    XCHAR bufs[XLL_REG_ARGS][XLL_STR_MAX + 1U];
    XLOPER12 ops[XLL_REG_ARGS];
    XLOPER12 *ptrs[XLL_REG_ARGS];
    XLOPER12 result;
    ops[0] = *module;
    ptrs[0] = &ops[0];
    for (size_t i = 1; i < XLL_REG_ARGS; i++) {
        ptrs[i] = &ops[i];
        const char *t = text[i - 1U];
        if (t == NULL) {
            set_missing(&ops[i]);
        } else if (i == 1U) {
            set_str_prefixed(&ops[i], bufs[i], "xll_", t);
        } else if (i == 5U) {
            set_num(&ops[i], 1.0);
        } else {
            set_str(&ops[i], bufs[i], t);
        }
    }
    result.xltype = xltypeNil;
    result.val.num = 0.0;
    return excel12v(xlfRegister, &result, XLL_REG_ARGS, ptrs) == xlretSuccess;
}

XLL_EXPORT int xlAutoOpen(void);
XLL_EXPORT int xlAutoClose(void);
XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action);
XLL_EXPORT void xlAutoFree12(XLOPER12 *op);

XLL_EXPORT int xlAutoOpen(void)
{
    XLOPER12 module;
    XLOPER12 *none[1] = {NULL};
    module.xltype = xltypeNil;
    module.val.num = 0.0;
    if (excel12v(xlGetName, &module, 0, none) != xlretSuccess) {
        return 0;
    }
    int ok = 1;
#define XLL_UDF(cfn, id, name, shape, argtext, help, h0, h1, h2, h3) \
    { \
        const char *const text[XLL_REG_ARGS - 1] = {#id, XLL_TYPES_##shape, name, argtext, \
                                                   "1", XLL_CATEGORY, NULL, NULL, help, h0, h1, h2, h3}; \
        if (!register_one(&module, text)) { \
            ok = 0; \
        } \
    }
#include "udf_list.h"
#undef XLL_UDF
    XLOPER12 *args[1] = {&module};
    (void)excel12v(xlFree, NULL, 1, args);
    return ok;
}

XLL_EXPORT int xlAutoClose(void)
{
    return 1;
}

XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action)
{
    bool wanted = false;
    if (action != NULL && action->xltype == xltypeNum) {
        wanted = action->val.num == 1.0;
    } else if (action != NULL && action->xltype == xltypeInt) {
        wanted = action->val.w == 1;
    }
    if (!wanted) {
        return error_result(xlerrValue);
    }
    set_str(&g_result, g_info_text, "Ricemath rounding");
    return &g_result;
}

/* No result of this XLL sets xlbitDLLFree: the call-back has nothing to release. */
XLL_EXPORT void xlAutoFree12(XLOPER12 *op)
{
    (void)op;
}
