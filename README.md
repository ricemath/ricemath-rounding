# ricemath-rounding

Decimal rounding of f32 and f64 with a stated rule: decimal places, significant figures, multiples and integer division, with seven modes that include banker's rounding, on the exact binary value or on the shortest decimal text. no_std, no allocation.

## Status

Started. Nothing is published. `PLAN.md` lists the functions that follow.

## Example

```rust
use ricemath_rounding::{Mode, Reading, round_decimals};
assert_eq!(round_decimals(2.675, 2, Mode::HalfUp, Reading::Exact), Ok(2.67));
assert_eq!(round_decimals(2.675, 2, Mode::HalfUp, Reading::Shortest), Ok(2.68));
```

## Functions

- `round_significant`
- `round_to_multiple`, `divide_rounded`
- `write_fixed`, `write_scientific`
- `round_decimals`, types `Mode` and `Reading`

## C library

All six functions have C exports. Float functions support `double` and `float`.
See [the C API guide](docs/c-api.md) for build steps and errors.

## WebAssembly package

`wasm/` builds `@ricemath/rounding` for Node and web pages. See `wasm/js/README.md`.

## Limits

No decimal number type, no money type, no locale text and no random rounding.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.
