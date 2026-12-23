/* Replay of the fixture results file through the UDFs of the XLL. Included by harness.c, which
 * supplies check(), bits(), udf4, TEXT_MAX and the Windows and XLOPER12 declarations. */

#define REPLAY_LINE_MAX 65536U
#define REPLAY_ARGS 4U
#define REPLAY_FIELDS 8U
#define REPLAY_DIFF_MAX 10U
#define REPLAY_TEXT_MAX 1024U
#define REPLAY_STR_MAX 255U
#define REPLAY_EXACT_INT 9007199254740992.0

typedef struct replay_fn {
    const char *fixture_name; /* name in the results file */
    const char *id;           /* UDF id: the export is xll_<id> */
} replay_fn;

static const replay_fn g_replay_fns[] = {
    {"round_decimals", "decimals"},    {"round_significant", "figures"},
    {"format_fixed", "fixed"},         {"format_scientific", "scientific"},
    {"round_to_multiple", "multiple"}, {"divide_rounded", "divide"},
};

typedef struct replay_counts {
    size_t lines;
    size_t replayed;
    size_t not_registered;
    size_t skipped_exact;
    size_t differences;
} replay_counts;

static int hex_digit(char c)
{
    if (c >= '0' && c <= '9') {
        return c - '0';
    }
    if (c >= 'a' && c <= 'f') {
        return c - 'a' + 10;
    }
    return -1;
}

/* Reads a float field: its bits as 16 hexadecimal digits. A "-" field is none, not hex. */
static bool replay_float(const char *s, double *out)
{
    uint64_t b = 0;
    size_t n = 0;
    for (; s[n] != '\0'; n++) {
        const int d = hex_digit(s[n]);
        if (d < 0 || n >= 16U) {
            return false;
        }
        b = (b << 4) | (uint64_t)d;
    }
    if (n != 16U) {
        return false;
    }
    memcpy(out, &b, sizeof *out);
    return true;
}

/* Reads a text field: t and the UTF-8 bytes as hexadecimal digits. */
static bool replay_text(const char *s, char *out, size_t cap)
{
    if (s[0] != 't') {
        return false;
    }
    size_t n = 0;
    for (size_t i = 1; s[i] != '\0'; i += 2U) {
        const int hi = hex_digit(s[i]);
        const int lo = (hi < 0 || s[i + 1U] == '\0') ? -1 : hex_digit(s[i + 1U]);
        if (lo < 0 || n + 1U >= cap) {
            return false;
        }
        out[n] = (char)((hi << 4) | lo);
        n++;
    }
    out[n] = '\0';
    return true;
}

static bool replay_int(const char *s, double *out)
{
    if (s[0] != 'i') {
        return false;
    }
    char *end = NULL;
    const long long v = strtoll(s + 1, &end, 10);
    /* An integer above 2^53 in absolute value is not exact in a double: it maps to 2^54, so that the
     * exact rule of replay_skipped sees it. */
    const bool wide = v > (long long)REPLAY_EXACT_INT || v < -(long long)REPLAY_EXACT_INT;
    *out = wide ? 2.0 * REPLAY_EXACT_INT : (double)v;
    return end != s + 1 && *end == '\0';
}

static bool replay_mode(const char *s, double *out)
{
    static const char *const names[] = {"half_even", "half_up", "half_down", "up", "down", "ceiling", "floor"};
    char text[REPLAY_TEXT_MAX];
    if (!replay_text(s, text, sizeof text)) {
        return false;
    }
    for (size_t i = 0; i < sizeof names / sizeof names[0]; i++) {
        if (strcmp(text, names[i]) == 0) {
            *out = (double)i;
            return true;
        }
    }
    return false;
}

static bool replay_reading(const char *s, double *out)
{
    char text[REPLAY_TEXT_MAX];
    if (!replay_text(s, text, sizeof text)) {
        return false;
    }
    if (strcmp(text, "exact") == 0) {
        *out = 0.0;
        return true;
    }
    if (strcmp(text, "shortest") == 0) {
        *out = 1.0;
        return true;
    }
    return false;
}

/* Splits a text in place at a separator. Returns the number of items (at most max). */
static size_t replay_split(char *list, char sep, char **items, size_t max)
{
    size_t n = 0;
    char *p = list;
    while (n < max) {
        items[n] = p;
        n++;
        char *cut = strchr(p, sep);
        if (cut == NULL) {
            break;
        }
        *cut = '\0';
        p = cut + 1;
    }
    return n;
}

static void replay_note(replay_counts *c, const char *name, const char *why)
{
    c->differences++;
    if (c->differences <= REPLAY_DIFF_MAX) {
        (void)fprintf(stderr, "REPLAY DIFFERENCE: %s: %s\n", name, why);
    }
}

/* Compares the UDF result with the expected result field. */
static void replay_compare(replay_counts *c, const char *name, const XLOPER12 *got, const char *expect,
                           const char *status_text, bool is_int)
{
    const int status = status_text[0] - '0';
    if (status != 0) {
        const int32_t want = (status == 1) ? xlerrNum : xlerrValue;
        if (got->xltype != xltypeErr || got->val.err != want) {
            replay_note(c, name, "expected the mapped error");
        }
        return;
    }
    if (expect[0] == 't') {
        char want[REPLAY_TEXT_MAX];
        char have[REPLAY_TEXT_MAX] = {0};
        if (!replay_text(expect, want, sizeof want) || got->xltype != xltypeStr || got->val.str == NULL) {
            replay_note(c, name, "expected a text");
            return;
        }
        const size_t n = got->val.str[0];
        for (size_t i = 0; i < n && i + 1U < sizeof have; i++) {
            have[i] = (char)got->val.str[i + 1U];
        }
        if (strcmp(want, have) != 0) {
            replay_note(c, name, "text differs");
        }
        return;
    }
    double want = 0.0;
    const bool parsed = is_int ? replay_int(expect, &want) : replay_float(expect, &want);
    if (!parsed || got->xltype != xltypeNum || bits(got->val.num) != bits(want)) {
        replay_note(c, name, "bits differ");
    }
}

static const replay_fn *replay_find(const char *case_name)
{
    char fname[TEXT_MAX];
    (void)snprintf(fname, sizeof fname, "%s", case_name);
    char *colon = strchr(fname, ':');
    if (colon != NULL) {
        *colon = '\0';
    }
    for (size_t i = 0; i < sizeof g_replay_fns / sizeof g_replay_fns[0]; i++) {
        if (strcmp(g_replay_fns[i].fixture_name, fname) == 0) {
            return &g_replay_fns[i];
        }
    }
    return NULL;
}

/* Parses the argument list of a row into four doubles. */
static bool replay_args(const char *id, char *list, double a[REPLAY_ARGS])
{
    char *items[REPLAY_ARGS];
    const size_t n = replay_split(list, ',', items, REPLAY_ARGS);
    const bool is_div = strcmp(id, "divide") == 0;
    if (n != (is_div ? 3U : 4U)) {
        return false;
    }
    bool ok = replay_float(items[0], &a[0]);
    if (is_div) {
        ok = replay_int(items[0], &a[0]) && replay_int(items[1], &a[1]);
    } else if (strcmp(id, "multiple") == 0) {
        ok = ok && replay_float(items[1], &a[1]);
    } else {
        ok = ok && replay_int(items[1], &a[1]);
    }
    ok = ok && replay_mode(items[2], &a[2]);
    return ok && (is_div || replay_reading(items[3], &a[3]));
}

/* The exact rules of the skipped rows: an integer above 2^53 is not exact in a double (the UDF
 * gives #NUM! for it) and a text above 255 characters does not fit an Excel string. */
static bool replay_skipped(bool is_div, const double a[REPLAY_ARGS], const char *result, const char *status)
{
    const bool ok = strcmp(status, "0") == 0;
    double want = 0.0;
    const bool wide_arg = is_div && (a[0] > REPLAY_EXACT_INT || a[0] < -REPLAY_EXACT_INT ||
                                     a[1] > REPLAY_EXACT_INT || a[1] < -REPLAY_EXACT_INT);
    const bool wide_result = is_div && ok && replay_int(result, &want) &&
                             (want > REPLAY_EXACT_INT || want < -REPLAY_EXACT_INT);
    const bool long_text = result[0] == 't' && ok && strlen(result) > 2U * REPLAY_STR_MAX + 1U;
    return wide_arg || wide_result || long_text;
}

/* Replays one R line. Fields: R, type, number, name:case, arguments, results, status, detail. */
static void replay_line(HMODULE xll, char *line, replay_counts *c)
{
    char *f[REPLAY_FIELDS];
    if (replay_split(line, '\t', f, REPLAY_FIELDS) != REPLAY_FIELDS) {
        replay_note(c, "line", "not eight fields");
        return;
    }
    c->lines++;
    const replay_fn *row = replay_find(f[3]);
    udf4 fn = NULL;
    if (row != NULL && strcmp(f[1], "f32") != 0) {
        char proc[TEXT_MAX];
        (void)snprintf(proc, sizeof proc, "xll_%s", row->id);
        fn = (udf4)(void (*)(void))GetProcAddress(xll, proc);
    }
    if (fn == NULL) {
        c->not_registered++;
        return;
    }
    double a[REPLAY_ARGS] = {0.0, 0.0, 0.0, 0.0};
    if (!replay_args(row->id, f[4], a)) {
        replay_note(c, f[3], "arguments do not parse");
        return;
    }
    const bool is_div = strcmp(row->id, "divide") == 0;
    if (replay_skipped(is_div, a, f[5], f[6])) {
        c->skipped_exact++;
        return;
    }
    const XLOPER12 *got = fn(a[0], a[1], a[2], a[3]);
    c->replayed++;
    replay_compare(c, f[3], got, f[5], f[6], is_div);
}

/* Replays every R line of a registered UDF. A missing results file fails. */
static void replay_results(HMODULE xll, const char *path)
{
    FILE *file = fopen(path, "rb");
    check(file != NULL, "results file opens for the replay");
    if (file == NULL) {
        return;
    }
    static char line[REPLAY_LINE_MAX];
    replay_counts counts = {0, 0, 0, 0, 0};
    while (fgets(line, (int)sizeof line, file) != NULL) {
        size_t len = strlen(line);
        while (len > 0U && (line[len - 1U] == '\n' || line[len - 1U] == '\r')) {
            len--;
            line[len] = '\0';
        }
        if (line[0] == 'R' && line[1] == '\t') {
            replay_line(xll, line, &counts);
        }
    }
    (void)fclose(file);
    (void)printf("replay: %u R lines, %u replayed, %u of functions not registered, %u skipped by exact rule, "
                 "%u differences\n",
                 (unsigned)counts.lines, (unsigned)counts.replayed, (unsigned)counts.not_registered,
                 (unsigned)counts.skipped_exact, (unsigned)counts.differences);
    check(counts.differences == 0U, "replay has no difference");
}
