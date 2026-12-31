# Write scientific text

Use `write_scientific` to show a value as a decimal coefficient and an exponent.
The place count applies after the first digit of the coefficient.
Write the unit beside the returned text.

## Example

Rust, for a length in metres:

```rust
use ricemath_rounding::{write_scientific, Mode, Reading};
fn main() -> Result<(), ricemath_rounding::Error> {
    let mut length_m = String::new();
    write_scientific(1234.5_f64, 2, Mode::HalfEven, Reading::Exact, &mut length_m)?;
    assert_eq!(length_m, "1.23e3"); // metres
    let mut carried_m = String::new();
    write_scientific(9.99_f64, 1, Mode::HalfUp, Reading::Exact, &mut carried_m)?;
    assert_eq!(carried_m, "1.0e1");
    Ok(())
}
```

Python, with the same unit:

```python
from pyrmathrounding import write_scientific
assert write_scientific(1234.5, 2, "half_even", "exact") == "1.23e3"  # metres
assert write_scientific(9.99, 1, "half_up", "exact") == "1.0e1"
```

## Inputs

| Name | Unit | Range | Outside range |
| --- | --- | --- | --- |
| `x` | Your unit | Finite `f32` or `f64` | Input error |
| `decimals` | Coefficient places | 0 through 1100 | Input error |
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

The place count differs from the total number of significant figures.
A carry can increase the exponent, as in the example above.
Zero has exponent zero; negative zero keeps its sign.
The exponent has no plus sign or leading zeros.
Subnormal values are valid; NaN and infinity are errors.
An `f32` input can give different text from an `f64` input.
See [the specification](../../spec/write_scientific.yaml) for the limits.

## Related

[Function details](../pages/functions.md#write_scientific),
[significant figures](keep-significant-figures.md), [guide index](index.md).
