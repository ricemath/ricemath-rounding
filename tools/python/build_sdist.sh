#!/usr/bin/env bash
# Make the source package of pyrmathrounding in OUT_FOLDER. No built library is in it.
# The archive is the same for each run: sorted names, fixed time and owner, gzip without a name.
# Usage: tools/python/build_sdist.sh OUT_FOLDER
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -eq 1 ] || { echo "usage: $0 OUT_FOLDER" >&2; exit 2; }
python3 -c 'import setuptools' 2>/dev/null \
  || { echo "error: setuptools is not installed for python3: install it first (python3 -m pip install setuptools==82.0.1)" >&2; exit 1; }
out=$(mkdir -p "$1" && cd "$1" && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' python/pyproject.toml | head -n 1)
name="pyrmathrounding-$version"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
root="$stage/$name"
mkdir -p "$root"

copy() { # copy PATH...: files or folders that exist
  for p in "$@"; do
    [ -e "$p" ] || continue
    mkdir -p "$root/$(dirname "$p")"
    cp -R "$p" "$root/$p"
  done
}
copy python Cargo.toml Cargo.lock src capi/Cargo.toml capi/build.rs capi/src capi/include \
  wasm/Cargo.toml wasm/src wasm/examples examples .cargo/config.toml vendor \
  LICENSE-MIT LICENSE-APACHE NOTICE README.md tests/fixtures tests/sverif/generated
find "$root" \( -name __pycache__ -o -name target -o -name .mypy_cache -o -name .ruff_cache \) -prune -exec rm -rf {} +
rm -rf "$root/python/pyrmathrounding/_lib"
find "$root" \( -name '*.pyc' -o -name '*.so' -o -name '*.dylib' -o -name '*.dll' -o -name '*.a' -o -name '*.lib' \) -delete

cp tools/python/sdist_setup.py "$root/setup.py"
# libm is not in git: the stage vendors the registry crates of Cargo.lock, offline, with the normal CARGO_HOME.
# The stage alone replaces crates.io by that folder; num_core stays the path patch of Cargo.toml.
(cd "$root" && cargo vendor --offline --locked --versioned-dirs vendor/registry > /dev/null)
cat >> "$root/.cargo/config.toml" <<'TOML'

[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "vendor/registry"
TOML
# Root metadata: the project table of python/pyproject.toml, with the paths of the source package.
sed -e 's|^readme = .*|readme = "python/README.md"|' python/pyproject.toml > "$root/pyproject.toml"
cat >> "$root/pyproject.toml" <<'TOML'

[tool.setuptools.package-dir]
"" = "python"
TOML
cat > "$root/MANIFEST.in" <<'MANIFEST'
graft python
graft src
graft capi
graft wasm
graft examples
graft tests
graft .cargo
graft vendor
prune python/pyrmathrounding/_lib
include Cargo.toml Cargo.lock LICENSE-MIT LICENSE-APACHE NOTICE README.md
global-exclude *.so *.dylib *.dll *.pyc
MANIFEST
# PKG-INFO: the metadata that the build backend makes for the wheel (same content as its METADATA).
# The backend writes its egg-info into the staged folder; it is removed so that it is not in the archive.
meta="$stage/meta"
(cd "$root" && python3 -c '
import os, sys
import setuptools.build_meta as backend
os.makedirs(sys.argv[1], exist_ok=True)
backend.prepare_metadata_for_build_wheel(sys.argv[1])
' "$meta") >&2
dist_info=$(find "$meta" -mindepth 1 -maxdepth 1 -name '*.dist-info' -print -quit)
[ -n "$dist_info" ] && [ -f "$dist_info/METADATA" ] || { echo "error: the build backend made no METADATA" >&2; exit 1; }
cp "$dist_info/METADATA" "$root/PKG-INFO"
find "$root" -name '*.egg-info' -prune -exec rm -rf {} +
find "$root" -exec touch -h -d @0 {} +
(cd "$stage" && find "$name" | LC_ALL=C sort \
  | tar --no-recursion --numeric-owner --owner=0 --group=0 -T - -cf - | gzip -n -9 > "$out/$name.tar.gz")
echo "$out/$name.tar.gz"
