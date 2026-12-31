# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-rounding/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-rounding/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-rounding/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-rounding/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-rounding/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-rounding/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-rounding/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-rounding/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-rounding/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-rounding/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-rounding/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-rounding/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-rounding/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-rounding/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-rounding/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-rounding/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-rounding/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-rounding/blob/main/vb/README.md)









## In plain words

The Ada crate `ricemath_rounding` rounds a number in the way you choose. It tells you the rule.
It rounds to decimal places, to significant figures and to a multiple of a step.
It divides whole numbers with a rounding mode.
It writes a rounded number as fixed or scientific text.
It uses Ada 2022 and the Ada standard library only.

## Install

Install the crate:

```sh
alr with ricemath_rounding
```

If the registry does not have this version, build it from the source:

```sh
cd ada
alr build
```

## Quick start

This program shows the main functions and one error.
An error is a value. Read `Ok` before you use `Value`.

```ada
with Ada.Text_IO;
with Ricemath_Rounding;
with Ricemath_Rounding.Decimals;
with Ricemath_Rounding.Figures;
with Ricemath_Rounding.Float_Helpers;
with Ricemath_Rounding.Format;
with Ricemath_Rounding.Multiple;

procedure Rounding_Example is
   use Ricemath_Rounding;

   package Helpers is new Float_Helpers (Long_Float);
   package Places is new Decimals (Long_Float, Helpers);
   package Digits_Of is new Figures (Long_Float, Helpers, Places);
   package Text is new Format (Long_Float, Helpers, Places);
   package Steps is new Multiple (Long_Float, Helpers, Places);

   Buffer : String (1 .. 64);
   Status : Text.Status;

   --  Prints a float result with 4 decimal places, or its error.
   procedure Show (Label : String; Item : Places.Result) is
   begin
      if Item.Ok then
         Text.Write_Fixed
           (Item.Value, 4, Half_Even, Shortest, Buffer, Status);
         Ada.Text_IO.Put_Line
           (Label & ": " & Buffer (1 .. Status.Length));
      else
         Ada.Text_IO.Put_Line (Label & ": " & Message (Item.Failure));
      end if;
   end Show;
begin
   Show ("round_decimals", Places.Round_Decimals (2.675, 2, Half_Up, Shortest));
   Show
     ("round_significant",
      Digits_Of.Round_Significant (0.012345, 3, Half_Even, Shortest));
   Show
     ("round_to_multiple",
      Steps.Round_To_Multiple (2.37, 0.25, Half_Even, Shortest));
   Text.Write_Fixed (2.675, 2, Half_Up, Exact, Buffer, Status);
   Ada.Text_IO.Put_Line ("write_fixed: " & Buffer (1 .. Status.Length));
   Text.Write_Scientific (12345.0, 2, Half_Even, Shortest, Buffer, Status);
   Ada.Text_IO.Put_Line ("write_scientific: " & Buffer (1 .. Status.Length));
   declare
      Quotient : constant Steps.Whole_Result :=
        Steps.Divide_Rounded (7, 2, Half_Even);
   begin
      Ada.Text_IO.Put_Line
        ("divide_rounded: " & Image (Natural (Quotient.Value)));
   end;
   Show ("error", Places.Round_Decimals (1.0, 2000, Half_Even, Exact));
end Rounding_Example;
```

It prints:

```text
round_decimals: 2.6800
round_significant: 0.0123
round_to_multiple: 2.2500
write_fixed: 2.67
write_scientific: 1.23e4
divide_rounded: 4
error: decimals: must be from -1100 to 1100
```

## Functions

Each function is in a generic package. Instantiate `Float_Helpers`, then `Decimals`, then the others.
Use `Float` or `Long_Float` as `Real`.

### Round_Decimals

**In plain words:** Rounds a number to a chosen count of decimal places. A negative count rounds to tens, hundreds and so on.

**Call:**

```ada
function Round_Decimals
  (X : Real; Decimals : Integer; Rule : Mode; How : Reading)
   return Result;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| ``X`` | `Real` | unit of the value | The number to round. | Finite (not infinite, not NaN). |
| ``Decimals`` | `Integer` | decimal places | Places after the point. A negative number counts to the left. | -1100 to 1100. |
| ``Rule`` | `Mode` | none | How a tie and a dropped part are treated. | Seven modes. |
| ``How`` | `Reading` | none | `Exact` uses the exact binary value. `Shortest` uses the shortest decimal text. | `Exact` or `Shortest`. |

**Result:** A `Result`. When `Ok` is true, `Value` is the float nearest to the rounded decimal number. Zero keeps its sign.

**Errors:** The call raises no exception. It returns an error value.

| Error | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input` "x" | `X` is not finite. | Pass a finite number. |
| `Invalid_Input` "decimals" | `Decimals` is outside the limits. | Use -1100 to 1100. |
| `Overflow` | The result does not fit. | Use a smaller value or fewer places. |

**Example:**

```ada
Show ("round_decimals", Places.Round_Decimals (2.675, 2, Half_Up, Shortest));
```

Printed output:

```text
round_decimals: 2.6800
```

**Method:** The function writes the decimal digits of `X`, cuts them at the place, lets the mode decide whether to add one, and converts the digits back to a float.

### Round_Significant

**In plain words:** Rounds a number to a chosen count of significant figures. Use it to keep only the digits that mean something.

**Call:**

```ada
function Round_Significant
  (X : Real; Figures : Interfaces.Unsigned_32; Rule : Mode; How : Reading)
   return Places.Result;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| ``X`` | `Real` | unit of the value | The number to round. | Finite (not infinite, not NaN). |
| ``Figures`` | `Unsigned_32` | significant digits | Digits counted from the first nonzero digit. | 1 or more. |
| ``Rule`` | `Mode` | none | How a tie and a dropped part are treated. | Seven modes. |
| ``How`` | `Reading` | none | `Exact` uses the exact binary value. `Shortest` uses the shortest decimal text. | `Exact` or `Shortest`. |

**Result:** A `Places.Result`. A carry can add a digit: 9.99 to two figures gives 10. A larger `Figures` than the digits leaves `X` unchanged.

**Errors:** The call raises no exception. It returns an error value.

| Error | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input` "x" | `X` is not finite. | Pass a finite number. |
| `Invalid_Input` "figures" | `Figures` is 0. | Use 1 or more. |
| `Overflow` | The result does not fit. | Use a smaller value or fewer places. |

**Example:**

```ada
Show
  ("round_significant",
   Digits_Of.Round_Significant (0.012345, 3, Half_Even, Shortest));
```

Printed output:

```text
round_significant: 0.0123
```

**Method:** The function finds the first nonzero digit, cuts after `Figures` digits, and lets the mode decide whether to add one.

### Round_To_Multiple

**In plain words:** Rounds a number to the nearest multiple of a step, such as 0.25 or 0.05.

**Call:**

```ada
function Round_To_Multiple
  (X : Real; Step : Real; Rule : Mode; How : Reading)
   return Places.Result;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| ``X`` | `Real` | unit of the value | The number to round. | Finite (not infinite, not NaN). |
| ``Step`` | `Real` | unit of `X` | The step. | Finite and greater than 0. |
| ``Rule`` | `Mode` | none | How a tie and a dropped part are treated. | Seven modes. |
| ``How`` | `Reading` | none | `Exact` uses the exact binary value. `Shortest` uses the shortest decimal text. | `Exact` or `Shortest`. |

**Result:** A `Places.Result` with the float nearest to the multiple. Zero keeps the sign of `X`.

**Errors:** The call raises no exception. It returns an error value.

| Error | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input` "x" | `X` is not finite. | Pass a finite number. |
| `Invalid_Input` "step" | `Step` is not finite or not above 0. | Use a positive finite step. |
| `Overflow` | The result does not fit. | Use a smaller value or fewer places. |

**Example:**

```ada
Show
  ("round_to_multiple",
   Steps.Round_To_Multiple (2.37, 0.25, Half_Even, Shortest));
```

Printed output:

```text
round_to_multiple: 2.2500
```

**Method:** The function divides the two decimal numbers with big integers, never with a float division, and applies the mode to the exact remainder.

### Divide_Rounded

**In plain words:** Divides one whole number by another and rounds the quotient with a mode. It uses no float.

**Call:**

```ada
function Divide_Rounded
  (A : Whole; B : Whole; Rule : Mode) return Whole_Result;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| ``A`` | `Whole` (`Integer_64`) | none | The dividend. | Any. |
| ``B`` | `Whole` | none | The divisor. | Not 0. |
| ``Rule`` | `Mode` | none | How a tie and a dropped part are treated. | Seven modes. |

**Result:** A `Whole_Result`. When `Ok` is true, `Value` is the rounded quotient.

**Errors:** The call raises no exception. It returns an error value.

| Error | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input` "b" | `B` is 0. | Use a divisor that is not 0. |
| `Overflow` | `Whole'First / -1` does not fit. | Avoid this pair. |

**Example:**

```ada
Quotient : constant Steps.Whole_Result :=
  Steps.Divide_Rounded (7, 2, Half_Even);
```

Printed output:

```text
divide_rounded: 4
```

**Method:** The function takes the exact remainder. A tie is a remainder of exactly half of `B`.

### Write_Fixed

**In plain words:** Writes a rounded number as fixed decimal text with trailing zeros, such as `1.50`.

**Call:**

```ada
procedure Write_Fixed
  (X : Real; Decimals : Interfaces.Unsigned_32; Rule : Mode;
   How : Reading; Buffer : out String; Result : out Status);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| ``X`` | `Real` | unit of the value | The number to round. | Finite (not infinite, not NaN). |
| ``Decimals`` | `Unsigned_32` | decimal places | Places after the point. | 0 to 1100. |
| ``Rule`` | `Mode` | none | How a tie and a dropped part are treated. | Seven modes. |
| ``How`` | `Reading` | none | `Exact` uses the exact binary value. `Shortest` uses the shortest decimal text. | `Exact` or `Shortest`. |
| ``Buffer`` | `String` | characters | Receives the text from `Buffer'First`. | Long enough for the text. |

**Result:** `Result.Length` is the number of characters written. The sign stays, also for `-0.00`.

**Errors:** The call raises no exception. It returns an error value.

| Error | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input` "x" | `X` is not finite. | Pass a finite number. |
| `Invalid_Input` "decimals" | `Decimals` is more than 1100. | Use 1100 or less. |
| `Overflow` | The digits do not fit. | Use fewer places. |
| `Write` | `Buffer` is too short. | Pass a longer buffer. |

**Example:**

```ada
Text.Write_Fixed (2.675, 2, Half_Up, Exact, Buffer, Status);
```

Printed output:

```text
write_fixed: 2.67
```

**Method:** The function rounds once, then writes the digits.

### Write_Scientific

**In plain words:** Writes a rounded number in scientific notation, such as `1.23e4`.

**Call:**

```ada
procedure Write_Scientific
  (X : Real; Decimals : Interfaces.Unsigned_32; Rule : Mode;
   How : Reading; Buffer : out String; Result : out Status);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| ``X`` | `Real` | unit of the value | The number to round. | Finite (not infinite, not NaN). |
| ``Decimals`` | `Unsigned_32` | decimal places | Places after the first digit. | 0 to 1100. |
| ``Rule`` | `Mode` | none | How a tie and a dropped part are treated. | Seven modes. |
| ``How`` | `Reading` | none | `Exact` uses the exact binary value. `Shortest` uses the shortest decimal text. | `Exact` or `Shortest`. |
| ``Buffer`` | `String` | characters | Receives the text from `Buffer'First`. | Long enough for the text. |

**Result:** `Result.Length` is the number of characters written. Zero is `0e0`.

**Errors:** The call raises no exception. It returns an error value.

| Error | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input` "x" | `X` is not finite. | Pass a finite number. |
| `Invalid_Input` "decimals" | `Decimals` is more than 1100. | Use 1100 or less. |
| `Overflow` | The digits do not fit. | Use fewer places. |
| `Write` | `Buffer` is too short. | Pass a longer buffer. |

**Example:**

```ada
Text.Write_Scientific (12345.0, 2, Half_Even, Shortest, Buffer, Status);
```

Printed output:

```text
write_scientific: 1.23e4
```

**Method:** The function rounds once after the first digit, then writes the digits and the exponent.

## Errors

No function raises an exception. An `Error` value has a `Kind`:

| Kind | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input` | An argument is not allowed. | Read the name and the reason. |
| `Length` | A length is wrong. | Use the expected length. |
| `Overflow` | The result does not fit. | Use a smaller value. |
| `Write` | A buffer is too short. | Pass a longer buffer. |

`Message (Item)` gives the text of the error.

## Number types

- `Real` is `Float` or `Long_Float`.
- A whole number is `Integer_64`.
- A count of places is `Integer` or `Unsigned_32`.

## Accuracy

A rounded float is the float nearest to the rounded decimal number.
The text functions give the exact digits.
The tests replay the fixtures of `tests/fixtures/`.

## Release notes

Version 0.1.0: the first version. All six functions are ported.

## Help

Write to info@ricemath.com. The page https://ricemath.com/rounding has the rules and examples.

## Technical notes

- `Decimals` rounds on exact decimal digits.
- `Multiple` uses a buffer of 6144 bits.
- `ada/tests/src/doc_checks.adb` keeps the code and the output above equal to `ada/examples/rounding_example.adb`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-rounding/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
