"""Write the MEX gateway table and the MATLAB wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list]
  (no option)  write matlab/generated/
  --check      regenerate in memory; fail with a diff when a file is changed or stale
  --list       print the bound function names
"""

from __future__ import annotations

import difflib
import re
import sys
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_rounding.h"
OUT = ROOT / "matlab" / "generated"
PREFIX = "rm_rounding_"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
PROTO = re.compile(r"^int32_t (rm_rounding_\w+)\((.*)\);$", re.MULTILINE)

DOCS = {
    "round_decimals": (
        "Round to a number of decimal places.",
        "decimals",
        "decimal places (integer, may be negative)",
    ),
    "round_significant": (
        "Round to a number of significant figures.",
        "figures",
        "significant figures (positive integer)",
    ),
    "round_to_multiple": (
        "Round to a multiple of a step.",
        "step",
        "step, same units as x (positive)",
    ),
    "write_fixed": (
        "Write fixed-point text with trailing zeros.",
        "decimals",
        "places after the point (integer)",
    ),
    "write_scientific": (
        "Write scientific text with an exponent after e.",
        "decimals",
        "places after the point (integer)",
    ),
    "divide_rounded": (
        "Divide two int64 numbers and round the quotient.",
        "b",
        "divisor (nonzero integer)",
    ),
}


def parse() -> list[dict]:
    """Return one record per bound function, in header order."""
    text = HEADER.read_text(encoding="utf-8")
    funcs: dict[str, dict] = {}
    exports = {m.group(1)[len(PREFIX) :] for m in PROTO.finditer(text)}
    for match in PROTO.finditer(text):
        full = match.group(1)[len(PREFIX) :]
<<<<<<< HEAD
        # The MEX gateway accepts scalar ABI arguments, not C slice records.
        if full.endswith("_batch"):
=======
        # The forms of this language come with its own task.
        if any(full.endswith(end) and full[: -len(end)] in exports for end in ("_ratio", "_i64")):
>>>>>>> c238e8f68940f139e6f2438cef090e29d85f3ceb
            continue
        single = full.endswith("_f32")
        name = full[:-4] if single else full
        params = [p.strip() for p in match.group(2).split(",")]
        entry = funcs.setdefault(name, {"name": name, "single": False})
        entry["single"] = entry["single"] or single
        if not single:
            entry["c"] = match.group(1)
            if name.startswith("write_"):
                entry["cls"] = "TEXT"
            elif name.startswith("divide_"):
                entry["cls"] = "DIV"
            else:
                entry["cls"] = "REAL"
            second = params[1]
            if entry["cls"] == "DIV":
                entry["ptype"] = "NONE"
            elif second.startswith("int32_t"):
                entry["ptype"] = "I32"
            elif second.startswith("uint32_t"):
                entry["ptype"] = "U32"
            else:
                entry["ptype"] = "REAL"
    return list(funcs.values())


def cargo_version() -> str:
    """Run the cargo version step."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    found = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    if found is None:
        msg = "gen_mex: no version in Cargo.toml"
        raise SystemExit(msg)
    return found.group(1)


def pcast(ptype: str, ctype: str) -> str:
    """Run the pcast step."""
    if ptype == "I32":
        return "(int32_t)p"
    if ptype == "U32":
        return "(uint32_t)p"
    return f"({ctype})p"


def real_case(i: int, f: dict) -> str:
    """Run the real case step."""
    c, pt = f["c"], f["ptype"]
    lines = [f"    case {i}U:"]
    if f["single"]:
        lines += [
            "        if (single != 0) {",
            "            float r32 = 0.0F;",
            (
                f"            status = {c}_f32((float)x, {pcast(pt, 'float')}, mode, reading, "
                "&r32, info);"
            ),
            "            *out = (double)r32;",
            "        } else {",
            f"            status = {c}(x, {pcast(pt, 'double')}, mode, reading, out, info);",
            "        }",
        ]
    else:
        lines.append(f"        status = {c}(x, {pcast(pt, 'double')}, mode, reading, out, info);")
    lines.append("        break;")
    return "\n".join(lines)


def text_case(i: int, f: dict) -> str:
    """Run the text case step."""
    c = f["c"]
    return "\n".join(
        [
            f"    case {i}U:",
            "        if (single != 0) {",
            (
                f"            status = {c}_f32((float)x, (uint32_t)p, mode, reading, buf, cap, "
                "needed, info);"
            ),
            "        } else {",
            f"            status = {c}(x, (uint32_t)p, mode, reading, buf, cap, needed, info);",
            "        }",
            "        break;",
        ]
    )


def div_case(i: int, f: dict) -> str:
    """Run the div case step."""
    return f"    case {i}U:\n        status = {f['c']}(a, b, mode, out, info);\n        break;"


def table(funcs: list[dict]) -> str:
    """Run the table step."""
    out = [
        "/* Generated by tools/matlab/gen_mex.py. Do not edit. */",
        "#ifndef RICEMATH_ROUNDING_MEX_TABLE_H",
        "#define RICEMATH_ROUNDING_MEX_TABLE_H",
        f'#define RM_MEX_VERSION "{cargo_version()}"',
        "enum { RM_CLS_REAL, RM_CLS_TEXT, RM_CLS_DIV };",
        "enum { RM_P_I32, RM_P_U32, RM_P_REAL, RM_P_NONE };",
        "typedef struct rm_entry {",
        "    const char *name;",
        "    int cls;",
        "    int ptype;",
        "} rm_entry;",
        "static const rm_entry rm_table[] = {",
    ]
    out.extend(f'    {{"{f["name"]}", RM_CLS_{f["cls"]}, RM_P_{f["ptype"]}}},' for f in funcs)
    out += ["};", f"#define RM_COUNT {len(funcs)}U", ""]
    real = [(i, f) for i, f in enumerate(funcs) if f["cls"] == "REAL"]
    text = [(i, f) for i, f in enumerate(funcs) if f["cls"] == "TEXT"]
    div = [(i, f) for i, f in enumerate(funcs) if f["cls"] == "DIV"]
    out += [
        "static int32_t rm_call_real(size_t fn, int single, double x, double p, int32_t mode,",
        "                            int32_t reading, double *out, rm_rounding_detail *info)",
        "{",
        "    int32_t status = 5;",
        "    switch (fn) {",
    ]
    out += list(starmap(real_case, real))
    out += ["    default:", "        break;", "    }", "    return status;", "}", ""]
    out += [
        "static int32_t rm_call_text(size_t fn, int single, double x, double p, int32_t mode,",
        "                            int32_t reading, uint8_t *buf, size_t cap, size_t *needed,",
        "                            rm_rounding_detail *info)",
        "{",
        "    int32_t status = 5;",
        "    switch (fn) {",
    ]
    out += list(starmap(text_case, text))
    out += ["    default:", "        break;", "    }", "    return status;", "}", ""]
    out += [
        "static int32_t rm_call_div(size_t fn, int64_t a, int64_t b, int32_t mode, int64_t *out,",
        "                           rm_rounding_detail *info)",
        "{",
        "    int32_t status = 5;",
        "    switch (fn) {",
    ]
    out += list(starmap(div_case, div))
    out += [
        "    default:",
        "        break;",
        "    }",
        "    return status;",
        "}",
        "",
        "#endif",
        "",
    ]
    return "\n".join(out)


def wrapper(f: dict) -> str:
    """Run the wrapper step."""
    name, cls = f["name"], f["cls"]
    summary, pname, pdoc = DOCS[name]
    if cls == "DIV":
        args, xdoc = "a, b, mode", "a: dividend (integer, converted to int64)"
        call = f"ricemath_rounding_call('{name}', a, b, mode)"
        outdoc = "q: the rounded quotient (int64), shape of the inputs"
    else:
        args, xdoc = (
            f"x, {pname}, mode, reading",
            "x: real array (double or single; single uses the f32 export)",
        )
        call = f"ricemath_rounding_call('{name}', x, {pname}, mode, reading)"
        outdoc = (
            "out: cell array of char (a char row for scalar input), shape of the inputs"
            if cls == "TEXT"
            else "out: rounded array, shape of the input, same class as x"
        )
    res = "q" if cls == "DIV" else "out"
    lines = [
        f"function [{res}, err] = {name}({args})",
        f"% {name.upper()} {summary}",
        f"%   {res} = ricemath.rounding.{name}({args})",
        f"%   [{res}, err] = ricemath.rounding.{name}({args})",
        "%",
        "%   Inputs",
        f"%     {xdoc}",
    ]
    if cls != "DIV":
        lines.append(f"%     {pname}: {pdoc}; a scalar or the size of x")
    else:
        lines.append(f"%     {pname}: {pdoc}")
    lines.extend(
        (
            "%     mode: integer 0 to 6 (0 nearest even, 1 nearest away, 2 nearest toward zero,",
            "%       3 away from zero, 4 toward zero, 5 toward +Inf, 6 toward -Inf)",
        )
    )
    if cls != "DIV":
        lines.append("%     reading: 0 exact binary value, 1 shortest decimal text")
    lines += [
        "%",
        "%   Outputs",
        f"%     {outdoc}",
        "%     err: with two outputs, [] on success, or a struct (status, kind_name, message,",
        "%       argument, reason) for a C status; then the result is [] and nothing is thrown",
        "%",
        "%   Errors",
        (
            "%     ricemath:rounding:input, :length, :overflow, :null, :internal with the C "
            "detail text."
        ),
        "%",
        f"%   {COPYRIGHT}",
        "    if nargout > 1",
        f"        [{res}, err] = {call};",
        "    else",
        f"        {res} = {call};",
        "    end",
        "end",
        "",
    ]
    return "\n".join(lines)


VERSION_M = f"""function v = version()
% VERSION Version text of the ricemath-rounding library.
%   v = ricemath.rounding.version()
%
%   Outputs
%     v: version text of Cargo.toml
%
%   {COPYRIGHT}
    v = ricemath_rounding_call('version');
end
"""

CFG = "enable: false\n"


def render() -> dict[Path, str]:
    """Run the render step."""
    funcs = parse()
    files = {
        OUT / "ricemath_rounding_mex_table.h": table(funcs),
        OUT / "miss_hit.cfg": CFG,
        OUT / "+ricemath" / "+rounding" / "version.m": VERSION_M,
    }
    for f in funcs:
        files[OUT / "+ricemath" / "+rounding" / f"{f['name']}.m"] = wrapper(f)
    return files


def main(argv: list[str]) -> int:
    """Run the main step."""
    if argv == ["--list"]:
        print("\n".join(f["name"] for f in parse()))
        return 0
    files = render()
    if argv == ["--check"]:
        bad = 0
        wrap = OUT / "+ricemath" / "+rounding"
        for path, text in files.items():
            have = path.read_text(encoding="utf-8") if path.exists() else ""
            if have != text:
                bad += 1
                sys.stdout.writelines(
                    difflib.unified_diff(
                        have.splitlines(keepends=True),
                        text.splitlines(keepends=True),
                        f"a/{path.name}",
                        f"b/{path.name}",
                    )
                )
                print(f"changed or stale: {path.relative_to(ROOT)}")
        if wrap.is_dir():
            for path in sorted(wrap.glob("*.m")):
                if path not in files:
                    bad += 1
                    print(f"stale: {path.relative_to(ROOT)}")
        return 1 if bad else 0
    if argv:
        print(__doc__)
        return 2
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
