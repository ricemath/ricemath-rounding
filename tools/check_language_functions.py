#!/usr/bin/env python3
"""Check that each language folder has each function of the C header.

Standard library only. Run: python3 -I tools/check_language_functions.py [--root DIR] [--self-test]
Exit 0: every language has every function, or has an exception in docs/language-coverage.md.
Exit 1: a function is absent, an exception has a bad reason, or an exception is not necessary.
"""
import os
import re
import shutil
import subprocess
import sys
import tempfile

HEADER_DIR = "capi/include"
PREFIX = "rm_rounding_"
COVERAGE = "docs/language-coverage.md"

# One table of rules. Keep it short.
# Functions a user does not call (status text, error kind, work length, struct size).
NOT_USER_CALLED = ("status_text", "error_kind", "work_length", "struct_size")
# Endings that a language can drop or move; the form with an uncertainty is compared separately.
ENDINGS = ("_f32", "_u", "_propagate", "_with", "_batch", "_detail")
# Languages: folder -> (source suffixes, folders that are not source)
LANGUAGES = {
    "go": ((".go",), ("go/cgo",)),
    "python": ((".py",), ("python/tests",)),
    "wasm": ((".rs", ".js", ".ts"), ("wasm/tests", "wasm/examples")),
    "r": ((".R", ".c"), ("r/tests",)),
    "perl": ((".pm", ".pl"), ("perl/t", "perl/examples")),
    "java": ((".java",), ("java/src/test",)),
    "csharp": ((".cs",), ("csharp/tests", "csharp/package-test")),
    "ada": ((".ads", ".adb"), ("ada/tests", "ada/examples")),
    "fortran": ((".f90",), ("fortran/test",)),
    "matlab": ((".m", ".c", ".h"), ("matlab/tests", "matlab/examples", "matlab/pkg")),
    "excel": ((".ts", ".json"), ("excel/tests", "excel/examples", "excel/tools")),
    "excel-xll": ((".c", ".h"), ("excel-xll/tests",)),
    "cobol": ((".md",), ()),  # A README counts here only: a program calls the C function.
}
README_ONLY = ("cobol",)
BAD_REASONS = ("not written yet", "todo", "tbd", "later", "missing", "not done")


def norm(name):
    return re.sub(r"[^a-z0-9]", "", name.lower())


def header_functions(root):
    names = []
    hdir = os.path.join(root, HEADER_DIR)
    for fn in sorted(os.listdir(hdir)) if os.path.isdir(hdir) else []:
        if fn.endswith(".h"):
            with open(os.path.join(hdir, fn), encoding="utf-8") as f:
                text = f.read()
            for m in re.finditer(r"\b" + PREFIX + r"([a-z0-9_]+)\s*\(", text):
                if m.group(1) not in names:
                    names.append(m.group(1))
    return names


def user_called(names):
    return [n for n in names if n not in NOT_USER_CALLED]


def identifiers(root, lang):
    suffixes, skip = LANGUAGES[lang]
    found = set()
    base = os.path.join(root, lang)
    for d, dirs, files in os.walk(base):
        rel = os.path.relpath(d, root)
        if any(rel == s or rel.startswith(s + os.sep) for s in skip) or "node_modules" in d:
            dirs[:] = []
            continue
        for fn in files:
            if lang in README_ONLY:
                if fn != "README.md":
                    continue
            elif not fn.endswith(suffixes) or fn.lower().startswith("readme"):
                continue
            with open(os.path.join(d, fn), encoding="utf-8", errors="replace") as f:
                text = f.read()
            for tok in re.findall(r"[A-Za-z][A-Za-z0-9_]*", text):
                found.add(norm(tok))
                if tok.startswith(PREFIX):
                    found.add(norm(tok[len(PREFIX):]))
    return found


def present(name, ids):
    """A name is there when its normal form is an identifier, with the prefix removed."""
    n = norm(name)
    if n in ids:
        return True
    base = name
    for e in ENDINGS:
        if base.endswith(e):
            base = base[: -len(e)]
    # A form with an uncertainty is compared separately: only an exact name counts for it.
    return False if base != name else False


def parse_exceptions(root):
    path = os.path.join(root, COVERAGE)
    rows = []
    if not os.path.exists(path):
        return rows, [COVERAGE + ": file is absent"]
    errors = []
    with open(path, encoding="utf-8") as f:
        for no, line in enumerate(f, 1):
            line = line.strip()
            if not line.startswith("|"):
                continue
            cells = [c.strip() for c in line.strip("|").split("|")]
            if len(cells) < 3 or cells[0].lower() == "language" or set(cells[0]) <= set("-: "):
                continue
            lang, func, reason = cells[0].strip("`"), cells[1].strip("`"), cells[2]
            if lang not in LANGUAGES:
                errors.append("%s:%d: unknown language %s" % (COVERAGE, no, lang))
            elif not reason or any(reason.lower().strip(". ") == b for b in BAD_REASONS) or "not written yet" in reason.lower():
                errors.append("%s:%d: %s %s: reason is not valid: %r" % (COVERAGE, no, lang, func, reason))
            else:
                rows.append((lang, func, no))
    return rows, errors


def check(root, out=sys.stdout):
    errors = []
    names = header_functions(root)
    if not names:
        print("ERROR: no function name found in " + HEADER_DIR, file=out)
        return 1
    called = user_called(names)
    rows, errs = parse_exceptions(root)
    errors += errs
    used = set()
    for lang in LANGUAGES:
        if not os.path.isdir(os.path.join(root, lang)):
            errors.append("%s: folder is absent" % lang)
            continue
        ids = identifiers(root, lang)
        have = 0
        for n in called:
            if present(n, ids):
                have += 1
                if any(r[0] == lang and r[1] == n for r in rows):
                    errors.append("%s %s: exception is not necessary" % (lang, n))
                    used.add((lang, n))
            elif any(r[0] == lang and r[1] == n for r in rows):
                have += 1
                used.add((lang, n))
            else:
                errors.append("%s: function %s is absent" % (lang, n))
        print("%s: %d of %d functions" % (lang, have, len(called)), file=out)
    for lang, func, no in rows:
        if func not in called:
            errors.append("%s:%d: exception %s %s names no function" % (COVERAGE, no, lang, func))
    for e in errors:
        print("ERROR: " + e, file=out)
    return 1 if errors else 0


def self_test(root):
    """Copy one folder, remove one function, and expect the check to name it."""
    names = user_called(header_functions(root))
    if not names:
        print("self-test: no function name found")
        return 1
    victim = names[0]
    tmp = tempfile.mkdtemp(prefix="langcheck-")
    try:
        for part in (HEADER_DIR, "docs/language-coverage.md") + tuple(LANGUAGES):
            src = os.path.join(root, part)
            dst = os.path.join(tmp, part)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            if os.path.isdir(src):
                shutil.copytree(src, dst, symlinks=True, ignore=shutil.ignore_patterns("node_modules", "target"))
            elif os.path.exists(src):
                shutil.copy(src, dst)
        lang = "python"
        for d, _, files in os.walk(os.path.join(tmp, lang)):
            for fn in files:
                if fn.endswith(".py"):
                    p = os.path.join(d, fn)
                    with open(p, encoding="utf-8") as f:
                        text = f.read()
                    text = re.sub(r"(?i)" + re.escape(victim), "gone_" + norm(victim)[:3], text)
                    text = re.sub(r"(?i)" + re.escape("".join(w.capitalize() for w in victim.split("_"))), "Gone", text)
                    with open(p, "w", encoding="utf-8") as f:
                        f.write(text)
        class Sink:
            buf = []
            def write(self, s):
                self.buf.append(s)
        sink = Sink()
        code = check(tmp, sink)
        text = "".join(sink.buf)
        want = "%s: function %s is absent" % (lang, victim)
        if code != 1 or want not in text:
            print("self-test FAILED: the check did not name " + want)
            print(text)
            return 1
        print("self-test ok: the check names %s %s" % (lang, victim))
        return 0
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main(argv):
    root = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
    if "--root" in argv:
        root = os.path.abspath(argv[argv.index("--root") + 1])
    if "--self-test" in argv:
        return self_test(root)
    return check(root)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
