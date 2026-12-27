#!/usr/bin/env bash
# Gate of the Kotlin package: build the C library, compile Java and Kotlin, run the tests and the page example.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java gcc; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: required Kotlin tool $tool is not installed"; exit 1; }
done
KHOME="$(dirname "$(dirname "$(readlink -f "$(command -v kotlinc)")")")"
STDLIB="$KHOME/lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "ERROR: kotlin-stdlib.jar is not in $KHOME/lib"; exit 1; }
cargo build --release --offline --locked -p ricemath-rounding-capi
LIB="$PWD/target/release/libricemath_rounding_capi.so"
OUT=target/kotlin
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/example"
# The same C reference program that the Java step runs, with its output kept here.
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -I capi/include java/src/test/c/reference.c \
  target/release/libricemath_rounding_capi.a -ldl -lpthread -lm -o "$OUT/c-reference"
"$OUT/c-reference" > "$OUT/c-reference.tsv"
javac --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/rounding/*.java
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" \
  -d "$OUT/classes" kotlin/src/main/kotlin/com/ricemath/rounding/kotlin/*.kt kotlin/src/test/kotlin/TestMain.kt
CP="$OUT/classes:$OUT/java:$STDLIB"
runjava() { java --enable-native-access=ALL-UNNAMED -Dricemath.rounding.lib="$LIB" -cp "$CP" "$@"; }
for name in coverage replay errors page; do
  runjava TestMainKt "$name"
done
python3 -I - <<'PYK'
from pathlib import Path
text = Path("kotlin/README.md").read_text(encoding="utf-8")
Path("target/kotlin/example/Example.kt").write_text(text.split("```kotlin\n", 1)[1].split("```", 1)[0], encoding="utf-8")
Path("target/kotlin/example/expected").write_text(text.split("```text\n", 1)[1].split("```", 1)[0], encoding="utf-8")
PYK
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/example" "$OUT/example/Example.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.rounding.lib="$LIB" \
  -cp "$OUT/example:$CP" ExampleKt > "$OUT/example/actual"
cmp "$OUT/example/expected" "$OUT/example/actual"
echo "Kotlin PASS: coverage, replay, errors, page, example"
