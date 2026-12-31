# Round to a step

Use `round_to_multiple` to snap a value to a multiple of a positive step.
Give the value and the step in the same unit.
The result has that unit.

## Example

Rust, for a length in metres on a quarter-metre grid:

```rust
use ricemath_rounding::{round_to_multiple, Mode, Reading};
fn main() -> Result<(), ricemath_rounding::Error> {
    let length_m = round_to_multiple(1.125_f64, 0.25, Mode::HalfEven, Reading::Exact)?;
    assert_eq!(length_m, 1.0); // metres
    assert!(round_to_multiple(1.0_f64, 0.0, Mode::HalfEven, Reading::Exact).is_err());
    Ok(())
}
```

Python, with the same unit:

```python
from pyrmathrounding import round_to_multiple
assert round_to_multiple(1.125, 0.25, "half_even", "exact") == 1.0  # metres
```

## Inputs

| Name | Unit | Range | Outside range |
| --- | --- | --- | --- |
| `x` | Your unit | Finite `f32` or `f64` | Input error |
| `step` | Same as `x` | Finite and greater than zero | Input error |
| `mode` | None | A `Mode` variant | Python rejects unknown names |
| `reading` | None | `Exact` or `Shortest` | Python rejects unknown names |

## Errors

Rust returns `InvalidInput` for nonfinite `x` or an invalid `step`.
Check the units, then supply a finite positive step.
`Overflow` means the result does not fit; reduce the input or the step.
Python raises `RoundingError` or `RoundingOverflowError`.

## Pitfalls

The reading applies to both `x` and `step`.
A decimal step need not have an exact binary representation.
The result is the float nearest to the rounded multiple.
Do not replace this call with float division followed by multiplication.
An `f32` step can differ from an `f64` step before the call.
Zero keeps its sign; subnormal values and steps are valid.
NaN, infinity, zero steps and negative steps are errors.
See [the specification](../../spec/round_to_multiple.yaml) for these rules.

## Related

[Function details](../pages/functions.md#round_to_multiple),
[decimal places](round-decimal-places.md), [guide index](index.md).
