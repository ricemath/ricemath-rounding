#!/usr/bin/env bash
# Gate of the PHP package: generated declarations, syntax, tests and the example of the page.
set -euo pipefail
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."

php -r 'if (PHP_VERSION_ID < 80200) { fwrite(STDERR, "ERROR: PHP 8.2 or later is required, found " . PHP_VERSION . "\n"); exit(1); }'
php -r 'if (!extension_loaded("ffi")) { fwrite(STDERR, "ERROR: the PHP extension ffi is not loaded\n"); exit(1); }'

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-rounding-capi
LIB="$PWD/target/release/libricemath_rounding_capi.so"
[ -f "$LIB" ] || { echo "ERROR: $LIB was not built"; exit 1; }

# The replay data: the same fixture file as the Java step, and the C float text that the
# Java step makes with the same reference program.
mkdir -p target/php
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -I capi/include java/src/test/c/reference.c \
  target/release/libricemath_rounding_capi.a -ldl -lpthread -lm -o target/php/c-reference
target/php/c-reference > target/php/c-float-text.tsv

while IFS= read -r -d '' file; do
  php -l "$file" >/dev/null
done < <(find php -name '*.php' -print0)

export RICEMATH_ROUNDING_LIB="$LIB"
for name in coverage replay errors loader page; do
  php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 "php/tests/$name.php" target/php/c-float-text.tsv
done
echo "PHP gate: ok"
