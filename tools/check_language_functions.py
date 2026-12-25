#!/usr/bin/env python3
"""Check that each language folder has each function of the C header.

Standard library only. Run: python3 -I tools/check_language_functions.py [--root DIR] [--self-test]
Exit 0: every language has every function, or has an exception in docs/language-coverage.md.
Exit 1: a function is absent, an exception has a bad reason, or an exception is not necessary.
"""
import io
import os
import re
import shutil
import sys
import tempfile
from pathlib import Path

HEADER_DIR = "capi/include"
PREFIX = "rm_rounding_"
COVERAGE = "docs/language-coverage.md"

# One table of rules. Keep it short.
# Functions a user does not call (status text, error kind, work length, struct size).
NOT_USER_CALLED = ("status_text", "error_kind", "work_length", "struct_size")
# Endings (_f32, _u, _propagate, _with, _batch, _detail) are part of the name: a name with an
# ending is compared as its own function, never as the name without it.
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
    hdir = Path(root) / HEADER_DIR
    for fp in sorted(hdir.glob("*.h")) if hdir.is_dir() else []:
        text = fp.read_text(encoding="utf-8")
        for m in re.finditer(r"\b" + PREFIX + r"([a-z0-9_]+)\s*\(", text):
            if m.group(1) not in names:
                names.append(m.group(1))
    return names


def user_called(names):
    return [n for n in names if n not in NOT_USER_CALLED]


def identifiers(root, lang):
    suffixes, skip = LANGUAGES[lang]
    found = set()
    for d, dirs, files in os.walk(Path(root) / lang):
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
            text = (Path(d) / fn).read_text(encoding="utf-8", errors="replace")
            for tok in re.findall(r"[A-Za-z][A-Za-z0-9_]*", text):
                found.add(norm(tok))
                if tok.startswith(PREFIX):
                    found.add(norm(tok[len(PREFIX):]))
    return found


def present(name, ids):
    """A name is there when its normal form is an identifier, with the prefix removed."""
    # Case, "_" and the prefix are removed by norm(). An ending such as _f32 stays part of the
    # name, so a form with an uncertainty or a float size is compared separately.
    return norm(name) in ids


def bad_reason(reason):
    low = reason.lower().strip(". ")
    return not reason or low in BAD_REASONS or "not written yet" in low


def parse_exceptions(root):
    path = Path(root) / COVERAGE
    if not path.exists():
        return [], [f"{COVERAGE}: file is absent"]
    rows, errors = [], []
    for no, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        line = line.strip()
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if len(cells) < 3 or cells[0].lower() == "language" or set(cells[0]) <= set("-: "):
            continue
        lang, func, reason = cells[0].strip("`"), cells[1].strip("`"), cells[2]
        if lang not in LANGUAGES:
            errors.append(f"{COVERAGE}:{no}: unknown language {lang}")
        elif bad_reason(reason):
            errors.append(f"{COVERAGE}:{no}: {lang} {func}: reason is not valid: {reason!r}")
        else:
            rows.append((lang, func, no))
    return rows, errors


def check_language(root, lang, called, rows):
    """Return (count of functions that are there or excepted, errors)."""
    ids = identifiers(root, lang)
    excepted = {r[1] for r in rows if r[0] == lang}
    have, errors = 0, []
    for n in called:
        if present(n, ids):
            have += 1
            if n in excepted:
                errors.append(f"{lang} {n}: exception is not necessary")
        elif n in excepted:
            have += 1
        else:
            errors.append(f"{lang}: function {n} is absent")
    return have, errors


def check(root, out=sys.stdout):
    names = header_functions(root)
    if not names:
        print("ERROR: no function name found in " + HEADER_DIR, file=out)
        return 1
    called = user_called(names)
    rows, errors = parse_exceptions(root)
    for lang in LANGUAGES:
        if not (Path(root) / lang).is_dir():
            errors.append(f"{lang}: folder is absent")
            continue
        have, errs = check_language(root, lang, called, rows)
        errors += errs
        print(f"{lang}: {have} of {len(called)} functions", file=out)
    errors += [
        f"{COVERAGE}:{no}: exception {lang} {func} names no function"
        for lang, func, no in rows
        if func not in called
    ]
    for e in errors:
        print("ERROR: " + e, file=out)
    return 1 if errors else 0


def copy_part(root, tmp, part):
    src, dst = Path(root) / part, Path(tmp) / part
    dst.parent.mkdir(parents=True, exist_ok=True)
    if src.is_dir():
        shutil.copytree(src, dst, symlinks=True, ignore=shutil.ignore_patterns("node_modules", "target"))
    elif src.exists():
        shutil.copy(src, dst)


def remove_function(folder, victim):
    camel = "".join(w.capitalize() for w in victim.split("_"))
    for p in Path(folder).rglob("*.py"):
        text = p.read_text(encoding="utf-8")
        text = re.sub("(?i)" + re.escape(victim), "gone_" + norm(victim)[:3], text)
        text = re.sub("(?i)" + re.escape(camel), "Gone", text)
        p.write_text(text, encoding="utf-8")


def self_test(root):
    """Copy one folder, remove one function, and expect the check to name it."""
    names = user_called(header_functions(root))
    if not names:
        print("self-test: no function name found")
        return 1
    victim, lang = names[0], "python"
    with tempfile.TemporaryDirectory(prefix="langcheck-") as tmp:
        for part in (HEADER_DIR, COVERAGE, *LANGUAGES):
            copy_part(root, tmp, part)
        remove_function(Path(tmp) / lang, victim)
        sink = io.StringIO()
        code = check(tmp, sink)
    want = f"{lang}: function {victim} is absent"
    if code != 1 or want not in sink.getvalue():
        print("self-test FAILED: the check did not name " + want)
        print(sink.getvalue())
        return 1
    print(f"self-test ok: the check names {lang} {victim}")
    return 0


def main(argv):
    root = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
    if "--root" in argv:
        root = os.path.abspath(argv[argv.index("--root") + 1])
    if "--self-test" in argv:
        return self_test(root)
    return check(root)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
