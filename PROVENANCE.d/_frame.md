# Provenance

The code is written new from the mathematics. No upstream code is ported.

## Methods

The Python `decimal` module (documentation) for the names and rules of the modes; IEEE 754 as recalled (`read: none`).

`read: none` means that no text of the source was read for the seed.

The six public functions no longer claim these sources. Each has an independent derivation in `docs/methods/`. No outside text was read for it. The names of the modes follow common usage. No source is added to this register.

## Not permitted

Perl `Math::Round` and `Math::BigFloat` (Perl licence): do not read or copy them. The decTest files: their licence is not checked, so do not use them.

## Tools

| Tool | Licence | Use |
|---|---|---|
| Python standard library | PSF-2.0 | the fixture generator and the gate checks |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-23 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/LICENSE-MIT | 2026-12-23 | 0bd5d5f2e4e53871dd4be9c73492530b5d39f1ab32877d38420b9bef0d645527 | docs/sources/ci-template/LICENSE-MIT |
| Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. | public documentation | excel-xll/src/xll_abi.h |
<!-- parts -->
