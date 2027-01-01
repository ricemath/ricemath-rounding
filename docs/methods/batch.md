# Batch methods

## round_decimals_batch

For each row, call `round_decimals` with that row's inputs.
Copy each successful f64 result without arithmetic.
Write NaN for each error and retain the first index and scalar error.
Check every slice length before the first write. Require exact equality.
This defines the batch operation. No outside source is used.

## round_significant_batch

Use the same steps with `round_significant` as the scalar definition.

## round_to_multiple_batch

Use the same steps with `round_to_multiple` as the scalar definition.
