#!/usr/bin/env bash
# Gate of the Swift package: build the C library, build with warnings as errors, run the tests and the page example.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
for tool in gcc python3; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: required Swift tool $tool is not installed"; exit 1; }
done
cargo build --release --offline --locked -p ricemath-rounding-capi
LIB_DIR="$PWD/target/release"
[ -f "$LIB_DIR/libricemath_rounding_capi.so" ] || { echo "ERROR: libricemath_rounding_capi.so is missing"; exit 1; }
OUT="$PWD/target/swift"
mkdir -p "$OUT"
# The same C reference program that the Java step runs, with its output kept here.
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -I capi/include java/src/test/c/reference.c \
  "$LIB_DIR/libricemath_rounding_capi.a" -ldl -lpthread -lm -o "$OUT/c-reference"
"$OUT/c-reference" > "$OUT/c-reference.tsv"
LINK=(-Xlinker -L -Xlinker "$LIB_DIR" -Xlinker -rpath -Xlinker "$LIB_DIR")
swift test --package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors "${LINK[@]}" 2>&1 | tee "$OUT/test.log"
EXECUTED="$(grep -E 'Executed [0-9]+ tests?' "$OUT/test.log" | tail -1 | sed -E 's/.*Executed ([0-9]+) tests?.*/\1/')"
[ -n "$EXECUTED" ] && [ "$EXECUTED" -gt 0 ] || { echo "ERROR: no XCTest test was executed"; exit 1; }
if grep -E 'skipped|error:|with [1-9][0-9]* failures?' "$OUT/test.log" | grep -vE 'with 0 failures' >/dev/null; then
  echo "ERROR: a test was skipped or failed"; exit 1
fi
swift build --package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors "${LINK[@]}" --product RiceMathRoundingExample
python3 -I - <<'PYS'
from pathlib import Path
text = Path("swift/README.md").read_text(encoding="utf-8")
Path("target/swift/expected").write_text(text.split("```text\n", 1)[1].split("```", 1)[0], encoding="utf-8")
Path("target/swift/example.swift").write_text(text.split("## Example", 1)[1].split("```swift\n", 1)[1].split("```", 1)[0], encoding="utf-8")
PYS
# The example of the page must be the program of the package.
cmp "$OUT/example.swift" swift/Sources/RiceMathRoundingExample/main.swift
"$(find "$OUT" -path '*debug/RiceMathRoundingExample' -type f | head -1)" > "$OUT/actual"
cmp "$OUT/expected" "$OUT/actual"
echo "Swift PASS: $EXECUTED tests, example"
