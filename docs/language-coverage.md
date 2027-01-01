# Language coverage

Each language folder has the same functions as the C header in `capi/include/`.
Some languages show a function in another way: for example, one MATLAB function takes `single` and `double`.
A language can also lack a function for a technical reason. Each such case is a row in the table below, with its reason.
`tools/check_language_functions.py` compares the folders with the header, and the gate runs it.
A reason such as "later" fails the check. A row for a function that the folder has also fails the check.
`tools/language_gaps.txt` lists the functions that other tasks must still write.

| language | function | reason |
| --- | --- | --- |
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
| matlab | round_decimals_f32 | The one function `round_decimals` takes `single` and `double` and calls the `_f32` C function for `single`. |
| matlab | round_significant_f32 | The one function `round_significant` takes `single` and `double` and calls the `_f32` C function for `single`. |
| matlab | round_to_multiple_f32 | The one function `round_to_multiple` takes `single` and `double` and calls the `_f32` C function for `single`. |
| matlab | write_fixed_f32 | The one function `write_fixed` takes `single` and `double` and calls the `_f32` C function for `single`. |
| matlab | write_scientific_f32 | The one function `write_scientific` takes `single` and `double` and calls the `_f32` C function for `single`. |
| --- | round_to_multiple_i64 | The forms of this language come with its own task. |
| --- | round_to_multiple_ratio | The forms of this language come with its own task. |
| ada | round_to_multiple_i64 | The forms of this language come with its own task. |
| ada | round_to_multiple_ratio | The forms of this language come with its own task. |
| cobol | round_to_multiple_i64 | The forms of this language come with its own task. |
| cobol | round_to_multiple_ratio | The forms of this language come with its own task. |
| csharp | round_to_multiple_i64 | The forms of this language come with its own task. |
| csharp | round_to_multiple_ratio | The forms of this language come with its own task. |
| excel | round_to_multiple_i64 | The forms of this language come with its own task. |
| excel | round_to_multiple_ratio | The forms of this language come with its own task. |
| excel-xll | round_to_multiple_i64 | The forms of this language come with its own task. |
| excel-xll | round_to_multiple_ratio | The forms of this language come with its own task. |
| fortran | round_to_multiple_i64 | The forms of this language come with its own task. |
| fortran | round_to_multiple_ratio | The forms of this language come with its own task. |
| go | round_to_multiple_i64 | The forms of this language come with its own task. |
| go | round_to_multiple_ratio | The forms of this language come with its own task. |
| java | round_to_multiple_i64 | The forms of this language come with its own task. |
| java | round_to_multiple_ratio | The forms of this language come with its own task. |
| language | round_to_multiple_i64 | The forms of this language come with its own task. |
| language | round_to_multiple_ratio | The forms of this language come with its own task. |
| matlab | round_to_multiple_i64 | The forms of this language come with its own task. |
| matlab | round_to_multiple_ratio | The forms of this language come with its own task. |
| perl | round_to_multiple_i64 | The forms of this language come with its own task. |
| perl | round_to_multiple_ratio | The forms of this language come with its own task. |
| python | round_to_multiple_i64 | The forms of this language come with its own task. |
| python | round_to_multiple_ratio | The forms of this language come with its own task. |
| r | round_to_multiple_i64 | The forms of this language come with its own task. |
| r | round_to_multiple_ratio | The forms of this language come with its own task. |
| wasm | round_to_multiple_i64 | The forms of this language come with its own task. |
| wasm | round_to_multiple_ratio | The forms of this language come with its own task. |
