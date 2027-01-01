# Go library

Languages: [Rust](../README.md) · [C](c-api.md) · [Go](go.md) · [Python](../python/README.md) · [JavaScript](../wasm/js/README.md) · [R](../r/README.md) · [Fortran](../fortran/README.md) · [COBOL](../cobol/README.md) · [Java](../java/README.md) · [C# and .NET](../csharp/README.md)

The Go package `rounding` uses the same rounding rules as the Rust library.
It is pure Go. It does not use cgo.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Types, modes, errors, `RoundDecimals` | done |
| 2 | `RoundSignificant` and the fixture replays | done |
| 3 | `WriteFixed`, `WriteScientific`, `RoundToMultiple`, `DivideRounded` | done |
| 4 | This document, the checked example, the README line | done |
| 5 | A cgo package over the C library | done |

## Use

- Module path: `ricemath.com/rounding`.
- Package name: `rounding`.
- Go 1.24 or newer. Standard library only.

Install the module:

```text
go get ricemath.com/rounding@v0.1.0
```

If the registry does not have this version, build it from the source: add a `replace` line to your `go.mod`:

```text
require ricemath.com/rounding v0.1.0
replace ricemath.com/rounding => ../ricemath-rounding/go
```

Then import it with `rounding "ricemath.com/rounding"`.

## API

An exported Go name does not start with the package name.
The doc comment of each Go function names the Rust function.

| Rust | Go | Unit |
| --- | --- | --- |
| `round_decimals` | `RoundDecimals` | decimal places (a negative number rounds to tens, hundreds, and so on) |
| `round_significant` | `RoundSignificant` | significant figures |
| `write_fixed` | `WriteFixed` | decimal places after the point |
| `write_scientific` | `WriteScientific` | decimal places after the first digit |
| `round_to_multiple` | `RoundToMultiple` | the unit of the step |
| `divide_rounded` | `DivideRounded` | whole numbers (`int64`) |
| `MAX_DECIMALS` | `MaxDecimals` | decimal places |
| `Mode` | `Mode` (`ModeHalfEven`, `ModeHalfUp`, `ModeHalfDown`, `ModeUp`, `ModeDown`, `ModeCeiling`, `ModeFloor`) | none |
| `Reading` | `Reading` (`ReadingExact`, `ReadingShortest`) | none |
| `Float` | `Float` | `float32` or `float64` |
| `Error::InvalidInput` | `InvalidInputError`, `ErrInvalidInput` | none |
| `Error::Length` | `LengthError`, `ErrLength` | none (Rust and Go both define it; no current rounding call creates it) |
| `Error::Overflow` | `OverflowError`, `ErrOverflow` | none |
| `Error::Write` | `WriteError`, `ErrWrite` | none |

The functions are generic. The type set `Float` holds `float32` and `float64`.

## Forms with uncertainty that are not in this language yet

| Rust | Reason |
| --- | --- |
| `round_decimals_u` | Not exported. The Go form comes with its own task. |
| `round_significant_u` | Not exported. The Go form comes with its own task. |
| `round_to_multiple_u` | Not exported. The Go form comes with its own task. |

## Errors

Each function returns an `error` as its last value.
Each error has a sentinel and a type.

| Sentinel | Type | Text (same as the Rust `Display`) |
| --- | --- | --- |
| `ErrInvalidInput` | `*InvalidInputError` | `name: reason` |
| `ErrLength` | `*LengthError` | `name: length found, expected expected` |
| `ErrOverflow` | `*OverflowError` | `function: the value does not fit` |
| `ErrWrite` | `*WriteError` | `the writer reported an error` |

Test the kind with `errors.Is`. Read the fields with `errors.As`.

## Results and bits

The Go functions take the steps of the Rust code.
But the transcendental functions of Go's `math` are not the libm algorithms.
Go also computes the `float32` ones in `float64`.
So a Go result can differ from the Rust result in the last bits.
Go results are not bit-identical to the Rust results.
The Go tests hold every result within the tolerance of each fixture row.
These are the same bounds as the Rust tests.

A product that feeds a sum is written `T(x*y) + z`.
So no architecture fuses it into an FMA.

## Tests

The Go tests replay the fixture files of `tests/fixtures/`.
The Go steps of `tools/gate.sh` run these commands:

- `gofumpt -l` and `goimports -l`: they print nothing.
- `go vet ./...`.
- `staticcheck ./...`.
- `golangci-lint run ./...` with `go/.golangci.yml`.
- `go test -race ./...`.
- Cross builds for linux/arm64, darwin/arm64, windows/amd64 and js/wasm.
- A build and `go vet` for big-endian linux/s390x.

`go/docs_test.go` keeps the example below equal to `go/example_test.go`.

## cgo package

- Import path: `ricemath.com/rounding/cgo`.
- Package name: `roundingcgo`.
- It needs cgo and a C compiler.

Build the static library first, from the repository root:

```sh
cargo build --release -p ricemath-rounding-capi
```

The package links `target/release/libricemath_rounding_capi.a`.
It gives the Rust results through the C library.
The names are those of package `rounding`, for `float64`.
The `float32` forms have the suffix `F32`, for example `RoundDecimalsF32`.
`Mode`, `Reading` and the error types are those of package `rounding`.
With `CGO_ENABLED=0` only the package comment is built.

The tests check that cgo and pure Go agree on every row of `tests/fixtures/values.tsv`.
Run the benchmarks with `cd go && go test -run '^$' -bench . ./cgo/`.
One run on an Intel Xeon E5-2699 v4 gave these results:

| Benchmark | ns/op |
| --- | --- |
| `BenchmarkWriteFixedGo` | 17890 |
| `BenchmarkWriteFixedCgo` | 12320 |
| `BenchmarkRoundDecimalsGo` | 21042 |
| `BenchmarkRoundDecimalsCgo` | 6401 |

Each benchmark uses the arguments of the first good row of its function.
Your numbers will differ.

Which package to choose:

- Use `rounding` by default. It is pure Go and cross-builds everywhere.
- Use `roundingcgo` when you need the exact Rust results, or the speed of the Rust code, and you accept cgo.

## Example

This code rounds with a negative number of places that is too large.
The first example returns the value 0:

```go
got, err := rounding.RoundDecimals(0.0, -309, rounding.ModeHalfEven, rounding.ReadingExact)
fmt.Printf("value %.10g, error %v\n", got, err)
```

This code reads an error:

```go
_, err := rounding.RoundDecimals(0.5, -309, rounding.ModeUp, rounding.ReadingExact)
var overflow *rounding.OverflowError
fmt.Printf("is overflow: %t\n", errors.Is(err, rounding.ErrOverflow))
if errors.As(err, &overflow) {
	fmt.Printf("function: %s\n", overflow.Function)
}
fmt.Println(err)
```

<!-- expected output of go/example_test.go -->

```text
value 0, error <nil>
is overflow: true
function: round_decimals
round_decimals: the value does not fit
```
