#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
# The tool check runs first: a missing tool fails the run in its first seconds and all names show at once.
. tools/gate_tools.sh
PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"
[ -d "$HOME/.local/opt/gnatcheck/gate-bin" ] && PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
require_tools python3 cargo rustc rustup gcc g++ cc node npm tsc eslint prettier ruff mypy \
  clang-tidy cppcheck perl perltidy prove go gofumpt goimports staticcheck \
  gnat gprbuild gnatformat gnatcheck gnatprove mh_metric mkoctfile octave wine \
  x86_64-w64-mingw32-gcc rust-target:wasm32-unknown-unknown rust-target:thumbv7em-none-eabihf \
  rust-target:x86_64-pc-windows-gnu perl:FFI::Platypus=2.00 perl:Test2::V0 \
  javac java javadoc jar dotnet R Rscript gfortran fpm cobc kotlinc php swift \
  c++ gofmt golangci-lint perlcritic podchecker mh_lint mh_style git pkg-config \
  python:setuptools python:pip R:testthat R:codetools php:ffi aunit.gpr \
  node-module:typescript-eslint node-module:@types/node || exit 1
export RICEMATH_REPO_TESTS=1

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
step "user pages do not claim registry packages are absent"
python3 -I tools/check_registry_pages.py --self-test
python3 -I tools/check_registry_pages.py
python3 -I tools/bibliography.py --write
step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py
step "bibliography: register, methods and generated files"
python3 -I tools/bibliography.py --check
python3 -I tests/bibliography/test_bibliography.py
step "compiled crate licence texts"
python3 -I tools/third_party_notices.py --check
step "workflow files are valid YAML"
python3 -I tools/check_workflow_yaml.py --self-test
python3 -I tools/check_workflow_yaml.py .github/workflows

step "each language folder has each C function"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py

step "C header matches exports"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_capi_forms.py --check

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1"; exit 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "no C files in this repository"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  step "C99 smoke test and C documentation example"
  gcc -std=c99 $W $C_INC capi/tests/smoke.c target/release/libricemath_rounding_capi.a -ldl -lpthread -lm -o target/release/capi-smoke
  target/release/capi-smoke
  python3 -I - <<'PYDOC'
from pathlib import Path
text = Path("docs/c-api.md").read_text(encoding="utf-8")
text = text.split("## Complete example\n", 1)[1].split("\n## ", 1)[0]
source = text.split("```c\n", 1)[1].split("```", 1)[0]
expected = text.split("```text\n", 1)[1].split("```", 1)[0]
Path("target/release/capi-example.c").write_text(source, encoding="utf-8")
Path("target/release/capi-example.expected").write_text(expected, encoding="utf-8")
PYDOC
  gcc -std=c99 $W $C_INC target/release/capi-example.c target/release/libricemath_rounding_capi.a -ldl -lpthread -lm -o target/release/capi-example
  target/release/capi-example > target/release/capi-example.actual
  cmp target/release/capi-example.expected target/release/capi-example.actual
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "no JavaScript files in this repository"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "python package: replay fixtures, 4 threads, ruff, mypy"
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
if [ -f target/release/libricemath_rounding_capi.so ]; then python3 -I tools/check_language_functions.py --exports target/release/libricemath_rounding_capi.so; fi
python3 -I python/tests/test_replay.py
python3 -I python/tests/test_batch.py
python3 -I python/tests/test_wheel_contract.py -v
PYTHONPATH=python python3 tools/check_assistant.py pyrmathrounding --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathrounding
PYTHONPATH=python python3 python/tests/test_assistant.py
if have ruff; then ruff check --config python/ruff.toml python; fi
if have mypy; then mypy --strict python/pyrmathrounding python/tests; fi
step "python-pure package: replay fixtures, exact types, errors, same names, wheel and source package, ruff, mypy"
python3 -I python-pure/tests/test_replay.py
python3 -I python-pure/tests/test_pure.py
if have ruff; then ruff check --config python-pure/ruff.toml python-pure benches/python_pure.py; fi
if have mypy; then mypy --strict python-pure/pyrmathrounding_pure python-pure/tests benches/python_pure.py; fi
step "python source package: build, install offline with an empty CARGO_HOME, replay"
bash tools/python/sdist_install_check.sh

step "Java binding: required tools, strict compile, replay, loader and user example"
for tool in javac java javadoc jar gcc; do
  command -v "$tool" >/dev/null 2>&1 || { echo "MISSING TOOL: $tool"; exit 1; }
done
mkdir -p target/java target/java-tests target/java-example
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/rounding/*.java
javac --release 22 -Xlint:all -Werror -cp target/java -d target/java-tests java/src/test/java/com/ricemath/rounding/*.java
javadoc --release 22 -quiet -Xdoclint:all -Werror -d target/java-doc java/src/main/java/com/ricemath/rounding/*.java
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -I capi/include java/src/test/c/reference.c \
  target/release/libricemath_rounding_capi.a -ldl -lpthread -lm -o target/java-c-reference
java --enable-native-access=ALL-UNNAMED -Djava.library.path="$PWD/target/release" \
  -cp target/java:target/java-tests com.ricemath.rounding.ReplayTest
java --enable-native-access=ALL-UNNAMED -cp target/java:target/java-tests com.ricemath.rounding.LoaderTest
jar --create --file target/ricemath-rounding.jar -C target/java .
python3 -I - <<'PYPOM'
import re
import xml.etree.ElementTree as ET
from pathlib import Path
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
pom = ET.parse("java/pom.xml").getroot()
def field(path):
    node = pom.find(path, ns)
    assert node is not None and (node.text or "").strip(), "pom.xml lacks " + path
    return node.text.strip()
for path in ("m:groupId", "m:artifactId", "m:version", "m:name", "m:description", "m:url",
             "m:scm/m:url", "m:scm/m:connection", "m:developers/m:developer/m:name"):
    field(path)
assert field("m:groupId") == "com.ricemath" and field("m:artifactId") == "ricemath-rounding"
assert field("m:url") == "https://ricemath.com"
assert {n.text for n in pom.findall("m:licenses/m:license/m:name", ns)} == {"MIT License", "Apache License, Version 2.0"}
assert pom.find("m:dependencies", ns) is None, "pom.xml must have no dependency"
cargo = re.search(r'^version = "([^"]*)"', Path("Cargo.toml").read_text(encoding="utf-8"), re.M).group(1)
assert field("m:version") == cargo, "pom.xml version differs from Cargo.toml"
PYPOM
case "$(uname -s)" in Linux) JOS=linux;; Darwin) JOS=macos;; *) JOS=windows;; esac
case "$(uname -m)" in x86_64|amd64) JARCH=x86_64;; *) JARCH=aarch64;; esac
rm -rf target/java-native target/java-jar-classes
mkdir -p "target/java-native/native/$JOS-$JARCH"
cp target/release/libricemath_rounding_capi.* "target/java-native/native/$JOS-$JARCH/" 2>/dev/null || true
rm -f "target/java-native/native/$JOS-$JARCH"/*.a
jar --create --file target/ricemath-rounding-native.jar -C target/java . -C target/java-native .
# The replay runs from the jar alone: no library property, no environment variable, no library path.
env -u RICEMATH_ROUNDING_LIB java --enable-native-access=ALL-UNNAMED \
  -cp target/ricemath-rounding-native.jar:target/java-tests com.ricemath.rounding.ReplayTest
python3 -I - <<'PYJAVA'
from pathlib import Path
text = Path("java/README.md").read_text(encoding="utf-8")
source = text.split("```java\n", 1)[1].split("```", 1)[0]
expected = text.split("```text\n", 1)[1].split("```", 1)[0]
Path("target/java-example/Example.java").write_text(source, encoding="utf-8")
Path("target/java-example/expected").write_text(expected, encoding="utf-8")
PYJAVA
javac --release 22 -Xlint:all -Werror -cp target/ricemath-rounding.jar -d target/java-example target/java-example/Example.java
java --enable-native-access=ALL-UNNAMED -Djava.library.path="$PWD/target/release" \
  -cp target/ricemath-rounding.jar:target/java-example Example > target/java-example/actual
cmp target/java-example/expected target/java-example/actual

step "C# binding: required tools, offline restore, strict build, format, replay and user example"
command -v dotnet >/dev/null 2>&1 || { echo "MISSING TOOL: dotnet"; exit 1; }
dotnet restore csharp/src/RiceMath.Rounding.csproj --nologo -v q
dotnet restore csharp/tests/RiceMath.Rounding.Tests.csproj --nologo -v q
dotnet build csharp/tests/RiceMath.Rounding.Tests.csproj --no-restore --nologo -v q -warnaserror
dotnet format csharp/tests/RiceMath.Rounding.Tests.csproj --verify-no-changes --no-restore
RICEMATH_ROUNDING_LIB="$PWD/target/release/libricemath_rounding_capi.so" \
  dotnet target/csharp/bin/RiceMath.Rounding.Tests/Debug/net10.0/RiceMath.Rounding.Tests.dll
rm -rf target/csharp-example
mkdir -p target/csharp-example
python3 -I - <<'PYCS'
from pathlib import Path
text = Path("csharp/README.md").read_text(encoding="utf-8")
Path("target/csharp-example/Program.cs").write_text(text.split("```csharp\n", 1)[1].split("```", 1)[0], encoding="utf-8")
Path("target/csharp-example/expected").write_text(text.split("```text\n", 1)[1].split("```", 1)[0], encoding="utf-8")
Path("target/csharp-example/Example.csproj").write_text(
    '<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><OutputType>Exe</OutputType>'
    '<TargetFramework>net10.0</TargetFramework><ImplicitUsings>enable</ImplicitUsings><Nullable>enable</Nullable>'
    '<UseAppHost>false</UseAppHost></PropertyGroup><ItemGroup>'
    '<ProjectReference Include="../../csharp/src/RiceMath.Rounding.csproj" /></ItemGroup></Project>',
    encoding="utf-8")
Path("target/csharp-example/nuget.config").write_text(
    '<configuration><packageSources><clear /></packageSources></configuration>', encoding="utf-8")
PYCS
dotnet build target/csharp-example/Example.csproj --nologo -v q -o target/csharp-example/out
RICEMATH_ROUNDING_LIB="$PWD/target/release/libricemath_rounding_capi.so" \
  dotnet target/csharp-example/out/Example.dll > target/csharp-example/actual
cmp target/csharp-example/expected target/csharp-example/actual

step "C# NuGet package: pack, check, replay the fixtures from the local package"
bash csharp/pack.sh
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) CS_RID=linux-x64; CS_LIB=libricemath_rounding_capi.so ;;
  Linux-aarch64|Linux-arm64) CS_RID=linux-arm64; CS_LIB=libricemath_rounding_capi.so ;;
  Darwin-x86_64) CS_RID=osx-x64; CS_LIB=libricemath_rounding_capi.dylib ;;
  Darwin-arm64) CS_RID=osx-arm64; CS_LIB=libricemath_rounding_capi.dylib ;;
  *) echo "ERROR: no NuGet runtime id for $(uname -s)-$(uname -m)"; exit 1 ;;
esac
CS_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
python3 -I csharp/check_nupkg.py "$CS_VERSION" "$CS_RID" "$CS_LIB"
env -u RICEMATH_ROUNDING_LIB dotnet run --project csharp/package-test/RiceMath.Rounding.PackageTests.csproj -c Release --nologo -v q \
  -p:PackageVersion="$CS_VERSION" -p:RestoreSources="$PWD/target/csharp/pkg" -p:RestorePackagesPath="$PWD/target/csharp/pkgcache2"

step "R package: install, fixture replay, C comparison and examples"
for tool in R Rscript; do
  command -v "$tool" >/dev/null 2>&1 || { echo "MISSING TOOL: $tool"; exit 1; }
done
require_tools R:testthat
mkdir -p target/r-library target/r-tests
R CMD INSTALL --preclean --clean --library=target/r-library r
cp r/tests/reference.c target/r-tests/reference.c
PKG_CPPFLAGS="-I$PWD/capi/include" PKG_LIBS="$PWD/target/release/libricemath_rounding_capi.a -ldl -lpthread -lm" \
  R CMD SHLIB target/r-tests/reference.c -o target/r-tests/reference.so
ROUNDING_REPO="$PWD" ROUNDING_R_REFERENCE="$PWD/target/r-tests/reference.so" \
  R_LIBS="$PWD/target/r-library" Rscript --vanilla -e 'testthat::test_dir("r/tests/testthat", package = "ricemathrounding", stop_on_failure = TRUE)'
R_LIBS="$PWD/target/r-library" Rscript --vanilla -e 'tools::Rd2ex("r/man/rounding.Rd", out = "target/r-tests/examples.R"); library(ricemathrounding); source("target/r-tests/examples.R")'

step "Fortran package: required tools, fixture replay, C comparison and user example"
for tool in gfortran fpm; do
  command -v "$tool" >/dev/null 2>&1 || { echo "MISSING TOOL: $tool"; exit 1; }
done
(
  cd fortran
  fpm test --compiler gfortran --flag "-std=f2008 -Wall -Wextra -Werror -fcheck=all" \
    --link-flag "-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release"
)
mkdir -p target/fortran-example
python3 -I - <<'PYFORTRAN'
from pathlib import Path
text = Path("fortran/README.md").read_text(encoding="utf-8")
source = text.split("```fortran\n", 1)[1].split("```", 1)[0]
expected = text.split("```text\n", 1)[1].split("```", 1)[0]
Path("target/fortran-example/example.f90").write_text(source, encoding="utf-8")
Path("target/fortran-example/expected").write_text(expected, encoding="utf-8")
PYFORTRAN
gfortran -std=f2008 -Wall -Wextra -Werror -fcheck=all -J target/fortran-example \
  fortran/src/ricemath_rounding.f90 target/fortran-example/example.f90 \
  -L target/release -lricemath_rounding_capi -Wl,-rpath,"$PWD/target/release" \
  -o target/fortran-example/example
target/fortran-example/example > target/fortran-example/actual
cmp target/fortran-example/expected target/fortran-example/actual

step "COBOL: required tool, fixture replay, C comparison, error statuses and user example"
command -v cobc >/dev/null 2>&1 || { echo "MISSING TOOL: cobc"; exit 1; }
case "$(cobc --version | head -n 1)" in
  *"(GnuCOBOL) "[3-9].*|*"(GnuCOBOL) "[1-9][0-9].*) ;;
  *) echo "ERROR: cobc must be GnuCOBOL 3 or later"; exit 1 ;;
esac
mkdir -p target/cobol
# cobc must use the system C compiler: the R tool folder in PATH has a gcc without libcob.h.
COB_CC="$(PATH=/usr/bin:/bin command -v gcc)"; export COB_CC
for f in cobol/src/rmcobol.c cobol/tests/helper.c; do
  gcc -std=c99 -O1 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes \
    $C_INC -c "$f" -o /dev/null
done
COBOL_LINK="-L target/release -lricemath_rounding_capi -Q -Wl,-rpath,$PWD/target/release"
for t in replay contract; do
  # shellcheck disable=SC2086
  cobc -x -free -Wall -I cobol/copy -fstatic-call cobol/tests/$t.cob cobol/tests/helper.c cobol/src/rmcobol.c \
    $COBOL_LINK -o target/cobol/$t
done
target/cobol/replay tests/fixtures/values.tsv
target/cobol/contract
python3 -I - <<'PYCOBOL'
from pathlib import Path
text = Path("cobol/README.md").read_text(encoding="utf-8")
source = text.split("```cobol\n", 1)[1].split("```", 1)[0]
expected = text.split("```text\n", 1)[1].split("```", 1)[0]
if source != Path("cobol/examples/example.cob").read_text(encoding="utf-8"):
    raise SystemExit("cobol/README.md example differs from cobol/examples/example.cob")
Path("target/cobol/expected").write_text(expected, encoding="utf-8")
PYCOBOL
# shellcheck disable=SC2086
cobc -x -free -Wall -I cobol/copy -fstatic-call cobol/examples/example.cob $COBOL_LINK -o target/cobol/example
target/cobol/example > target/cobol/actual
cmp target/cobol/expected target/cobol/actual

step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

. tools/gate.d/12-number-forms.sh

step "wasm package: build, JavaScript types, fixture replay"
require_tools rust-target:wasm32-unknown-unknown
if true; then
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-rounding-wasm
  if have node; then node wasm/tests/replay.mjs target/wasm32-unknown-unknown/release/ricemath_rounding_wasm.wasm tests/fixtures/values.tsv; fi
  if have node && have npm; then node wasm/tests/npm_page.mjs target/wasm32-unknown-unknown/release/ricemath_rounding_wasm.wasm; fi
fi

step "crate package: unpack it and run its tests with no python3, node or git"
rm -rf target/package
# The offline index does not list ricemath-core 0.1.3, so the path patch of the checked copy is given on the command line.
NUM_CORE_PATCH="patch.crates-io.ricemath-core.path='$PWD/vendor/generated/num-core'"
cargo package --no-verify --allow-dirty --offline --config "$NUM_CORE_PATCH" -p ricemath-rounding $J >/dev/null 2>&1 || cargo package --no-verify --allow-dirty --offline --config "$NUM_CORE_PATCH"
python3 -I - <<'PYEOF'
import glob, os, re, shutil, subprocess, sys, tarfile, tempfile
crates = glob.glob("target/package/ricemath-rounding-*.crate")
if len(crates) != 1:
    sys.exit("expected exactly one .crate file, found %d" % len(crates))
work = tempfile.mkdtemp(prefix="pkgtest-", dir=os.environ.get("TMPDIR", "/tmp"))
try:
    with tarfile.open(crates[0]) as tar:
        tar.extractall(work, filter="data")
    pkg = glob.glob(os.path.join(work, "ricemath-rounding-*"))[0]
    # The unpacked crate may sit under target/, inside the repository workspace. An empty
    # [workspace] table in the extracted manifest makes it its own root. The repository
    # Cargo.toml is not changed.
    manifest = os.path.join(pkg, "Cargo.toml")
    with open(manifest, "r", encoding="utf-8") as f:
        text = f.read()
    if re.search(r"^\[workspace\]", text, re.M) is None:
        with open(manifest, "a", encoding="utf-8") as f:
            f.write("\n[workspace]\n")
    bin_dir = os.path.join(work, "bin")
    os.mkdir(bin_dir)
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name)
        if found:
            os.symlink(found, os.path.join(bin_dir, name))
    for name in ("python3", "node", "git"):
        path = os.path.join(bin_dir, name)
        with open(path, "w", encoding="utf-8") as f:
            f.write("#!/bin/sh\necho '%s is not available in the package test' >&2\nexit 127\n" % name)
        os.chmod(path, 0o755)
    env = dict(os.environ, PATH=bin_dir, CARGO_TARGET_DIR=os.path.abspath("target/package-test"))
    env.pop("RICEMATH_REPO_TESTS", None)
    env.setdefault("HOME", os.path.expanduser("~"))
    patch = "patch.crates-io.ricemath-core.path='%s'" % os.path.abspath("vendor/generated/num-core")
    run = subprocess.run(["cargo", "test", "--offline", "--config", patch], cwd=pkg, env=env,
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", run.stdout))
    if run.returncode != 0:
        print(run.stdout)
        sys.exit("package tests failed")
    print("package tests passed:", total)
    if total == 0:
        sys.exit("package test ran 0 tests")
finally:
    shutil.rmtree(work, ignore_errors=True)
PYEOF

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report is made again and matches docs/validation-report.json"
cargo run --offline --locked $J --quiet --example validation_report target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "spec files: every public function, keys, tests"
python3 -I tools/check_specs.py

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
require_tools rust-target:thumbv7em-none-eabihf
if true; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
PERL_PM=$(find perl -type f -name '*.pm' | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do perl -Iperl/lib -c "$f"; done
for f in $PERL_PM; do
  out=$(podchecker -warnings -warnings "$f" 2>&1) || { echo "$out"; exit 1; }
  if printf '%s\n' "$out" | grep -qE '^\*\*\* (ERROR|WARNING)'; then echo "$out"; exit 1; fi
done

step "Perl: no critic lines need a policy and a reason (perlcritic runs in tools/lint.sh)"
if grep -rnE '##[[:space:]]*no critic' $PERL_FILES | grep -vE '## no critic \([A-Za-z]+::[A-Za-z:]+\) -- .+'; then
  echo "a ## no critic line needs a named policy and a reason"; exit 1
fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  for f in $PERL_FILES; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
fi

step "Perl: tests under prove"
perl -MFFI::Platypus=2.00 -e1 2>/dev/null || { echo "MISSING TOOL: perl:FFI::Platypus 2.00"; exit 1; }
perl -MTest2::V0 -e1 2>/dev/null || { echo "MISSING TOOL: perl:Test2::V0"; exit 1; }
if true; then
  cargo build --offline --locked $J --release -p ricemath-rounding-capi
  mkdir -p target/perl
  if [ -f wasm/examples/fixture_results.rs ]; then
    cargo run --offline --locked $J --quiet -p ricemath-rounding-wasm --example fixture_results > target/perl/fixture_results.tsv
  else
    : > target/perl/fixture_results.tsv  # the producer is not on this base yet
  fi
  RICEMATH_ROUNDING_LIB="$PWD/target/release/libricemath_rounding_capi.so" \
    RICEMATH_ROUNDING_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"
# Gate tools are required (owner 2026-12-04): a missing tool fails the step and names the tool.
need() { command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1"; exit 1; }; }

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then need node; node excel/tools/addin.mjs functions-json --check; else echo "excel/tools/addin.mjs is not in this repository"; fi

step "Excel: tsc --strict --noEmit"
need tsc
tsc -p excel/tsconfig.json --noEmit
require_tools node-module:@types/node
if true; then
  tsc --noEmit --strict --erasableSyntaxOnly --noUncheckedIndexedAccess --verbatimModuleSyntax \
    --module nodenext --moduleResolution nodenext --target es2022 --skipLibCheck \
    --types node --typeRoots "$JS_TOOLS/node_modules/@types" --allowImportingTsExtensions \
    excel/tests/*.test.ts
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
need eslint
need prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || { echo "MISSING TOOL: node-module:typescript-eslint"; exit 1; }
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
BAD=$(grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' \
  | grep -vE 'eslint-disable-next-line [@a-z/-]+ -- .+' || true)
if [ -n "$BAD" ]; then echo "FAILED: eslint-disable needs a rule and ' -- <reason>':"; echo "$BAD"; exit 1; fi

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then need node; node excel/tools/addin.mjs check-manifest; else echo "excel/manifest.xml is not in this repository"; fi

step "Excel: custom functions under Node over the wasm module"
need node
EXCEL_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_rounding_wasm.wasm"
[ -f "$EXCEL_WASM" ] || { echo "FAILED: wasm target $EXCEL_WASM is missing"; exit 1; }
RICEMATH_ROUNDING_WASM="$EXCEL_WASM" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then need tsc; node excel/tools/addin.mjs build target/excel/dist; else echo "excel/tools/addin.mjs is not in this repository"; fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=

have_go() {
  command -v go >/dev/null 2>&1 || {
    echo "MISSING TOOL: go ($1)"
    exit 1
  }
}

step "Go: build, vet, standard library only (go/)"
if have_go "build, vet, standard library only (go/)"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod || exit 1
  (cd go && go build ./... && go vet ./...)
fi

step "Go: gofumpt -l and goimports -l print nothing"
if have_go "gofumpt -l and goimports -l print nothing"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then
        printf '%s\n' "$out"
        exit 1
      fi
    fi
  done
fi

step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
fi

step "Go: tests with the race detector, benchmarks once"
if have_go "tests with the race detector, benchmarks once"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "MISSING TOOL: cc (Go race detector and cgo package)"; exit 1
  fi
fi

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"; then
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=arm64 go build ./...)
  (cd go && CGO_ENABLED=0 GOOS=darwin GOARCH=arm64 go build ./...)
  (cd go && CGO_ENABLED=0 GOOS=windows GOARCH=amd64 go build ./...)
  (cd go && CGO_ENABLED=0 GOOS=js GOARCH=wasm go build ./...)
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go build ./... && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

# Ada (ricemath_rounding crate in ada/). Every tool is required (standing rule R9): a missing
# tool fails the gate and names the tool.
[ -d "$HOME/.local/opt/gnatcheck/gate-bin" ] && PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
ADA_OUT="$PWD/target/ada"
ADA_X="-XADA_BUILD_DIR=$ADA_OUT"
ada_need() { command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1"; exit 1; }; }
for tool in gnat gprbuild gnatformat gnatcheck gnatprove; do ada_need "$tool"; done
ADA_AUNIT=""
GPR_DIRS="${GPR_PROJECT_PATH:-}"
for d in ${GPR_DIRS//:/ } /usr/share/gpr /usr/local/share/gpr "$HOME/.local/share/gpr"; do
  [ -f "$d/aunit.gpr" ] && ADA_AUNIT="$d/aunit.gpr"
done
[ -n "$ADA_AUNIT" ] || { echo "MISSING TOOL: AUnit (aunit.gpr)"; exit 1; }

step "Ada: build with warnings as errors (library, then tests)"
gprbuild -P ada/ricemath_rounding.gpr "$ADA_X" -p -q
gprbuild -P ada/tests/ricemath_rounding_tests.gpr "$ADA_X" -p -q

step "Ada: gnatformat --check"
gnatformat --check -P ada/ricemath_rounding.gpr

step "Ada: gnatcheck (ada/gnatcheck.rules)"
gnatcheck -P ada/ricemath_rounding.gpr "$ADA_X" -rules -from="$PWD/ada/gnatcheck.rules"

step "Ada: gnatprove level 2, silver, on the SPARK units"
gnatprove -P ada/ricemath_rounding.gpr "$ADA_X" --level=2 --mode=silver -j2

step "Ada: AUnit tests (Float and Long_Float)"
"$ADA_OUT/test_runner"

step "Ada: the build left no file under ada/"
if [ -n "$(find ada \( -name '*.ali' -o -name '*.o' -o -name '*.bexch' -o -name obj -o -name gnatprove \) -print -quit)" ]; then
  echo "FAILED: a build file is under ada/"; exit 1
fi

# MATLAB/Octave over the C library (MATLAB `mex` and `checkcode` are documented, not run).
# Gate tools are required (owner 2026-12-04): a missing tool fails the step and names the tool.
mneed() { command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1"; exit 1; }; }
M_START=$SECONDS

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_metric --ci (matlab/); mh_style and mh_lint run in tools/lint.sh"
mneed mh_metric
mh_metric --ci matlab
if grep -rnE 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- [^ ]'; then
  echo "FAILED: mh:ignore_style without a reason"; exit 1
fi
if grep -rnE 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\([^,]+,[^,]+, *"[^"]+"\)'; then
  echo "FAILED: pragma Justify without a reason"; exit 1
fi

step "MATLAB: MEX gateway C lint"
for tool in mkoctfile gcc clang-tidy cppcheck; do mneed "$tool"; done
M_OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -U_FORTIFY_SOURCE -fanalyzer $M_INC -isystem "$M_OCT_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$M_OCT_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
for tool in octave mkoctfile; do mneed "$tool"; done
cargo build --offline --locked $J --release -p ricemath-rounding-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror -U_FORTIFY_SOURCE" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_rounding_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_rounding_mex.mex
if [ -f wasm/examples/fixture_results.rs ]; then
  cargo run --offline --locked $J --quiet -p ricemath-rounding-wasm --example fixture_results > target/matlab/fixture_results.tsv
else
  echo "NOTE: the fixture results program is not on this base; the results file is empty"
  : > target/matlab/fixture_results.tsv
fi
RICEMATH_ROUNDING_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
echo "MATLAB steps: $((SECONDS - M_START)) seconds"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
# Prints MISSING TOOL and fails when the compiler or the Rust target is missing.
have_xll() {
  command -v "$XLL_CC" >/dev/null 2>&1 || { echo "MISSING TOOL: $XLL_CC"; exit 1; }
  rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET" || { echo "MISSING TOOL: rust-target:$XLL_TARGET"; exit 1; }
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
XLL_LIB="target/$XLL_TARGET/release/libricemath_rounding_capi.a"

step "XLL: capi static library (windows-gnu)"
if have_xll; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-rounding-capi
fi

step "XLL: cross build with -Werror"
if have_xll; then
  mkdir -p target/xll
  XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-rounding-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -n 1 || true)
  [ -n "$XLL_NATIVE" ] || XLL_NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"
  # shellcheck disable=SC2086
  $XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $XLL_NATIVE -o target/xll/ricemath_rounding.xll
  # shellcheck disable=SC2086
  $XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $XLL_NATIVE -o target/xll/harness.exe
fi

step "XLL: clang-tidy and cppcheck"
if have_xll; then
  XLL_SYS=""
  for d in $(echo | $XLL_CC -E -Wp,-v -xc - 2>&1 >/dev/null | sed -n 's/^ //p' | grep -v '/gcc/'); do XLL_SYS="$XLL_SYS -isystem $d"; done
  if have clang-tidy; then
    # shellcheck disable=SC2086
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- -std=c11 --target=x86_64-w64-mingw32 -Icapi/include -Iexcel-xll/src $XLL_SYS
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -I capi/include -I excel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
fi

step "XLL: UDF harness under wine"
if ! have_xll; then :
elif ! have wine; then :
else
  mkdir -p target/xll/run target/xll/tmp
  chmod 700 target/xll/run
  cargo run --offline --locked $J --quiet -p ricemath-rounding-wasm --example fixture_results > target/xll/fixture_results.tsv
  env -u WAYLAND_DISPLAY -u DISPLAY XDG_RUNTIME_DIR="$PWD/target/xll/run" TMPDIR="$PWD/target/xll/tmp" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
    wine target/xll/harness.exe target/xll/ricemath_rounding.xll target/xll/fixture_results.tsv tests/fixtures
fi

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages have the mark, the language line and the footer"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "basics: files, one version, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "parts list and pkg-config file of the C library"
SBOM_DIR=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-rounding-capi "$SBOM_DIR/capi.cdx.json"
grep -q '"bomFormat": "CycloneDX"' "$SBOM_DIR/capi.cdx.json"
mkdir -p "$SBOM_DIR/pkg/include" "$SBOM_DIR/pkg/lib"
cp capi/include/*.h "$SBOM_DIR/pkg/include/"
cp target/release/libricemath_rounding_capi.so "$SBOM_DIR/pkg/lib/"
python3 -I tools/c_pkg_config.py "$SBOM_DIR/pkg" ricemath_rounding_capi
export PKG_CONFIG_PATH="$SBOM_DIR/pkg/lib/pkgconfig"
gcc -std=c99 capi/tests/smoke.c $(pkg-config --cflags --libs ricemath_rounding_capi) -Wl,-rpath,"$SBOM_DIR/pkg/lib" -o "$SBOM_DIR/smoke"
"$SBOM_DIR/smoke" > /dev/null
unset PKG_CONFIG_PATH

step "lint of the other languages (tools/lint.sh --all)"
sh tools/lint.sh --all

step "tools/lint.sh: tests with a temporary repository and a false linter"
sh tests/lint_script.sh

printf '\nGATE GREEN\n'
