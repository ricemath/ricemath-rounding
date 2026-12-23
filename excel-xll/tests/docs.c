/* Check of the user document docs/excel-xll.md against the XLL. Included by harness.c, which
 * supplies check(), udf4, TEXT_MAX and the Windows and XLOPER12 declarations.
 * The example lines are printed through the exported UDFs and compared with the text block
 * after the marker line of the document. The path is relative to the working folder of the gate. */

#define DOCS_PATH "docs/excel-xll.md"
#define DOCS_MARKER "<!-- expected output of the XLL harness example -->"
#define DOCS_FILE_MAX 262144U
#define DOCS_LINE_MAX 256U

typedef struct docs_call {
    const char *id;
    double args[4];
    size_t count;
} docs_call;

static const docs_call g_docs_calls[] = {
    {"decimals", {2.675, 2.0, 1.0, 1.0}, 4U},
    {"fixed", {2.675, 2.0, 1.0, 1.0}, 4U},
    {"multiple", {2.675, 0.05, 1.0, 1.0}, 4U},
    {"multiple", {2.675, 0.05, 99.0, 1.0}, 4U},
};

/* Writes one example line. A failed call gives an empty line. */
static void docs_make_line(HMODULE xll, const docs_call *call, char *dst, size_t cap)
{
    char proc[TEXT_MAX];
    char text[DOCS_LINE_MAX];
    dst[0] = '\0';
    (void)snprintf(proc, sizeof proc, "xll_%s", call->id);
    udf4 fn = (udf4)(void (*)(void))GetProcAddress(xll, proc);
    if (fn == NULL) {
        return;
    }
    const XLOPER12 *res = fn(call->args[0], call->args[1], call->args[2], call->args[3]);
    text[0] = '\0';
    if (res->xltype == xltypeNum) {
        (void)snprintf(text, sizeof text, "%.12g", res->val.num);
    } else if (res->xltype == xltypeStr && res->val.str != NULL) {
        size_t n = res->val.str[0];
        n = n < sizeof text - 1U ? n : sizeof text - 1U;
        for (size_t i = 0; i < n; i++) {
            text[i] = (char)res->val.str[i + 1U];
        }
        text[n] = '\0';
    } else if (res->xltype == xltypeErr && res->val.err == xlerrNum) {
        (void)snprintf(text, sizeof text, "#NUM!");
    }
    char name[TEXT_MAX];
    size_t used = 0;
    (void)snprintf(name, sizeof name, "ROUNDING.%s", call->id);
    for (size_t i = 0; name[i] != '\0'; i++) {
        name[i] = (char)(name[i] >= 'a' && name[i] <= 'z' ? name[i] - 'a' + 'A' : name[i]);
    }
    used = (size_t)snprintf(dst, cap, "%s(", name);
    for (size_t i = 0; i < call->count && used < cap; i++) {
        used += (size_t)snprintf(dst + used, cap - used, i == 0U ? "%g" : ", %g", call->args[i]);
    }
    if (used < cap) {
        (void)snprintf(dst + used, cap - used, ") = %s", text);
    }
}

/* Reads the file into buf. Returns the length, or 0 when the file is missing. */
static size_t docs_read(const char *path, char *buf, size_t cap)
{
    FILE *f = fopen(path, "rb");
    if (f == NULL) {
        return 0;
    }
    size_t n = fread(buf, 1, cap - 1U, f);
    (void)fclose(f);
    buf[n] = '\0';
    return n;
}

/* The document names every registered Excel id. */
static void docs_check_names(const char *doc)
{
#define XLL_UDF(cfn, id, name, shape, argtext, help, h0, h1, h2, h3) \
    if (strstr(doc, name) == NULL) { \
        (void)fprintf(stderr, "docs: the document does not name %s\n", name); \
        check(false, "document names every Excel id"); \
    } else { \
        check(true, "document names every Excel id"); \
    }
#include "udf_list.h"
#undef XLL_UDF
}

/* Compares the example lines with the text block after the marker. */
static void docs_check(HMODULE xll)
{
    static char doc[DOCS_FILE_MAX];
    size_t len = docs_read(DOCS_PATH, doc, sizeof doc);
    check(len > 0U, "document " DOCS_PATH " opens");
    if (len == 0U) {
        (void)fputs("docs: " DOCS_PATH " is missing\n", stderr);
        return;
    }
    docs_check_names(doc);
    const char *p = strstr(doc, DOCS_MARKER);
    check(p != NULL, "document has the example marker");
    if (p == NULL) {
        return;
    }
    p = strstr(p, "```text\n");
    check(p != NULL, "marker is followed by a text block");
    if (p == NULL) {
        return;
    }
    p += strlen("```text\n");
    for (size_t i = 0; i < sizeof g_docs_calls / sizeof g_docs_calls[0]; i++) {
        char want[DOCS_LINE_MAX];
        char got[DOCS_LINE_MAX];
        docs_make_line(xll, &g_docs_calls[i], want, sizeof want);
        const char *end = strchr(p, '\n');
        size_t n = end != NULL ? (size_t)(end - p) : strlen(p);
        n = n < sizeof got - 1U ? n : sizeof got - 1U;
        memcpy(got, p, n);
        got[n] = '\0';
        bool same = want[0] != '\0' && strcmp(want, got) == 0;
        if (!same) {
            (void)fprintf(stderr, "docs: example line %u differs\n  XLL:      %s\n  document: %s\n", (unsigned)(i + 1U), want, got);
        }
        check(same, "example line equals the document");
        if (end == NULL) {
            break;
        }
        p = end + 1;
    }
    check(strncmp(p, "```", 3) == 0, "example block has no extra line");
}
