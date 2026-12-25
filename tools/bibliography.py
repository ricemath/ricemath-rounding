"""Check and write the bibliography of the crate (docs/bibliography/).

Standard library only. `--check` fails with the name and what to write. `--write` makes the
generated files: works.bib, docs/pages/bibliography.md, the `# References` part of each
function's rustdoc, a Sources line in docs/pages/functions.md and one README line.
Use `--root DIR` to run on another tree (the tests do this).
"""

import argparse
import re
import sys
import tomllib
from itertools import starmap
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
README_START, README_END = "<!-- bibliography:start -->", "<!-- bibliography:end -->"


def public_functions(root: Path) -> set[str]:
    """Return the names of the public functions in src/: `name` or `Type::method`."""
    names: set[str] = set()
    for path in sorted((root / "src").glob("*.rs")):
        owner = None
        for line in path.read_text().split("\n"):
            impl = re.match(r"impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*\{", line)
            if impl:
                owner = impl.group(1)
            elif line.startswith("}"):
                owner = None
            top = re.match(r"pub (?:const )?fn (\w+)", line)
            inner = re.match(r"    pub (?:const )?fn (\w+)", line)
            if top:
                names.add(top.group(1))
            elif inner and owner:
                names.add(f"{owner}::{inner.group(1)}")
    return names


def public_types(root: Path) -> set[str]:
    """Return the names of the public types in src/."""
    found: set[str] = set()
    for path in sorted((root / "src").glob("*.rs")):
        found.update(re.findall(r"^pub (?:enum|struct|trait) (\w+)", path.read_text(), re.MULTILINE))
    return found


def read_lines(path: Path) -> list[str]:
    """Return the lines of a text file that are not empty and not comments."""
    if not path.exists():
        return []
    return [x for x in path.read_text().split("\n") if x.strip() and not x.startswith("#")]


def load(root: Path) -> tuple[dict, dict, dict[str, str], list[str]]:
    """Load works, functions, the gap list and the first gaps."""
    base = root / "docs" / "bibliography"
    works = tomllib.loads((base / "works.toml").read_text())
    funcs = tomllib.loads((base / "functions.toml").read_text())
    gaps = {}
    for line in read_lines(root / "docs" / "missing-citations.txt"):
        name, _, reason = line.partition("\t")
        gaps[name] = reason.strip()
    return works, funcs, gaps, read_lines(base / "first-gaps.txt")


def has_heading(root: Path, method: str) -> bool:
    """Return True when `docs/methods/<module>.md#<heading>` names a heading that exists."""
    file, _, heading = method.partition("#")
    path = root / file
    if not heading or not path.is_file():
        return False
    return any(re.fullmatch(rf"#+ {re.escape(heading)}", x) for x in path.read_text().split("\n"))


def is_complete(name: str, funcs: dict, root: Path, seen: tuple = ()) -> bool:
    """Return True when the entry meets the rule of completeness."""
    entry = funcs.get(name)
    if entry is None and name.split("::")[0] + "::*" in funcs:
        return is_complete(name.split("::")[0] + "::*", funcs, root, seen)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return is_complete(entry.get("of", ""), funcs, root, (*seen, name))
    if not has_heading(root, entry.get("method", "")):
        return False
    if kind in ("definition", "derived"):
        return True
    return any(
        r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
        for r in entry.get("refs", [])
    )


def check_entry(name: str, entry: dict, works: dict, root: Path, errors: list[str]) -> None:
    """Add the errors of one function entry."""
    kind = entry.get("kind")
    if kind not in KINDS:
        errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if kind == "same-as":
        if not entry.get("of"):
            errors.append(f"{name}: a same-as entry needs `of` = the plain function")
        if entry.get("refs"):
            errors.append(f"{name}: a same-as entry has no refs")
        return
    if not has_heading(root, entry.get("method", "")):
        errors.append(f"{name}: write `method` = docs/methods/<module>.md#<heading> with that heading")
    for ref in entry.get("refs", []):
        check_ref(name, ref, works, errors)


def check_ref(name: str, ref: dict, works: dict, errors: list[str]) -> None:
    """Add the errors of one ref."""
    work, read = ref.get("work"), ref.get("read")
    if work not in works:
        errors.append(f"{name}: ref names work {work!r}; add it to works.toml")
    if read not in READS:
        errors.append(f"{name}: read of {work!r} must be direct, via or none")
    if ref.get("role") not in ROLES:
        errors.append(f"{name}: role of {work!r} must be one of {sorted(ROLES)}")
    if read == "via" and ref.get("via") not in works:
        errors.append(f"{name}: a via ref to {work!r} needs `via` = the key of the work read")
    if read in ("direct", "via") and ref.get("locator") in (None, "", "missing"):
        errors.append(f"{name}: a {read} ref to {work!r} needs a locator (page, section)")


def check_specs(root: Path, works: dict, funcs: dict, errors: list[str]) -> None:
    """A spec citation with `work:` names a work, and its read says no more than the register."""
    strongest: dict[str, str] = {}
    order = {"none": 0, "via": 1, "direct": 2}
    for entry in funcs.values():
        for ref in entry.get("refs", []):
            work = ref.get("work")
            if order.get(ref.get("read", "none"), 0) >= order.get(strongest.get(work, "none"), 0):
                strongest[work] = ref.get("read", "none")
    for path in sorted((root / "spec").glob("*.yaml")):
        text = path.read_text()
        for work, read in re.findall(r"work: (\S+)\n(?:.*\n)*?\s+read: (\w+)", text):
            if work not in works:
                errors.append(f"{path.name}: citation names work {work!r}; add it to works.toml")
            elif order.get(read, 0) > order.get(strongest.get(work, "none"), 0):
                errors.append(f"{path.name}: read of {work!r} says more than the register")


def authors_text(work: dict) -> str:
    """Return the authors as one text."""
    return ", ".join(work.get("authors", []))


def read_words(reads: list[tuple[str, str]]) -> str:
    """Say in plain words how far a work was read."""
    states = {r for r, _ in reads}
    if "direct" in states:
        return "read directly"
    if "via" in states:
        return "read through " + ", ".join(sorted({v for r, v in reads if r == "via"}))
    return "not read: nobody read this work"


def bibtex(key: str, work: dict) -> str:
    """Return one BibTeX entry."""
    kind = {"paper": "article", "book": "book", "report": "techreport"}.get(work["kind"], "misc")
    lines = [f"@{kind}{{{key},", f"  author = {{{' and '.join(work.get('authors', []))}}},",
             f"  title = {{{work['title']}}},", f"  year = {{{work['year']}}},"]
    for field in ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url"):
        if field in work:
            name = {"container": "journal" if kind == "article" else "howpublished"}.get(field, field)
            lines.append(f"  {name} = {{{work[field]}}},")
    return "\n".join(lines) + "\n}\n"


def uses(funcs: dict) -> dict[str, list[tuple[str, str, str]]]:
    """Map a work key to (function, read, via) for each ref."""
    result: dict[str, list[tuple[str, str, str]]] = {}
    for name, entry in funcs.items():
        for ref in entry.get("refs", []):
            result.setdefault(ref["work"], []).append((name, ref.get("read", "none"), ref.get("via", "")))
    return result


def sources_text(entry: dict, works: dict) -> str:
    """Return the short Sources text of one function."""
    refs = entry.get("refs", [])
    if not refs:
        return "none: " + (f"same as `{entry['of']}`" if entry.get("kind") == "same-as" else "the code is the reference")
    parts = []
    for ref in refs:
        work = works.get(ref["work"], {})
        loc = "" if ref.get("locator") == "missing" else f", {ref.get('locator')}"
        state = "not read" if ref.get("read") == "none" else f"read {ref.get('read')}"
        parts.append(f"{work.get('title', ref['work'])}{loc} ({state})")
    return "; ".join(parts)


def rustdoc_block(name: str, entry: dict, works: dict, gap: str | None) -> list[str]:
    """Return the `# References` lines for one function."""
    lines = ["/// # References", f"/// Method: `{entry.get('method', 'none')}`.",
             f"/// Sources: {sources_text(entry, works)}."]
    if gap is not None:
        lines.append("/// Status: in the gap list: the source is not read, so the method is not yet backed.")
    return lines


def patch_doc(text: str, name: str, block: list[str]) -> str:
    """Put the References block in the doc comment of function `name`."""
    short = name.split("::")[-1]
    lines = text.split("\n")
    idx = next((i for i, x in enumerate(lines) if re.match(rf"\s*pub (?:const )?fn {short}\b", x)), None)
    if idx is None:
        return text
    start = idx
    while start > 0 and re.match(r"\s*(///|#\[)", lines[start - 1]):
        start -= 1
    indent = lines[idx][: len(lines[idx]) - len(lines[idx].lstrip())]
    doc = [x for x in lines[start:idx] if x.lstrip().startswith("///")]
    attrs = [x for x in lines[start:idx] if not x.lstrip().startswith("///")]
    if not doc:
        return text
    out, skip = [], False
    for x in doc:
        if x.strip() == "/// # References":
            skip = True
            continue
        if skip and x.strip().startswith("/// # "):
            skip = False
        if not skip:
            out.append(x)
    ref = [indent + x for x in block]
    pos = next((i for i, x in enumerate(out) if x.strip() == "/// # Examples"), None)
    if pos is None:
        while out and out[-1].strip() == "///":
            out.pop()
        out += [indent + "///", *ref]
    else:
        out[pos:pos] = [*ref, indent + "///"]
    lines[start:idx] = out + attrs
    return "\n".join(lines)


def render(root: Path, works: dict, funcs: dict, gaps: dict[str, str]) -> dict[Path, str]:
    """Return the text that each generated file must have."""
    files: dict[Path, str] = {}
    files[root / "docs/bibliography/works.bib"] = "\n".join(starmap(bibtex, works.items()))
    by_work = uses(funcs)
    page = ["# Bibliography", "", "Generated by `tools/bibliography.py --write`. Do not edit.", ""]
    for key, work in works.items():
        page += [f"## {key}", "", f"{authors_text(work)} ({work['year']}). {work['title']}."
                 + (f" <{work['url']}>" if "url" in work else ""), ""]
        use = by_work.get(key, [])
        page += [f"- Read state: {read_words([(r, v) for _, r, v in use])}.",
                 "- Functions: " + (", ".join(f"`{n}`" for n, _, _ in use) or "none"), ""]
    files[root / "docs/pages/bibliography.md"] = "\n".join(page)
    for path in sorted((root / "src").glob("*.rs")):
        text = path.read_text()
        for name, entry in funcs.items():
            if not name.endswith("*"):
                text = patch_doc(text, name, rustdoc_block(name, entry, works, gaps.get(name)))
        files[path] = text
    page_path = root / "docs/pages/functions.md"
    if page_path.exists():
        text = page_path.read_text()
        for name, entry in funcs.items():
            text = re.sub(rf"(### {re.escape(name)}\n\n)(?:\*\*Sources:\*\*[^\n]*\n\n)?",
                          lambda m, e=entry: f"{m.group(1)}**Sources:** {sources_text(e, works)}.\n\n", text)
        files[page_path] = text
    readme = root / "README.md"
    if readme.exists() and README_START in readme.read_text():
        done = sum(1 for n in funcs if is_complete(n, funcs, root))
        line = (f"Sources: {done} of {len(funcs)} documented functions have a complete source and "
                f"method; {len(gaps)} are in the gap list. See [the bibliography](docs/pages/bibliography.md).")
        text = re.sub(re.escape(README_START) + ".*?" + re.escape(README_END),
                      lambda _: f"{README_START}\n{line}\n{README_END}", readme.read_text(), flags=re.DOTALL)
        files[readme] = text
    return files


def check_gaps(gaps: dict, first: list[str], public: set[str], funcs: dict, root: Path, errors: list[str]) -> None:
    """Add the errors of the gap list."""
    for name, reason in gaps.items():
        if name not in public and f"{name.split('::')[0]}::*" not in funcs and name not in funcs:
            errors.append(f"{name}: in the gap list but not in src/")
        if name in funcs and is_complete(name, funcs, root):
            errors.append(f"{name}: complete, so remove it from docs/missing-citations.txt")
        if name not in first:
            errors.append(f"{name}: not in first-gaps.txt; a new gap is not allowed. Close it or add its source")
        if not reason:
            errors.append(f"{name}: write a reason after the TAB in missing-citations.txt")


def check_names(funcs: dict, gaps: dict, public: set[str], types: set[str], works: dict, root: Path, errors: list[str]) -> None:
    """Add the errors of the entries and of the public names without entry."""
    for name, entry in funcs.items():
        if name.endswith("::*"):
            if name[:-3] not in types:
                errors.append(f"{name}: no public type of that name in src/")
        elif name not in public:
            errors.append(f"{name}: not a public function in src/; remove the entry")
        check_entry(name, entry, works, root, errors)
    for name in sorted(public):
        if name not in funcs and f"{name.split('::')[0]}::*" not in funcs and name not in gaps:
            errors.append(f"{name}: no entry. Add it to functions.toml, or to docs/missing-citations.txt")


def check(root: Path) -> list[str]:
    """Return the list of errors."""
    works, funcs, gaps, first = load(root)
    errors: list[str] = []
    public, types = public_functions(root), public_types(root)
    check_names(funcs, gaps, public, types, works, root, errors)
    check_gaps(gaps, first, public, funcs, root, errors)
    for name in funcs:
        if name not in gaps and not is_complete(name, funcs, root):
            errors.append(f"{name}: not complete; add it to docs/missing-citations.txt with a reason, or finish it")
    check_specs(root, works, funcs, errors)
    if not errors:
        for path, text in render(root, works, funcs, gaps).items():
            if not path.exists() or path.read_text() != text:
                errors.append(f"{path.relative_to(root)}: differs from the generator; run tools/bibliography.py --write")
    return errors


def main() -> int:
    """Run the command."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    args = parser.parse_args()
    root = Path(args.root)
    if args.write:
        works, funcs, gaps, _ = load(root)
        for path, text in render(root, works, funcs, gaps).items():
            if not path.exists() or path.read_text() != text:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text)
        return 0
    errors = check(root)
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
