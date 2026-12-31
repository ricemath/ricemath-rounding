#!/usr/bin/env bash
# Prove the source package outside the repository: empty CARGO_HOME, no network, pip install, replay.
# Usage: tools/python/sdist_install_check.sh [SDIST_FILE]   (without a file it builds one)
set -euo pipefail
repo=$(cd "$(dirname "$0")/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [ $# -ge 1 ]; then
  sdist=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
else
  sdist=$(bash "$repo/tools/python/build_sdist.sh" "$work/dist")
  # A second run of the build gives the same archive: sorted names, fixed time, no gzip name.
  again=$(bash "$repo/tools/python/build_sdist.sh" "$work/dist-again")
  cmp "$sdist" "$again" || { echo "error: a second run gives another archive" >&2; exit 1; }
fi
# libm is vendored in the archive only: its folder and its licence are there, and git does not hold it.
tar -tzf "$sdist" > "$work/listing.txt"
grep -qE '/vendor/registry/libm-[^/]+/LICENSE' "$work/listing.txt" \
  || { echo "error: the source package has no licence of libm under vendor/registry" >&2; exit 1; }
grep -qE '/vendor/registry/libm-[^/]+/src/' "$work/listing.txt" \
  || { echo "error: the source package has no libm folder under vendor/registry" >&2; exit 1; }
if [ -n "$(git -C "$repo" ls-files -- vendor/registry)" ]; then
  echo "error: libm is in git under vendor/registry" >&2
  exit 1
fi
grep -qE -- '^---- libm [^ ]+ \(MIT\) ----$' "$repo/NOTICE" \
  || { echo "error: NOTICE does not name libm (MIT)" >&2; exit 1; }
if tar -tzf "$sdist" | grep -E '\.(so|dylib|dll)$'; then
  echo "error: the source package holds a built library" >&2
  exit 1
fi
# CARGO_HOME is empty, so nothing can come from a registry. The toolchain stays in RUSTUP_HOME.
export RUSTUP_HOME=${RUSTUP_HOME:-$HOME/.rustup}
export CARGO_HOME="$work/cargo-home"
mkdir -p "$CARGO_HOME"
export CARGO_NET_OFFLINE=true PIP_NO_INDEX=1 PIP_DISABLE_PIP_VERSION_CHECK=1
mkdir -p "$work/src"
tar -xzf "$sdist" -C "$work/src"
PY3=$(command -v python3 || command -v python)
"$PY3" -m venv --system-site-packages "$work/venv"
if [ -x "$work/venv/Scripts/python.exe" ]; then py="$work/venv/Scripts/python.exe"; else py="$work/venv/bin/python"; fi
cd "$work"
"$py" -m pip install --no-index --no-build-isolation "$sdist"
tag=$("$py" -I -c "import importlib.metadata as m; print([l for l in m.distribution('pyrmathrounding').read_text('WHEEL').splitlines() if l.startswith('Tag:')][0])")
case "$tag" in
  *py3-none-any*) echo "error: the wheel has the tag any: $tag" >&2; exit 1 ;;
esac
src=$(echo "$work"/src/*)
# PKG-INFO of the archive and METADATA of the wheel built from it: same name, version, summary, licence, Python.
# The name and version come from python/pyproject.toml of the repository.
"$py" -I -c '
import importlib.metadata as m, pathlib, sys, tomllib
from email.parser import Parser
FIELDS = ["Metadata-Version", "Name", "Version", "Summary", "License", "License-Expression", "Requires-Python"]
pkg_info = Parser().parsestr(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"), headersonly=True)
installed = m.metadata("pyrmathrounding")
project = tomllib.loads(pathlib.Path(sys.argv[2]).read_text(encoding="utf-8"))["project"]
errors = []
for key in FIELDS:
    if pkg_info.get_all(key) != installed.get_all(key):
        errors.append(f"{key}: PKG-INFO {pkg_info.get_all(key)} != wheel {installed.get_all(key)}")
for key, want in (("Name", project["name"]), ("Version", project["version"])):
    if pkg_info.get(key) != want:
        errors.append(f"{key}: PKG-INFO {pkg_info.get(key)} != pyproject {want}")
if errors:
    sys.exit("error: " + "; ".join(errors))
' "$src/PKG-INFO" "$repo/python/pyproject.toml"
echo "PKG-INFO matches the wheel METADATA: ok"
RICEMATH_ROUNDING_TEST_INSTALLED=1 "$py" -I "$src/python/tests/test_replay.py"
echo "sdist install check: ok ($tag)"
