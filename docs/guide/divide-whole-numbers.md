# Divide whole numbers

Use `divide_rounded` to divide integers and round the quotient with a stated rule.
It uses the exact remainder without a float conversion.
The result has the unit of the numerator divided by the unit of the denominator.

## Example

Rust, for metres per equal section:

```rust
use ricemath_rounding::{divide_rounded, Mode};
fn main() -> Result<(), ricemath_rounding::Error> {
    let metres_per_section = divide_rounded(5_i64, 2_i64, Mode::HalfEven)?;
    assert_eq!(metres_per_section, 2);
    assert_eq!(divide_rounded(-5, 2, Mode::Floor)?, -3);
    assert!(divide_rounded(i64::MIN, -1, Mode::HalfEven).is_err());
    Ok(())
}
```

Python, with the same units:

```python
from pyrmathrounding import divide_rounded
assert divide_rounded(5, 2, "half_even") == 2  # metres per section
assert divide_rounded(-5, 2, "floor") == -3
```

## Inputs

| Name | Unit | Range | Outside range |
| --- | --- | --- | --- |
| `a` | Numerator unit | `i64::MIN` through `i64::MAX` | Python rejects it |
| `b` | Denominator unit | Same integer range, except zero | Input error for zero |
| `mode` | None | A `Mode` variant | Python rejects unknown names |

## Errors

Rust returns `InvalidInput` for zero `b`; choose a nonzero divisor.
`Overflow` occurs only for `i64::MIN` divided by -1.
Keep that quotient outside this integer API.
Python raises `RoundingError` or `RoundingOverflowError` for these cases.
Python also rejects integers outside the signed 64-bit range.

## Pitfalls

`HalfEven` sends a tie to an even quotient.
`Down` means toward zero; `Floor` means toward negative infinity.
The signs of both operands affect the quotient.
Zero numerators are valid when the divisor is nonzero.
There is no reading argument and no `f32` variant.
Do not convert large integers to a float before the call.
See [the specification](../../spec/divide_rounded.yaml) for the error rules.

## Related

[Function details](../pages/functions.md#divide_rounded),
[round to a step](round-to-a-step.md), [guide index](index.md).
