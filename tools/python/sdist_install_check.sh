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
fi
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
RICEMATH_ROUNDING_TEST_INSTALLED=1 "$py" -I "$src/python/tests/test_replay.py"
echo "sdist install check: ok ($tag)"
