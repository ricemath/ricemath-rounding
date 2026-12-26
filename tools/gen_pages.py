"""Write the language line and the footer of each user page. Run: python3 -I tools/gen_pages.py"""

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
B = "https://github.com/ricemath/ricemath-rounding/blob/main/"
MARK = "<!-- user-page -->"
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    f"Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({B}LICENSE-MIT) "
    f"or the [Apache Licence 2.0]({B}LICENSE-APACHE), at your option.\n\n"
    f"{MARK}\n"
)
# name, folder, page, anchor
LANGS = (
    ("Rust", ".", "README.md", "rust"),
    ("Go", "go", "go/README.md", "go"),
    ("Python", "python", "python/README.md", "python"),
    ("JavaScript and TypeScript", "wasm", "wasm/js/README.md", "js"),
    ("C", "capi", "docs/c-api.md", "c"),
    ("R", "r", "r/README.md", "r"),
    ("Perl", "perl", "docs/perl.md", "perl"),
    ("Java", "java", "java/README.md", "java"),
    ("Ada", "ada", "docs/ada.md", "ada"),
    ("Kotlin", "kotlin", "kotlin/README.md", "kotlin"),
    ("Fortran", "fortran", "fortran/README.md", "fortran"),
    ("COBOL", "cobol", "cobol/README.md", "cobol"),
    ("MATLAB and Octave", "matlab", "docs/matlab.md", "matlab"),
    ("C# and .NET", "csharp", "csharp/README.md", "csharp"),
    ("Excel", "excel", "excel/README.md", "excel"),
    ("PHP", "php", "php/README.md", "php"),
    ("Swift", "swift", "swift/README.md", "swift"),
    ("Visual Basic", "vb", "vb/README.md", "vb"),
)
PAGES = (
    "README.md", "docs/pages/functions.md", "docs/pages/under-construction.md",
    "docs/c-api.md", "docs/ada.md", "docs/perl.md", "docs/matlab.md", "docs/excel.md",
    "docs/excel-xll.md", "go/README.md", "python/README.md", "wasm/js/README.md",
    "r/README.md", "java/README.md", "csharp/README.md", "fortran/README.md", "cobol/README.md",
)
TAIL = re.compile(r"^(---|<!-- user-page -->|\[?https://justanyone\.com.*|Copyright \(c\).*|)$")


def language_line() -> str:
    """Return the one-line list of languages."""
    parts = []
    for name, folder, page, anchor in LANGS:
        if (ROOT / folder).is_dir() and (ROOT / page).is_file():
            parts.append(f"[{name}]({B}{page})")
        else:
            parts.append(f"[{name} (under construction)]({B}docs/pages/under-construction.md#{anchor})")
    return "**Languages:** " + " | ".join(parts)


def under_construction() -> str:
    """Return the text of the page for the languages with no folder."""
    out = ["# Under construction", ""]
    what = {
        "kotlin": "It will call the C library from Kotlin.",
        "php": "It will call the C library from PHP.",
        "swift": "It will call the C library from Swift.",
        "vb": "It will let Visual Basic code call the rounding functions.",
    }
    use = {
        "kotlin": "Use the [Java page](java/README.md) now: Kotlin can call Java.",
        "php": "Use the [C page](docs/c-api.md) now.",
        "swift": "Use the [C page](docs/c-api.md) now.",
        "vb": "Use the [C# page](csharp/README.md) now: Visual Basic can call .NET.",
    }
    for name, folder, page, anchor in LANGS:
        if not (ROOT / folder).is_dir() or not (ROOT / page).is_file():
            out += [f'<a id="{anchor}"></a>', "", f"## {name}", "",
                    f"Under construction. {what[anchor]} {use[anchor].replace('](', '](' + B)}", ""]
    return "\n".join(out)


def fix(name: str, body: str) -> str:
    """Return the page with a new language line and footer."""
    lines = body.rstrip("\n").split("\n")
    while lines and TAIL.match(lines[-1]):
        lines.pop()
    lines = [ln for ln in lines if not re.match(r"^\*{0,2}Languages:\*{0,2} ", ln)]
    first = lines.index(next(ln for ln in lines if ln.startswith("# ")))
    lines[first + 1:first + 1] = ["", language_line()]
    return "\n".join(lines).rstrip("\n") + "\n\n" + FOOTER


def main() -> None:
    """Rewrite each page."""
    (ROOT / "docs/pages/under-construction.md").write_text(
        under_construction(), encoding="utf-8")
    for name in PAGES:
        path = ROOT / name
        if path.is_file():
            path.write_text(fix(name, path.read_text(encoding="utf-8")), encoding="utf-8")


main()
