#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders (go and perl).
# The linters are false programs in a small PATH of their own: the test needs no real tool.
# Cases: a clean branch names no language; a new file lints only its language;
# a finding exits 1 and names the language; a missing tool fails.
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
if [ ! -f "$ROOT/tools/lint.sh" ]; then
    echo "lint_script: the folder tools/ is not here (unpacked crate): test passes"
    exit 0
fi
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
mkdir -p "$T/repo/tools" "$T/repo/go" "$T/repo/perl/lib" "$T/bin" "$T/home"
cp "$ROOT/tools/lint.sh" "$T/repo/tools/lint.sh"
for name in gofmt go perlcritic podchecker; do
    printf '#!/bin/sh\nexit 0\n' >"$T/bin/$name"
done
printf '#!/bin/sh\n[ -e "$FAKE_FINDING" ] && { echo "false finding"; exit 1; }\nexit 0\n' >"$T/bin/golangci-lint"
for name in gofmt go perlcritic podchecker golangci-lint; do chmod +x "$T/bin/$name"; done
for tool in sh git dirname mktemp rm cat cut sort grep touch tee printf test; do
    path=$(command -v "$tool" || true)
    case $path in /*) ln -s "$path" "$T/bin/$tool" ;; esac
done
cd "$T/repo"
git init -q
echo x >go/a.go
echo x >perl/lib/A.pm
git add -A
git -c user.name=t -c user.email=t@t commit -q -m start
git update-ref refs/remotes/origin/main HEAD

run() { HOME="$T/home" PATH="$T/bin" FAKE_FINDING="${FAKE_FINDING:-$T/none}" sh tools/lint.sh "$@"; }
fail() { echo "lint_script: FAILED: $*"; exit 1; }

out=$(run) || fail "clean branch must pass"
case $out in *"is done"*) fail "clean branch named a language: $out" ;; esac

echo y >go/new.go
out=$(run) || fail "a new go file must pass"
case $out in *"lint: go is done"*) ;; *) fail "go not linted: $out" ;; esac
case $out in *perl*) fail "perl linted by a go change: $out" ;; esac
rm go/new.go

touch "$T/finding"
code=0
out=$(FAKE_FINDING="$T/finding" run go) || code=$?
[ "$code" -eq 1 ] || fail "a finding must exit 1, got $code"
case $out in *"lint: go has findings"*) ;; *) fail "the finding does not name go: $out" ;; esac

rm "$T/bin/golangci-lint"
code=0
out=$(run go) || code=$?
[ "$code" -eq 1 ] || fail "a missing tool must exit 1, got $code"
case $out in *"golangci-lint is not installed"*) ;; *) fail "the missing tool is not named: $out" ;; esac
echo "lint_script: all cases pass"
