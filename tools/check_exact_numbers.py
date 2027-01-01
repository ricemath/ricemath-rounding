# Exact numbers use fractions; dyadic decimals pass; cited: source; exact-ok: limit or table.
# Add -begin and -end for a cited region or an exact-ok constant table.
"""Check exact decimal literals in the hand-written Rust scope."""

import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
IGNORED = re.compile(
    r'//[^\n]*|/\*|(?:br|cr|r)(?P<hashes>\#*)"|(?:b|c)?"(?:\\[\s\S]|[^"\\])*"'
    r"|(?:b)?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])'"
)
NUMBER = re.compile(
    r"[A-Za-z_][A-Za-z_0-9]*|0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[iu][0-9]+)?"
    r"|[0-9][0-9_]*(?:\.[0-9][0-9_]*|\.(?![.\w]))?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))?"
)
TEST_BOUNDARY = re.compile(r"(?m)^[ \t]*#\[cfg\(test\)\][ \t]*$")
MARK = re.compile(r"^(cited|exact-ok)(-begin)?:\s*(.*)$")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    for match in re.finditer(r"/\*|\*/", text[start:]):
        depth += 1 if match[0] == "/*" else -1
        if depth == 0:
            return start + match.end()
    return len(text)


def ignored_end(text: str, match: re.Match[str]) -> int:
    """Find the full end of a comment or quoted literal."""
    if match[0] == "/*":
        return block_end(text, match.end())
    hashes = match["hashes"]
    if hashes is not None:
        closing = '"' + hashes
        end = text.find(closing, match.end())
        return len(text) if end < 0 else end + len(closing)
    return match.end()


def code_and_comments(text: str) -> tuple[str, dict[int, str]]:
    """Mask non-code with spaces and retain real line comments by line number."""
    code = list(text)
    comments: dict[int, str] = {}
    cursor = 0
    while match := IGNORED.search(text, cursor):
        end = ignored_end(text, match)
        if match[0].startswith("//"):
            comments[text.count("\n", 0, match.start()) + 1] = match[0][2:].strip()
        code[match.start():end] = re.sub(r"[^\n]", " ", text[match.start():end])
        cursor = end
    return "".join(code), comments


def marked_lines(
    comments: dict[int, str], line_count: int,
) -> tuple[set[int], list[tuple[int, str]]]:
    """Collect marked lines and reject marks whose source or reason is empty."""
    active: set[str] = set()
    allowed: set[int] = set()
    errors: list[tuple[int, str]] = []
    for line in range(1, line_count + 1):
        comment = comments.get(line, "")
        if comment in {"cited-end", "exact-ok-end"}:
            active.discard(comment.removesuffix("-end"))
        match = MARK.fullmatch(comment)
        if match:
            if not match[3]:
                errors.append((line, "mark needs a source or reason after the colon"))
            elif match[2]:
                active.add(match[1])
            else:
                allowed.add(line)
        if active:
            allowed.add(line)
    return allowed, errors


def decimal_value(token: str) -> Fraction | None:
    """Return the exact decimal value of a float token, or None for other tokens."""
    if not token[0].isdigit() or token.startswith(("0x", "0o", "0b")):
        return None
    normalized = token.replace("_", "")
    if normalized.endswith(("f32", "f64")):
        normalized = normalized[:-3]
    elif not any(char in normalized for char in ".eE"):
        return None
    return Fraction(normalized)


def literal_errors(code: str, allowed: set[int]) -> list[tuple[int, str]]:
    """Find non-dyadic decimal values outside marked lines."""
    errors: list[tuple[int, str]] = []
    for match in NUMBER.finditer(code):
        prefix = code[:match.start()].rstrip()
        if prefix.endswith(".") and not prefix.endswith(".."):
            continue
        value = decimal_value(match[0])
        line = code.count("\n", 0, match.start()) + 1
        if value is not None and value.denominator.bit_count() != 1 and line not in allowed:
            errors.append((line, f"literal {match[0]} is not exact; use a fraction or mark"))
    return errors


def check_text(text: str, name: str) -> list[str]:
    """Return diagnostics for decimal literals and marks in Rust production code."""
    code, comments = code_and_comments(text)
    boundary = TEST_BOUNDARY.search(code)
    if boundary:
        code = code[:boundary.start()]
        limit = code.count("\n") + 1
        comments = {line: comment for line, comment in comments.items() if line < limit}
    allowed, errors = marked_lines(comments, code.count("\n") + 1)
    errors.extend(literal_errors(code, allowed))
    return [f"{name}:{line}: {message}" for line, message in sorted(errors)]


def passing_cases() -> tuple[str, ...]:
    """List every required passing form and lexical edge cases."""
    return (
        "1.0 / 3.0",
        "// cited-begin: source\n0.1\n0.2",
        "// exact-ok-begin: formula pi\n3.1415926535897932",
        "pair . 0 + pair . 1.0",
        '"continued \\\n0.1"',
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.2 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'1'; '\\x31'; '\\u{31}'; b'1'; '" + '"' + "'; 2.",
        'br##"0.1 // cited:"##; c"0.1"; "escaped \\" 0.1"',
        '/* #[cfg(test)] */ 0.5; r"#[cfg(test)]"',
        "// cited-begin: source\n// exact-ok-begin: table\n// cited-end\n0.1\n// exact-ok-end",
    )


def failing_cases() -> tuple[tuple[str, int, str], ...]:
    """List rejected literals with their expected line and original token."""
    literals = (
        "0.3333333333333333", "0.1_f64", "0.1f32", "1e-7", "2.5e-3",
        "3.1_41", "1_000.1", "1.1e0",
    )
    return (
        *((f"fn f() {{\n{literal}\n}}", 2, literal) for literal in literals),
        ("// cited-begin: source\n0.5\n// cited-end\n0.1", 4, "0.1"),
        ("0.1; // note: cited: x", 1, "0.1"),
        ("// exact-ok-begin: table\n0.1\n// exact-ok-end\n0.2", 4, "0.2"),
        ('let s = "// cited: source"; 0.1;', 1, "0.1"),
        ("/* // cited-begin: source */ 0.1", 1, "0.1"),
        ("1..2; 0.1", 1, "0.1"),
        ("1..0.1", 1, "0.1"),
    )


def self_test() -> None:
    """Test all specified forms, diagnostic locations and malformed marks in memory."""
    for text in passing_cases():
        assert not check_text(text, "case.rs"), text
    for text, line, literal in failing_cases():
        expected = f"case.rs:{line}: literal {literal} is not exact; use a fraction or mark"
        assert check_text(text, "case.rs") == [expected], text
    for mark in ("cited:", "exact-ok:", "cited-begin:", "exact-ok-begin:"):
        text = f"0.1; // {mark}" if "begin" not in mark else f"// {mark}"
        assert any("mark needs" in error for error in check_text(text, "case.rs")), text
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check every named file, and reject missing or non-file scope entries."""
    errors: list[str] = []
    scope = root / "tools/exact_scope.txt"
    for name in scope.read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = root / name
        if not path.is_file():
            errors.append(f"{name}: scope path is not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the self-test or check the scope relative to the repository root."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
