"""Check that every workflow file is valid YAML with a `jobs` mapping.

Usage: check_workflow_yaml.py DIR | --self-test
PyYAML reads the key `on` as True; that is accepted.
"""

import sys
from pathlib import Path

import yaml


def check_text(text: str) -> list[tuple[int, str]]:
    """Return a list of (line, reason) problems for one workflow text."""
    try:
        data = yaml.safe_load(text)
    except yaml.YAMLError as err:
        mark = getattr(err, "problem_mark", None)
        line = mark.line + 1 if mark else 0
        problem = getattr(err, "problem", None) or str(err)
        return [(line, problem)]
    if not isinstance(data, dict) or not isinstance(data.get("jobs"), dict):
        return [(1, "no `jobs` mapping")]
    return []


def self_test() -> int:
    """Prove on texts in memory that a column 1 program line is refused."""
    head = "on: push\njobs:\n  a:\n    runs-on: x\n    steps:\n      - run: |\n"
    tail = "      - run: echo done\n"
    prog = ["import sys", "try:", "    pass", "except OSError as e:", "    print(e)"]
    bad = head + '          python -c "' + "\n".join(prog) + '"\n' + tail
    good = head + '          python -c "' + "\n          ".join(prog) + '"\n' + tail
    bad_result = check_text(bad)
    if not bad_result:
        print("self-test: column 1 program line was not refused")
        return 1
    if check_text(good):
        print("self-test: indented form was refused", check_text(good))
        return 1
    print("self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check every workflow file of a folder."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_workflow_yaml.py DIR | --self-test", file=sys.stderr)
        return 2
    failed = False
    files = sorted(p for p in Path(argv[0]).iterdir() if p.suffix in (".yml", ".yaml"))
    for path in files:
        for line, reason in check_text(path.read_text(encoding="utf-8")):
            print(f"{path}:{line}: {reason}")
            failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
