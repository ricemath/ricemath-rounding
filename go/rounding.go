// Package rounding ports the Rust crate ricemath-rounding in this repository.
// It rounds float32 and float64 values to decimal places, significant figures,
// or multiples, and rounds integer division. It supports seven rounding modes,
// including banker's rounding, on exact binary values or shortest decimal text.
// Decimal places and significant figures use base ten; multiples use the units
// of the input value.
package rounding

// Version is the version of the Rust crate in this repository.
const Version = "0.0.0"

// Float is a float32 or float64 type, including named types.
type Float interface {
	~float32 | ~float64
}
