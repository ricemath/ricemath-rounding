# Bibliography register

Each public function shows its sources and its method. A gap stays visible until it is closed.

## Files

- `works.toml`: one table for each work, for example `[brent1973]`. Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors`, `title`, `year`, and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` says where and when the data were checked, or "no".
- `functions.toml`: one table for each public function: `["name"]` or `["Type::method"]`. `["Type::*"]` covers the plain accessors of a type. Keys: `kind`, `method` (`docs/methods/<module>.md#<heading>`), `refs`, `note`.
  - `kind`: published, textbook, derived, definition, algorithm, constants or same-as (a bulk, `_u`, `_into` or typed form; `of` names the plain function; no refs).
  - A ref is `{ work, locator, read, via, role }`. `read` is direct, via (then `via` is the key of the work that was read) or none. `role` is formula, algorithm, constants, range or see-also.
- `docs/methods/<module>.md`: one section for each function that is not same-as. It says what the function calculates, the equation, the steps of the code, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason` for each function that is not complete.
- `first-gaps.txt`: the gap names at the start. It only gets shorter.

## Complete

A function is complete when it is definition or derived with its definition or full derivation in its method section; or another kind with one ref that has a locator and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived.

A work that nobody read has `read: none` and `locator: "missing"`. Its function stays in the gap list.

A function whose only source is a paid standard stays in the gap list with the reason "only a paid standard; closed by the owner's decision of 2026-12-25". No function has that reason today.

## Commands

- `python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the Sources lines of `docs/pages/functions.md` and the README line.
- `python3 -I tools/bibliography.py --check` fails, with the name and what to write, when the register and the code do not agree. The gate runs it.
- `python3 -I tests/bibliography/test_bibliography.py` proves each failure on a small sample.
