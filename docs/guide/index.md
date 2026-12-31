# Task guides

Each guide gives a complete Rust example and the same call in Python.
Use the [Rust installation page](../../README.md#install) or the
[Python installation page](../../python/README.md#install) first.

- [Round decimal places](round-decimal-places.md).
- [Keep significant figures](keep-significant-figures.md).
- [Round to a step](round-to-a-step.md).
- [Divide whole numbers](divide-whole-numbers.md).
- [Write fixed decimal text](write-fixed-decimal-text.md).
- [Write scientific text](write-scientific-text.md).

## Which function do I need?

| Question or other name | Guide and function |
| --- | --- |
| How do I round decimal places, tens or hundreds? | [Decimal places](round-decimal-places.md): `round_decimals` |
| How do I keep significant digits or sig figs? | [Significant figures](keep-significant-figures.md): `round_significant` |
| How do I snap to a grid, increment or step? | [Round to a step](round-to-a-step.md): `round_to_multiple` |
| How do I round an integer quotient without a float? | [Whole-number division](divide-whole-numbers.md): `divide_rounded` |
| How do I keep trailing zeros for display? | [Fixed text](write-fixed-decimal-text.md): `write_fixed` |
| How do I print exponential or scientific notation? | [Scientific text](write-scientific-text.md): `write_scientific` |
| How do I use banker's rounding? | Use `HalfEven` in the [decimal-place guide](round-decimal-places.md). |
| Why does a decimal tie round differently? | Compare readings in the [decimal-place guide](round-decimal-places.md). |

See [all functions and rounding modes](../pages/functions.md).
See [worked programs](../pages/examples.md) for more examples.
