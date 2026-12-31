#!/usr/bin/env python3
"""Reject user pages that say a package is absent from a registry."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE_DIRS = (
    "docs",
    "ada",
    "csharp",
    "vb",
    "java",
    "kotlin",
    "perl",
    "wasm",
    "python",
    "python-pure",
    "excel",
    "go",
    "php",
    "matlab",
    "r",
    "swift",
    "fortran",
    "cobol",
    "excel-xll",
)
REGISTRY = r"(?:nuget(?:\.org)?|maven central|npm|cpan|pypi|crates\.io)"
ABSENCE = re.compile(
    rf"\bnot\s+(?:yet\s+)?(?:on|in)\s+{REGISTRY}\b|"
    rf"\bnot\s+(?:yet\s+)?published\b.{0,80}\b{REGISTRY}\b|"
    rf"\b{REGISTRY}\b.{0,80}\bnot\s+(?:yet\s+)?published\b",
    re.IGNORECASE | re.DOTALL,
)


def page_paths() -> list[Path]:
    """Return Markdown user pages checked for registry claims."""
    paths = [ROOT / "README.md"]
    for folder in PAGE_DIRS:
        base = ROOT / folder
        if base.is_dir():
            paths.extend(path for path in base.rglob("*.md") if "node_modules" not in path.parts)
    return sorted(set(paths))


def violations(text: str, name: str) -> list[str]:
    """Return page name when text claims package is absent from registry."""
    return [name] if ABSENCE.search(text) else []


def main() -> int:
    """Check user pages, or run focused negative self-test."""
    if sys.argv[1:] == ["--self-test"]:
        bad = "The package is not on NuGet yet."
        found = violations(bad, "sample/README.md")
        if found != ["sample/README.md"]:
            print("self-test failed: missing page name", file=sys.stderr)
            return 1
        print("registry page check self-test passed")
        return 0
    failed = False
    for path in page_paths():
        matches = violations(path.read_text(encoding="utf-8"), path.relative_to(ROOT).as_posix())
        for name in matches:
            print(f"{name}: page says package is absent from a registry")
            failed = True
    if failed:
        return 1
    print("registry page check passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
