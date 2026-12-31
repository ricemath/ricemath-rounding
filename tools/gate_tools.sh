#!/usr/bin/env bash
# require_tools NAME... reports all missing prerequisites before any check runs.
# Prefixes select modules, Rust targets, JavaScript packages and the AUnit project.
require_tools() {
  local missing=0 t installed d found project_dirs="${GPR_PROJECT_PATH:-}"
  for t in "$@"; do
    found=0
    case "$t" in
      perl:*) perl "-M${t#perl:}" -e1 >/dev/null 2>&1 && found=1 ;;
      python:*) python3 -c 'import importlib, sys; importlib.import_module(sys.argv[1])' "${t#python:}" >/dev/null 2>&1 && found=1 ;;
      php:*) php -r 'exit(extension_loaded($argv[1]) ? 0 : 1);' "${t#php:}" >/dev/null 2>&1 && found=1 ;;
      R:*) Rscript --vanilla -e 'quit(status = !requireNamespace(commandArgs(TRUE)[1], quietly = TRUE))' "${t#R:}" >/dev/null 2>&1 && found=1 ;;
      rust-target:*)
        installed=$(rustup target list --installed 2>/dev/null) || installed=""
        [[ $'\n'"$installed"$'\n' == *$'\n'"${t#rust-target:}"$'\n'* ]] && found=1 ;;
      node-module:*) [ -d "${JS_TOOLS}/node_modules/${t#node-module:}" ] && found=1 ;;
      aunit.gpr)
        for d in ${project_dirs//:/ } /usr/share/gpr /usr/local/share/gpr "$HOME/.local/share/gpr"; do
          [ -f "$d/aunit.gpr" ] && found=1
        done ;;
      *) command -v "$t" >/dev/null 2>&1 && found=1 ;;
    esac
    if [ "$found" -eq 0 ]; then
      printf 'MISSING TOOL: %s\n' "$t" >&2
      missing=1
    fi
  done
  return "$missing"
}
