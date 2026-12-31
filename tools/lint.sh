#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
export PATH LC_ALL=C.UTF-8
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
JS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}/node_modules
PATH="$JS/.bin:$PATH"
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: the files of the repository below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files -- "$folder/$pattern"; done | sort -u
}

need() { # need TOOL...: a missing tool is an error
    for tool in "$@"; do
        command -v "$tool" >/dev/null 2>&1 || { echo "lint: the tool $tool is not installed"; return 1; }
    done
}

lint_capi() {
    need cc c++ || return 1
    for c in $(files capi '*.c'); do
        cc -std=c11 -c -o "$OUT/c.o" -Wall -Wextra -Wpedantic -Werror -Wshadow -Wstrict-prototypes -Wvla -Icapi/include -Icapi/tests "$c" || return 1
    done
    for h in $(files capi 'include/*.h'); do
        cc -std=c11 -fsyntax-only -Wall -Wextra -Wpedantic -Werror -x c "$h" || return 1
        c++ -std=c++11 -fsyntax-only -Wall -Wextra -Wpedantic -Werror -x c++ "$h" || return 1
    done
}

type_check() { # each TypeScript project below the folder
    need tsc || return 1
    for p in $(files "$1" 'tsconfig*.json' '*/tsconfig*.json'); do tsc --noEmit -p "$p" || return 1; done
}

lint_wasm() {
    need node || return 1
    for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || return 1; done
    type_check wasm
}

lint_go() {
    need gofmt go golangci-lint || return 1
    test -z "$(gofmt -l go | tee /dev/stderr)" || return 1
    (cd go && go vet ./... && golangci-lint run ./...)
}

lint_ada() {
    need gnatcheck || return 1
    for p in $(files ada '*.gpr'); do
        case $p in ada/tests/*) continue ;; esac
        gnatcheck -P "$p" -XADA_BUILD_DIR="$OUT/ada" -rules -from="$PWD/ada/gnatcheck.rules" || return 1
    done
}

lint_r() {
    need Rscript || return 1
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    need javac || return 1
    # shellcheck disable=SC2046
    javac --release 22 -proc:none -Xlint:all -Werror -d "$OUT/java" $(files java 'src/main/*.java') || return 1
    # shellcheck disable=SC2046
    javac --release 22 -proc:none -Xlint:all -Werror -cp "$OUT/java" -d "$OUT/java-test" $(files java 'src/test/*.java')
}

lint_csharp() {
    need dotnet || return 1
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_fortran() { # a file waits until the modules that it uses exist
    need gfortran || return 1
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/log" || wait="$wait $f"
        done
        [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/log" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    need cobc || return 1
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        # shellcheck disable=SC2086
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f" || return 1
    done
}

lint_perl() {
    need perlcritic podchecker || return 1
    # shellcheck disable=SC2046
    perlcritic --quiet --profile perl/.perlcriticrc $(files perl '*.pm' '*.t' '*.pl' 'Makefile.PL') || return 1
    # shellcheck disable=SC2046
    podchecker $(files perl 'lib/*.pm')
}

lint_matlab() {
    need mh_lint mh_style || return 1
    mh_lint matlab || return 1
    mh_style matlab
}

lint_excel() {
    type_check excel || return 1
    need node || return 1
    if [ -f excel/eslint.config.mjs ]; then
        need eslint || return 1
        eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
    fi
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    (lint_"$language") >"$OUT/$language.txt" 2>&1 || { cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; }
    echo "lint: $language is done"
done
test ! -e "$OUT/red"
