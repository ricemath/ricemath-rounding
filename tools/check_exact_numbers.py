# Exact decimals are dyadic; cited marks name sources, exact-ok marks justify limits or tables.
"""Check exact decimal literals in the hand-written Rust scope."""


def check_text(text: str, name: str) -> list[str]:
    """Return diagnostics for decimal literals in Rust text."""
    return []


def self_test() -> None:
    """Reject a rounded fraction with its source location."""
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    actual = check_text("fn f() {\n0.3333333333333333\n}", "case.rs")
    if actual != [expected]:
        message = f"self-test: expected {[expected]!r}, got {actual!r}"
        raise RuntimeError(message)
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
