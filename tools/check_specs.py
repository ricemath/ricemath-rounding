"""Check that spec/*.yaml covers every public function of the crate.

Standard library only; run with `python3 -I tools/check_specs.py`. A spec uses a small subset of
YAML: `key: value`, `key: |` blocks, lists of scalars and lists of maps with two-space indents.
Exit 1 when a public function is in no spec, a spec names a function that does not exist, a key
is missing, or a `test` file does not exist.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
KEYS = (
    "name", "module", "status", "functions", "signatures", "summary", "fixture",
    "formula", "range_note", "citations", "validation", "types",
)  # fmt: skip


class SpecError(Exception):
    """A spec file does not follow the subset."""


def scalar(text: str) -> str:
    """Return a plain or double-quoted scalar without its quotes."""
    text = text.strip()
    if len(text) >= 2 and text[0] == text[-1] == '"':
        return text[1:-1]
    return text


def parse(text: str) -> dict:
    """Parse the YAML subset of a spec file into a dictionary."""
    lines = text.split("\n")
    data: dict = {}
    i = 0
    while i < len(lines):
        line = lines[i]
        i += 1
        if not line.strip() or line.startswith("#"):
            continue
        match = re.fullmatch(r"([a-z_]+):(?: (.*))?", line)
        if not match:
            message = f"bad line: {line!r}"
            raise SpecError(message)
        key, rest = match.group(1), match.group(2)
        if rest == "|":
            block = []
            while i < len(lines) and (lines[i].startswith("  ") or not lines[i].strip()):
                block.append(lines[i][2:])
                i += 1
            data[key] = "\n".join(block).strip("\n")
        elif rest:
            data[key] = scalar(rest)
        else:
            body = []
            while i < len(lines) and lines[i].startswith("  "):
                body.append(lines[i][2:])
                i += 1
            data[key] = parse_body(body)
    return data


def parse_body(body: list[str]) -> list | dict | str:
    """Parse an indented list of scalars, a list of maps, or a map."""
    if body and body[0].startswith("- "):
        items: list = []
        for line in body:
            if line.startswith("- "):
                head = line[2:]
                if re.match(r"[a-z_]+: ", head):
                    items.append(parse(head))
                else:
                    items.append(scalar(head))
            elif isinstance(items[-1], dict):
                items[-1].update(parse(line.strip()))
        return items
    if len(body) == 1 and ":" not in body[0]:
        return scalar(body[0])
    return parse("\n".join(body))


def public_functions() -> set[str]:
    """Return names of `pub fn` in src/ that lib.rs re-exports."""
    exported: set[str] = set()
    for use in re.findall(r"pub use [a-z_]+::\{?([^;]*?)\}?;", (ROOT / "src/lib.rs").read_text()):
        exported.update(n.strip() for n in use.split(","))
    found: set[str] = set()
    # Generated forms inherit the plain function specification.
    for path in sorted((ROOT / "src").glob("*.rs")):
        found.update(re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE))
    return found & exported


def all_functions() -> set[str]:
    """Return every function name defined in src/."""
    names: set[str] = set()
    for path in (ROOT / "src").glob("*.rs"):
        names.update(re.findall(r"\bfn (\w+)", path.read_text(encoding="utf-8")))
    return names


def main() -> int:
    """Run all checks and print each fault."""
    faults: list[str] = []
    covered: set[str] = set()
    defined = all_functions()
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        name = path.relative_to(ROOT).as_posix()
        try:
            spec = parse(path.read_text(encoding="utf-8"))
        except SpecError as error:
            faults.append(f"{name}: {error}")
            continue
        faults.extend(f"{name}: key {k} is missing" for k in KEYS if k not in spec)
        functions = spec.get("functions", [])
        for function in functions if isinstance(functions, list) else [functions]:
            covered.add(function)
            if function not in defined:
                faults.append(f"{name}: function {function} does not exist")
        for item in spec.get("validation", []):
            test = item.get("test", "") if isinstance(item, dict) else ""
            if not test or not (ROOT / test).is_file():
                faults.append(f"{name}: test file {test!r} does not exist")
    faults.extend(
        f"public function {fn} is in no spec" for fn in sorted(public_functions() - covered)
    )
    for fault in faults:
        print(f"check_specs: {fault}")
    if not faults:
        print("check_specs: ok")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
