// Package roundingcgo is the optional cgo package of this repository. It calls
// the Rust code itself through the C library of capi/, so a Go user who needs
// the exact Rust results can have them.
//
// The package needs cgo, a C compiler, and the static library
// target/release/libricemath_rounding_capi.a. Build the library first with
// "cargo build --release -p ricemath-rounding-capi". With CGO_ENABLED=0 only
// this comment is built.
//
// It covers each Rust function that the C header declares: RoundDecimals,
// RoundSignificant, RoundToMultiple, WriteFixed, WriteScientific and
// DivideRounded. The functions that take a float have a float64 form and a
// float32 form with the suffix F32. DivideRounded takes integers only. The
// header declares all six Rust functions, so no Rust function stays in the
// pure Go package only. The types Mode and Reading and the error types are
// those of the pure Go package rounding.
//
// The pure Go package rounding is the default. Use this package only when you
// need the Rust results bit for bit.
package roundingcgo
