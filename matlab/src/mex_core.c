/*
 * MEX gateway over the ricemath-rounding C library.
 * The table and the per-function call switches come from tools/matlab/gen_mex.py.
 * Call: ricemath_rounding_mex(name, x, p, mode, reading), or (name, a, b, mode) for the
 * integer division, or ('version') or ('functions').
 */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_rounding.h"
#include "ricemath_rounding_mex_table.h"

#define RM_NAME_MAX 64U
#define RM_ID_INPUT "ricemath:rounding:input"
#define RM_ID_LENGTH "ricemath:rounding:length"

static const char *const rm_kind_names[] = {"success", "input", "length", "overflow", "null", "internal"};

/* Throw the error of a C status with the detail text of the library. */
static void rm_fail(int32_t status, const rm_rounding_detail *info)
{
    char id[64];
    char msg[160];
    size_t kind = (status >= 1 && status <= 5) ? (size_t)status : 5U;
    (void)snprintf(id, sizeof id, "ricemath:rounding:%s", rm_kind_names[kind]);
    (void)snprintf(msg, sizeof msg, "%.32s: %.80s", (const char *)info->argument,
                   (const char *)info->reason);
    mexErrMsgIdAndTxt(id, "%s", msg);
}

/* Element i of a double or single array; a one-element array is broadcast. */
static double rm_elem(const mxArray *a, size_t i)
{
    size_t k = (mxGetNumberOfElements(a) == 1U) ? 0U : i;
    if (mxIsSingle(a)) {
        const float *f = (const float *)mxGetData(a);
        return (double)f[k];
    }
    return mxGetPr(a)[k];
}

/* A parameter that C takes as an integer must be a whole number in range. */
static double rm_param(double p, int ptype)
{
    double lo = (ptype == RM_P_I32) ? -2147483648.0 : 0.0;
    double hi = (ptype == RM_P_I32) ? 2147483647.0 : 4294967295.0;
    if (ptype == RM_P_REAL) {
        return p;
    }
    if (!(p >= lo && p <= hi) || p != floor(p)) {
        mexErrMsgIdAndTxt(RM_ID_INPUT, "parameter must be an integer in range");
    }
    return p;
}

/* A scalar int32 option (mode or reading). */
static int32_t rm_option(const mxArray *a)
{
    double v = 0.0;
    if (!mxIsDouble(a) || mxGetNumberOfElements(a) != 1U) {
        mexErrMsgIdAndTxt(RM_ID_INPUT, "mode and reading must be real scalars");
    }
    v = mxGetPr(a)[0];
    if (!(v >= -2147483648.0 && v <= 2147483647.0) || v != floor(v)) {
        mexErrMsgIdAndTxt(RM_ID_INPUT, "mode and reading must be integers");
    }
    return (int32_t)v;
}

/* Check the class of a numeric input and return its element count. */
static size_t rm_count(const mxArray *a, int want_int64)
{
    int ok = want_int64 != 0 ? (mxGetClassID(a) == mxINT64_CLASS)
                             : (mxIsDouble(a) || mxIsSingle(a));
    if (!ok || mxIsComplex(a)) {
        mexErrMsgIdAndTxt(RM_ID_INPUT, "inputs must be real arrays of the expected class");
    }
    return mxGetNumberOfElements(a);
}

/* The array that gives the output shape, and the broadcast count. */
static const mxArray *rm_shape(const mxArray *x, const mxArray *p, size_t *n)
{
    size_t nx = mxGetNumberOfElements(x);
    size_t np = mxGetNumberOfElements(p);
    if (nx != np && nx != 1U && np != 1U) {
        mexErrMsgIdAndTxt(RM_ID_LENGTH, "array inputs must have the same size or be scalar");
    }
    *n = (nx == 1U) ? np : nx;
    return (nx == 1U && np != 1U) ? p : x;
}

static mxArray *rm_text_one(size_t fn, int single, double x, double p, const int32_t opt[2])
{
    rm_rounding_detail info = {0, {0}, {0}};
    size_t needed = 0U;
    uint8_t *buf = NULL;
    mxArray *res = NULL;
    int32_t status = rm_call_text(fn, single, x, p, opt[0], opt[1], NULL, 0U, &needed, &info);
    if (status != 0) {
        rm_fail(status, &info);
    }
    buf = (uint8_t *)mxMalloc(needed + 1U);
    status = rm_call_text(fn, single, x, p, opt[0], opt[1], buf, needed, &needed, &info);
    if (status != 0) {
        mxFree(buf);
        rm_fail(status, &info);
    }
    buf[needed] = 0U;
    res = mxCreateString((const char *)buf);
    mxFree(buf);
    return res;
}

static mxArray *rm_run_text(size_t fn, const rm_entry *e, const mxArray *prhs[])
{
    size_t n = 0U;
    const mxArray *shape = NULL;
    const int32_t opt[2] = {rm_option(prhs[3]), rm_option(prhs[4])};
    int single = mxIsSingle(prhs[1]);
    (void)rm_count(prhs[1], 0);
    (void)rm_count(prhs[2], 0);
    shape = rm_shape(prhs[1], prhs[2], &n);
    if (mxGetNumberOfElements(prhs[1]) == 1U && mxGetNumberOfElements(prhs[2]) == 1U) {
        return rm_text_one(fn, single, rm_elem(prhs[1], 0U), rm_param(rm_elem(prhs[2], 0U), e->ptype), opt);
    }
    mxArray *cells = mxCreateCellArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape));
    for (size_t i = 0U; i < n; i++) {
        double x = rm_elem(prhs[1], i);
        double p = rm_param(rm_elem(prhs[2], i), e->ptype);
        mxSetCell(cells, (mwIndex)i, rm_text_one(fn, single, x, p, opt));
    }
    return cells;
}

static mxArray *rm_run_real(size_t fn, const rm_entry *e, const mxArray *prhs[])
{
    size_t n = 0U;
    const int32_t opt[2] = {rm_option(prhs[3]), rm_option(prhs[4])};
    int single = mxIsSingle(prhs[1]) || (e->ptype == RM_P_REAL && mxIsSingle(prhs[2]));
    mxArray *res = NULL;
    (void)rm_count(prhs[1], 0);
    (void)rm_count(prhs[2], 0);
    const mxArray *shape = rm_shape(prhs[1], prhs[2], &n);
    res = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                               single != 0 ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    for (size_t i = 0U; i < n; i++) {
        rm_rounding_detail info = {0, {0}, {0}};
        double r = 0.0;
        double p = rm_param(rm_elem(prhs[2], i), e->ptype);
        int32_t status = rm_call_real(fn, single, rm_elem(prhs[1], i), p, opt[0], opt[1], &r, &info);
        if (status != 0) {
            mxDestroyArray(res);
            rm_fail(status, &info);
        }
        if (single != 0) {
            ((float *)mxGetData(res))[i] = (float)r;
        } else {
            mxGetPr(res)[i] = r;
        }
    }
    return res;
}

static mxArray *rm_run_div(size_t fn, const mxArray *prhs[])
{
    size_t n = 0U;
    const int32_t mode = rm_option(prhs[3]);
    const mxArray *shape = NULL;
    mxArray *res = NULL;
    (void)rm_count(prhs[1], 1);
    (void)rm_count(prhs[2], 1);
    shape = rm_shape(prhs[1], prhs[2], &n);
    res = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                               mxINT64_CLASS, mxREAL);
    for (size_t i = 0U; i < n; i++) {
        const int64_t *a = (const int64_t *)mxGetData(prhs[1]);
        const int64_t *b = (const int64_t *)mxGetData(prhs[2]);
        rm_rounding_detail info = {0, {0}, {0}};
        int32_t status = rm_call_div(fn, a[(mxGetNumberOfElements(prhs[1]) == 1U) ? 0U : i],
                                     b[(mxGetNumberOfElements(prhs[2]) == 1U) ? 0U : i], mode,
                                     &((int64_t *)mxGetData(res))[i], &info);
        if (status != 0) {
            mxDestroyArray(res);
            rm_fail(status, &info);
        }
    }
    return res;
}

static mxArray *rm_function_names(void)
{
    mwSize dims[2] = {RM_COUNT, 1};
    mxArray *cells = mxCreateCellArray(2, dims);
    for (size_t i = 0U; i < RM_COUNT; i++) {
        mxSetCell(cells, (mwIndex)i, mxCreateString(rm_table[i].name));
    }
    return cells;
}

/* Run the function at index fn; a null result means a wrong name or argument count. */
static mxArray *rm_dispatch(size_t fn, int nrhs, const mxArray *prhs[])
{
    if (fn >= RM_COUNT || nrhs != ((rm_table[fn].cls == RM_CLS_DIV) ? 4 : 5)) {
        return NULL;
    }
    if (rm_table[fn].cls == RM_CLS_REAL) {
        return rm_run_real(fn, &rm_table[fn], prhs);
    }
    if (rm_table[fn].cls == RM_CLS_TEXT) {
        return rm_run_text(fn, &rm_table[fn], prhs);
    }
    return rm_run_div(fn, prhs);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[RM_NAME_MAX];
    size_t fn = 0U;
    (void)nlhs;
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, RM_NAME_MAX) != 0) {
        mexErrMsgIdAndTxt(RM_ID_INPUT, "the first argument must be a command name");
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(RM_MEX_VERSION);
        return;
    }
    if (strcmp(name, "functions") == 0) {
        plhs[0] = rm_function_names();
        return;
    }
    while (fn < RM_COUNT && strcmp(name, rm_table[fn].name) != 0) {
        fn++;
    }
    plhs[0] = rm_dispatch(fn, nrhs, prhs);
    if (plhs[0] == NULL) {
        mexErrMsgIdAndTxt(RM_ID_INPUT, "unknown function name or wrong number of arguments");
    }
}
