# Batch calls and SIMD

## Choice

The three plain f64 functions below return one number for each table row.
Their batch forms reduce the number of calls across a language boundary.
The scalar call defines every result bit. The batch code calls it once per row.
It does not fuse operations or reorder sums. It uses no SIMD kernel.

| Function | Batch call | SIMD candidate? | Reason |
|---|---|---|---|
| `round_decimals` | `round_decimals_batch` | No | It writes decimal digits, scans them, handles a carry, and parses the result. Its work has branches and variable digit counts. |
| `round_significant` | `round_significant_batch` | No | It finds the first nonzero decimal digit and rounds a digit string. This is not a fixed sequence of floating point operations. |
| `round_to_multiple` | `round_to_multiple_batch` | No | It uses fixed-storage large integers, shifts, division, and decimal conversion. The work depends on the input and reading. |

A fixed sequence of add, subtract, multiply, divide, and square root can suit SIMD.
A sum over an array can also suit SIMD, subject to the required sum order.
These three functions have neither form. Batching can still reduce binding overhead.
This run measured no speed. This page makes no speed claim.

`divide_rounded` returns an integer, so it is outside this f64 choice.
`write_fixed` and `write_scientific` write text, so they are outside it too.
The f32 and ratio forms are not plain f64 calls.

## Rust contract

Each batch function takes slices for `x`, its second argument, `mode`, and `reading`.
It writes into the caller's `out` slice. All five slices must have equal lengths.
Empty slices are valid. A length error leaves output unchanged.
`BatchError.index` is `None` for a length error.
Each failed row gets `f64::NAN`. All rows are processed.
The first failed row gives `BatchError.index = Some(index)` and its scalar `error`.
The functions need no allocation and work without the standard library.

## C contract

The C calls have the prefix `rm_rounding_` and the same batch names.
`rm_rounding_double_slice`, `rm_rounding_int_slice`, and `rm_rounding_uint_slice`
hold an input pointer and its length. `rm_rounding_double_output` holds a writable pointer
and its length. Mode and reading slices use the scalar ABI integer codes.
The final arguments are optional pointers to `failed` and `info`.
The status and detail describe the first failed row. `failed` holds its index.
On success or a slice error, `failed` is `SIZE_MAX`.
Null data is valid for an empty slice. A nonempty slice needs aligned storage.
Output and metadata must be disjoint from all inputs and from each other.
A length or null error leaves the result buffer unchanged.

## Python contract

Both `pyrmathrounding` and `pyrmathrounding_pure` have the Rust batch names.
The calls return `None`. The pure package uses its scalar functions for each row.
It uses only the Python standard library. Its batch calls do not cross a C boundary.
The native package owns `_buffers.py`.
The pure package loads that source in the checkout. It has no copied validator.
Its build commands ship that source as `_buffer_source.py` in wheels and source archives.
Both distributions remain self-contained. The pure package needs no native library.
Shared buffer tests check the same rules in both packages.
Pass one-dimensional double buffers for `x`, `step`, and `out`.
Any object with that buffer form is valid. It needs no NumPy dependency.
Read-only and strided inputs are valid. Output must be writable; it may be strided.
Native and explicit byte orders are valid, including ctypes double arrays.
Integer counts are sequences. Mode and reading are sequences of scalar names.
All sequences and buffers must have the same length.
Both adapters copy inputs before they process rows. This permits overlapping Python views.
It copies every output row back before it raises a scalar error.
The exception has the scalar fields and the first failed `index`.
A length or buffer-format error leaves output unchanged.

```python
from array import array
from pyrmathrounding import round_decimals_batch

x = array("d", [1.25, 2.5])
out = array("d", [0.0, 0.0])
round_decimals_batch(x, [1, 0], ["half_even"] * 2, ["exact"] * 2, out)
assert out.tolist() == [1.2, 2.0]
```
