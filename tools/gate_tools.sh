#!/usr/bin/env bash
# require_tools NAME...: fail with exit code 1 and name every program that is not on PATH.
# A name of the form perl:MODULE needs that Perl module. A name of the form rust-target:TRIPLE
# needs that installed Rust target. All missing tools are named in one message.
require_tools() {
  local missing="" t
  for t in "$@"; do
    case "$t" in
      perl:*) perl "-M${t#perl:}" -e1 >/dev/null 2>&1 || missing="$missing ${t}" ;;
      rust-target:*) rustup target list --installed 2>/dev/null | grep -qx "${t#rust-target:}" || missing="$missing ${t}" ;;
      *) command -v "$t" >/dev/null 2>&1 || missing="$missing ${t}" ;;
    esac
  done
  if [ -n "$missing" ]; then
    for t in $missing; do echo "MISSING TOOL: $t"; done >&2
    return 1
  fi
}
