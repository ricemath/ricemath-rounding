# Language coverage

`tools/check_language_functions.py` compares the functions of `capi/include/` with each language folder.
The gate runs it. Each row below is an exception. A reason "not written yet" fails the check. A row for a
function that the folder has also fails the check.

| Language | Function | Other name or reason |
| --- | --- | --- |
| go | round_decimals_f32 | One generic function `RoundDecimals[T Float]` takes `float32` and `float64`. |
| go | round_significant_f32 | One generic function `RoundSignificant[T Float]` takes `float32` and `float64`. |
| go | round_to_multiple_f32 | One generic function `RoundToMultiple[T Float]` takes `float32` and `float64`. |
| go | write_fixed_f32 | One generic function `WriteFixed[T Float]` takes `float32` and `float64`. |
| go | write_scientific_f32 | One generic function `WriteScientific[T Float]` takes `float32` and `float64`. |
| ada | round_decimals_f32 | The package is generic over the float type: instantiate it with a 32-bit float. |
| ada | round_significant_f32 | The package is generic over the float type: instantiate it with a 32-bit float. |
| ada | round_to_multiple_f32 | The package is generic over the float type: instantiate it with a 32-bit float. |
| ada | write_fixed_f32 | The package is generic over the float type: instantiate it with a 32-bit float. |
| ada | write_scientific_f32 | The package is generic over the float type: instantiate it with a 32-bit float. |
| excel | round_decimals_f32 | An Excel number is a 64-bit double. There is no 32-bit cell type. |
| excel | round_significant_f32 | An Excel number is a 64-bit double. There is no 32-bit cell type. |
| excel | round_to_multiple_f32 | An Excel number is a 64-bit double. There is no 32-bit cell type. |
| excel | write_fixed_f32 | An Excel number is a 64-bit double. There is no 32-bit cell type. |
| excel | write_scientific_f32 | An Excel number is a 64-bit double. There is no 32-bit cell type. |
| excel-xll | round_decimals_f32 | An Excel number is a 64-bit double. The XLL has no `f32` function. |
| excel-xll | round_significant_f32 | An Excel number is a 64-bit double. The XLL has no `f32` function. |
| excel-xll | round_to_multiple_f32 | An Excel number is a 64-bit double. The XLL has no `f32` function. |
| excel-xll | write_fixed_f32 | An Excel number is a 64-bit double. The XLL has no `f32` function. |
| excel-xll | write_scientific_f32 | An Excel number is a 64-bit double. The XLL has no `f32` function. |
