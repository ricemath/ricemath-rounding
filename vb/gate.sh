#!/usr/bin/env bash
# Gate of the Visual Basic package: build the C library, build the tests and the page example, run both.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cargo build --release --offline --locked -p ricemath-rounding-capi
LIB="$PWD/target/release/libricemath_rounding_capi.so"
OUT=target/vb
rm -rf "$OUT"
mkdir -p "$OUT/nosrc" "$OUT/page"
# The replay data is tests/fixtures/values.tsv, as in the C# step; no earlier step writes it.
python3 -I - <<'PYV'
from pathlib import Path
text = Path("vb/README.md").read_text(encoding="utf-8")
Path("target/vb/page/Program.vb").write_text(text.split("```vb\n", 1)[1].split("```", 1)[0], encoding="utf-8")
Path("target/vb/page/expected").write_text(text.split("```text\n", 1)[1].split("```", 1)[0], encoding="utf-8")
PYV
SRC="-p:RestoreSources=$PWD/$OUT/nosrc"
dotnet restore vb/tests/RiceMath.Rounding.Vb.Tests.vbproj --nologo -v q "$SRC"
dotnet restore vb/example/Example.vbproj --nologo -v q "$SRC"
dotnet build vb/tests/RiceMath.Rounding.Vb.Tests.vbproj -c Release --no-restore --nologo -v q -warnaserror
dotnet build vb/example/Example.vbproj -c Release --no-restore --nologo -v q -warnaserror
export RICEMATH_ROUNDING_LIB="$LIB"
dotnet "$OUT/bin/RiceMath.Rounding.Vb.Tests/Release/net10.0/RiceMath.Rounding.Vb.Tests.dll"
# The page example must equal the example file, and its output must equal the page.
cmp "$OUT/page/Program.vb" vb/example/Program.vb
dotnet "$OUT/bin/Example/Release/net10.0/Example.dll" > "$OUT/page/actual"
cmp "$OUT/page/expected" "$OUT/page/actual"
echo "Visual Basic PASS: coverage, replay, errors, example"
