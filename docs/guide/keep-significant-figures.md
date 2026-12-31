# Keep significant figures

Use `round_significant` to keep meaningful decimal digits in a measurement.
Leading zeros do not count as significant figures.
The result keeps the unit of the input.

## Example

Rust, for a length in metres:

```rust
use ricemath_rounding::{round_significant, Mode, Reading};
fn main() -> Result<(), ricemath_rounding::Error> {
    let length_m = round_significant(0.0125_f64, 2, Mode::HalfEven, Reading::Shortest)?;
    assert_eq!(length_m, 0.012); // metres
    assert_eq!(round_significant(9.99_f64, 2, Mode::HalfEven, Reading::Shortest)?, 10.0);
    assert!(round_significant(1.0_f64, 0, Mode::HalfEven, Reading::Shortest).is_err());
    Ok(())
}
```

Python, with the same unit:

```python
from pyrmathrounding import round_significant
assert round_significant(0.0125, 2, "half_even", "shortest") == 0.012  # metres
assert round_significant(9.99, 2, "half_even", "shortest") == 10.0
```

## Inputs

| Name | Unit | Range | Outside range |
| --- | --- | --- | --- |
| `x` | Your unit | Finite `f32` or `f64` | Input error |
| `figures` | Digits | 1 through `u32::MAX` | Input error |
| `mode` | None | A `Mode` variant | Python rejects unknown names |
| `reading` | None | `Exact` or `Shortest` | Python rejects unknown names |

## Errors

Rust returns `InvalidInput` for nonfinite `x` or zero `figures`.
Use finite input and a positive digit count.
`Overflow` means the rounded value does not fit; reduce the input magnitude.
Python raises `RoundingError` or `RoundingOverflowError`.

## Pitfalls

A carry can add an integer digit, as in the example above.
Zero keeps its sign, including negative zero.
Excess precision leaves the input unchanged, including subnormal values.
An `f32` input has already lost digits that promotion to `f64` cannot restore.
Repeated rounding with `Exact` and a directed mode can change the result.
This function does not calculate a measurement uncertainty.
Keep all measurements in the same unit before a calculation.
See [the specification](../../spec/round_significant.yaml) for the range and edge rules.

## Related

[Function details](../pages/functions.md#round_significant),
[scientific text](write-scientific-text.md), [guide index](index.md).
