/* Console harness for the XLL: plays the Excel host, loads the XLL, checks the registration
 * and calls each UDF. Usage: harness.exe <xll> <fixture_results.tsv> <fixtures dir> */
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#include "ricemath_rounding.h"
#include "xll_abi.h"


#define MAX_REG 64
#define REG_ARGS 14
#define TEXT_MAX 256

typedef struct reg_row {
    char text[REG_ARGS][TEXT_MAX];
} reg_row;

static reg_row g_reg[MAX_REG];
static size_t g_reg_count = 0;
static int g_failures = 0;
static int g_checks = 0;

static void check(bool ok, const char *what)
{
    g_checks++;
    if (!ok) {
        g_failures++;
        (void)fprintf(stderr, "FAIL: %s\n", what);
    }
}

static void narrow(const XLOPER12 *op, char *dst)
{
    dst[0] = '\0';
    if (op->xltype == xltypeStr && op->val.str != NULL) {
        size_t n = op->val.str[0];
        if (n > TEXT_MAX - 1U) {
            n = TEXT_MAX - 1U;
        }
        for (size_t i = 0; i < n; i++) {
            dst[i] = (char)op->val.str[i + 1U];
        }
        dst[n] = '\0';
    } else if (op->xltype == xltypeNum) {
        (void)snprintf(dst, TEXT_MAX, "#%g", op->val.num);
    }
}

/* The call-back that the XLL looks up in the host process. */
__declspec(dllexport) int MdCallBack12(int xlfn, int count, XLOPER12 **opers, XLOPER12 *result);

int MdCallBack12(int xlfn, int count, XLOPER12 **opers, XLOPER12 *result)
{
    if (xlfn == xlfRegister && count == REG_ARGS && g_reg_count < MAX_REG) {
        for (int i = 0; i < REG_ARGS; i++) {
            narrow(opers[i], g_reg[g_reg_count].text[i]);
        }
        g_reg_count++;
        if (result != NULL) {
            result->xltype = xltypeNum;
            result->val.num = (double)g_reg_count;
        }
        return xlretSuccess;
    }
    if (xlfn == xlGetName && result != NULL) {
        static XCHAR name[8] = {6, 'h', 'a', 'r', 'n', 'e', 's'};
        result->xltype = xltypeStr | xlbitXLFree;
        result->val.str = name;
        return xlretSuccess;
    }
    if (xlfn == xlCoerce && count >= 1 && result != NULL) {
        *result = *opers[0];
        return xlretSuccess;
    }
    if (xlfn == xlFree) {
        return xlretSuccess;
    }
    return xlretInvXlfn;
}

typedef XLOPER12 *(*udf4)(double, double, double, double);
typedef int (*open_fn)(void);

static uint64_t bits(double v)
{
    uint64_t b = 0;
    memcpy(&b, &v, sizeof b);
    return b;
}

static void check_row_registered(const char *c_id, const char *name, const char *types, const char *argtext)
{
    size_t seen = 0;
    char proc[TEXT_MAX];
    (void)snprintf(proc, sizeof proc, "xll_%s", c_id);
    for (size_t i = 0; i < g_reg_count; i++) {
        if (strcmp(g_reg[i].text[1], proc) == 0) {
            seen++;
            check(strcmp(g_reg[i].text[2], types) == 0, "type text");
            check(strcmp(g_reg[i].text[3], name) == 0, "Excel name");
            check(strcmp(g_reg[i].text[4], argtext) == 0, "argument text");
            check(strcmp(g_reg[i].text[6], "ricemath rounding") == 0, "category");
            check(g_reg[i].text[9][0] != '\0', "function help");
        }
    }
    check(seen == 1U, "row registered once");
}

static void check_udf(HMODULE xll, const char *c_id, double ok_args[4], double bad_args[4], double expected)
{
    char proc[TEXT_MAX];
    (void)snprintf(proc, sizeof proc, "xll_%s", c_id);
    udf4 fn = (udf4)(void (*)(void))GetProcAddress(xll, proc);
    check(fn != NULL, "UDF export found");
    if (fn == NULL) {
        return;
    }
    const XLOPER12 *good = fn(ok_args[0], ok_args[1], ok_args[2], ok_args[3]);
    check(good->xltype == xltypeNum, "valid input gives a number");
    check(good->xltype == xltypeNum && bits(good->val.num) == bits(expected), "valid input gives the C bits");
    const XLOPER12 *bad = fn(bad_args[0], bad_args[1], bad_args[2], bad_args[3]);
    check(bad->xltype == xltypeErr && bad->val.err == xlerrNum, "invalid input gives #NUM!");
}

#include "replay.c" // NOLINT(bugprone-suspicious-include): the replay shares the statics of this unit

#include "docs.c" // NOLINT(bugprone-suspicious-include): the document check shares the statics of this unit

/* A text UDF gives the C bytes for one valid input and #NUM! for an invalid argument. */
typedef int32_t (*c_text_fn)(double, uint32_t, int32_t, int32_t, uint8_t *, size_t, size_t *, rm_rounding_detail *);

static void check_text_udf(HMODULE xll, const char *c_id, c_text_fn cfn)
{
    char proc[TEXT_MAX];
    (void)snprintf(proc, sizeof proc, "xll_%s", c_id);
    udf4 fn = (udf4)(void (*)(void))GetProcAddress(xll, proc);
    check(fn != NULL, "text UDF export found");
    if (fn == NULL) {
        return;
    }
    uint8_t buf[256];
    size_t needed = 0;
    check(cfn(2.675, 2U, 1, 1, buf, sizeof buf - 1U, &needed, NULL) == 0, "C text");
    const XLOPER12 *good = fn(2.675, 2.0, 1.0, 1.0);
    bool same = good->xltype == xltypeStr && good->val.str != NULL && good->val.str[0] == needed;
    for (size_t i = 0; same && i < needed; i++) {
        same = good->val.str[i + 1U] == (XCHAR)buf[i];
    }
    check(same, "text UDF gives the C bytes");
    const XLOPER12 *bad = fn(2.675, -1.0, 1.0, 1.0);
    check(bad->xltype == xltypeErr && bad->val.err == xlerrNum, "invalid text input gives #NUM!");
}

/* Every C export of the header in scope has a UDF row. The f32 variants have no UDF: Excel numbers
 * are doubles. A missing row fails and names the export. */
static void check_exports_covered(void)
{
    static const char *const exports[] = {
        "rm_rounding_round_decimals", "rm_rounding_round_significant", "rm_rounding_round_to_multiple",
        "rm_rounding_write_fixed",    "rm_rounding_write_scientific",  "rm_rounding_divide_rounded",
    };
    for (size_t i = 0; i < sizeof exports / sizeof exports[0]; i++) {
        bool found = false;
#define XLL_UDF(cfn, id, name, shape, argtext, help, h0, h1, h2, h3) found = found || strcmp(#cfn, exports[i]) == 0;
#include "udf_list.h"
#undef XLL_UDF
        if (!found) {
            (void)fprintf(stderr, "missing UDF row for export %s\n", exports[i]);
        }
        check(found, "export has a UDF row");
    }
}

/* Reads the results file. An empty file is a note: the producer is not on the base. */
static void check_results_file(const char *path)
{
    FILE *f = fopen(path, "rb");
    check(f != NULL, "results file opens");
    if (f == NULL) {
        return;
    }
    char line[4096];
    size_t rows = 0;
    bool end = false;
    while (fgets(line, (int)sizeof line, f) != NULL) {
        if (line[0] == 'R' && line[1] == '\t') {
            rows++;
        } else if (strncmp(line, "END\t", 4) == 0 || strncmp(line, "END ", 4) == 0) {
            end = true;
        }
    }
    (void)fclose(f);
    if (rows == 0U && !end) {
        (void)puts("NOTE: the results file is empty; the replay of later parts has no rows");
    } else {
        check(end, "results file ends with END");
    }
    (void)printf("results file: %u R lines\n", (unsigned)rows);
}

int main(int argc, char **argv)
{
    if (argc < 4) {
        (void)fputs("usage: harness <xll> <results.tsv> <fixtures dir>\n", stderr);
        return 2;
    }
    HMODULE xll = LoadLibraryA(argv[1]);
    check(xll != NULL, "XLL loads");
    if (xll == NULL) {
        return 1;
    }
    open_fn open_xll = (open_fn)(void (*)(void))GetProcAddress(xll, "xlAutoOpen");
    check(open_xll != NULL, "xlAutoOpen exported");
    if (open_xll != NULL) {
        check(open_xll() == 1, "xlAutoOpen returns 1");
    }
    size_t rows = 0;
#define XLL_UDF(cfn, id, name, shape, argtext, help, h0, h1, h2, h3) \
    check_row_registered(#id, name, XLL_TYPES_##shape, argtext); \
    rows++;
#include "udf_list.h"
#undef XLL_UDF
    check(g_reg_count == rows, "no row registered twice or extra");
    (void)printf("registered %u of %u rows\n", (unsigned)g_reg_count, (unsigned)rows);

    double out = 0.0;
    double dec_ok[4] = {2.675, 2.0, 1.0, 1.0};
    double dec_bad[4] = {2.675, 1e10, 1.0, 1.0};
    check(rm_rounding_round_decimals(2.675, 2, 1, 1, &out, NULL) == 0, "C decimals");
    check_udf(xll, "decimals", dec_ok, dec_bad, out);
    double fig_ok[4] = {123456.0, 3.0, 0.0, 0.0};
    double fig_bad[4] = {123456.0, -1.0, 0.0, 0.0};
    check(rm_rounding_round_significant(123456.0, 3, 0, 0, &out, NULL) == 0, "C figures");
    check_udf(xll, "figures", fig_ok, fig_bad, out);

    check_exports_covered();
    double mul_ok[4] = {2.675, 0.05, 1.0, 1.0};
    double mul_bad[4] = {2.675, 0.05, 99.0, 1.0};
    check(rm_rounding_round_to_multiple(2.675, 0.05, 1, 1, &out, NULL) == 0, "C multiple");
    check_udf(xll, "multiple", mul_ok, mul_bad, out);
    int64_t quotient = 0;
    double div_ok[4] = {7.0, 2.0, 1.0, 0.0};
    double div_bad[4] = {7.0, 0.0, 1.0, 0.0};
    check(rm_rounding_divide_rounded(7, 2, 1, &quotient, NULL) == 0, "C divide");
    check_udf(xll, "divide", div_ok, div_bad, (double)quotient);
    check_text_udf(xll, "fixed", rm_rounding_write_fixed);
    check_text_udf(xll, "scientific", rm_rounding_write_scientific);

    docs_check(xll);
    check_results_file(argv[2]);
    replay_results(xll, argv[2]);
    (void)printf("harness: %d checks, %d failures\n", g_checks, g_failures);
    return g_failures == 0 ? 0 : 1;
}
