# Methods: uncertainty

## round_decimals_u

Call `round_decimals` with the measured value and the same settings.
Keep that result without another rounding, including the sign of zero.
For independent inputs, use `s² = sum ((df/dx_i) s_i)²`.
An input with zero standard deviation is not varied.
On a constant rounding region, `df/dx = 0`, so the local standard deviation is zero.
This estimate does not model a distribution that crosses a rounding boundary.
Use a distribution model or caller Monte Carlo for that case.

The supplied central difference method checks the left and right slopes.
It also checks two step widths. It tries eight widths, each one quarter of the previous width.
The first width is `0.001 * max(abs(x), s_x)`.
At a domain edge, it checks two one-sided widths.
A jump, a corner, or an infinite slope gives an unavailable error when the checks fail.
These finite probes are a numerical check, not a proof of differentiability.
The constants and the method come from the task's supplied algorithm.
No outside source is used.

A plain error is retained as `PropagationError::Plain`.
A slope error is retained as `PropagationError::Uncertain`.
The shared number core calculates `hypot` without allocation or a direct new dependency.
If a two-standard-deviation probe leaves the domain, the result has a `NearLimit` warning.

## round_significant_u

Use the same propagation as `round_decimals_u`, with `round_significant` as the plain function.
The number of figures, mode, and reading are exact settings.
On each constant rounding region the derivative is zero.
The plain value and errors retain their original rules.

## round_to_multiple_u

Use the same propagation, with `round_to_multiple` as the plain function.
Both `x` and `step` can have standard deviations. They must be independent.
On a region with a fixed integer multiplier `k`, the function is `k * step`.
Thus `df/dx = 0`, `df/dstep = k`, and `s = abs(k) * s_step`.
The tests compare the numerical result with this analytic derivative to relative error `1e-6`.
A step with no measurement uncertainty uses `Measured::exact`.
A nonpositive step gives the original plain error.
