# Round decimal places

Use `round_decimals` to keep places after the decimal point.
Use a negative place count to round to tens, hundreds or larger steps.
The result keeps the unit of the input.

## Example

Rust, for a length in metres:

```rust
use ricemath_rounding::{round_decimals, Mode, Reading};
fn main() -> Result<(), ricemath_rounding::Error> {
    let length_m = round_decimals(2.675_f64, 2, Mode::HalfUp, Reading::Shortest)?;
    assert_eq!(length_m, 2.68); // metres
    assert_eq!(round_decimals(2.675_f64, 2, Mode::HalfUp, Reading::Exact)?, 2.67);
    assert_eq!(round_decimals(1250.0_f32, -2, Mode::HalfUp, Reading::Exact)?, 1300.0);
    Ok(())
}
```

Python, with the same unit:

```python
from pyrmathrounding import round_decimals, round_decimals_f32
assert round_decimals(2.675, 2, "half_up", "shortest") == 2.68  # metres
assert round_decimals(2.675, 2, "half_up", "exact") == 2.67
assert round_decimals_f32(1250.0, -2, "half_up", "exact") == 1300.0
```

## Inputs

| Name | Unit | Range | Outside range |
| --- | --- | --- | --- |
| `x` | Your unit | Finite `f32` or `f64` | Input error |
| `decimals` | Places | -1100 through 1100 | Input error |
| `mode` | None | A `Mode` variant | Python rejects unknown names |
| `reading` | None | `Exact` or `Shortest` | Python rejects unknown names |

## Errors

Rust returns `InvalidInput` for an invalid argument.
Fix the named argument before retrying.
`Overflow` means the rounded value does not fit the float type.
Use a smaller magnitude or a finer rounding step.
Python raises `RoundingError` or `RoundingOverflowError`.

## Pitfalls

`Exact` uses the stored binary value; `Shortest` uses its shortest decimal text.
An `f32` input can differ from an `f64` input before rounding starts.
NaN and infinity are errors; zero keeps its sign.
Subnormal inputs are valid; coarse rounding can give signed zero.
Rounding returns a binary float, so it does not keep trailing zeros.
A second rounding with an exact reading and a directed mode can change it again.
Keep input and output units the same.
The limits and edge rules come from [the specification](../../spec/round_decimals.yaml).

## Related

[Function details](../pages/functions.md#round_decimals),
[fixed text](write-fixed-decimal-text.md), [guide index](index.md).
