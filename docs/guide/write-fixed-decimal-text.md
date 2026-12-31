# Write fixed decimal text

Use `write_fixed` to show a value with a fixed number of decimal places.
It rounds the input once and keeps trailing zeros.
Write the unit beside the returned text.

## Example

Rust, for a length in metres:

```rust
use ricemath_rounding::{write_fixed, Mode, Reading};
fn main() -> Result<(), ricemath_rounding::Error> {
    let mut length_m = String::new();
    write_fixed(1.5_f64, 2, Mode::HalfEven, Reading::Exact, &mut length_m)?;
    assert_eq!(length_m, "1.50"); // metres
    let mut near_zero_m = String::new();
    write_fixed(-0.004_f64, 2, Mode::HalfEven, Reading::Exact, &mut near_zero_m)?;
    assert_eq!(near_zero_m, "-0.00");
    Ok(())
}
```

Python, with the same unit:

```python
from pyrmathrounding import write_fixed
assert write_fixed(1.5, 2, "half_even", "exact") == "1.50"  # metres
assert write_fixed(-0.004, 2, "half_even", "exact") == "-0.00"
```

## Inputs

| Name | Unit | Range | Outside range |
| --- | --- | --- | --- |
| `x` | Your unit | Finite `f32` or `f64` | Input error |
| `decimals` | Places | 0 through 1100 | Input error |
| `mode` | None | A `Mode` variant | Python rejects unknown names |
| `reading` | None | `Exact` or `Shortest` | Python rejects unknown names |
| `out` | Text | Rust `core::fmt::Write` writer | Write error if writer fails |

## Errors

Rust returns `InvalidInput` for invalid input; fix the named argument.
`Overflow` means digits do not fit the internal buffer.
If this occurs, report the input and requested precision.
These errors leave `out` unchanged.
`Write` can leave partial text; discard it and fix the output destination.
Python returns a string or raises `RoundingError` or `RoundingOverflowError`.

## Pitfalls

Do not round to a float first; that can cause a second rounding.
Zero places omits the decimal point; negative zero keeps its sign.
Subnormal values are valid; NaN and infinity are errors.
An `f32` input can give different text from an `f64` input.
The function writes no unit, currency sign or locale separator.
See [the specification](../../spec/write_fixed.yaml) for the limits.

## Related

[Function details](../pages/functions.md#write_fixed),
[scientific text](write-scientific-text.md), [guide index](index.md).
