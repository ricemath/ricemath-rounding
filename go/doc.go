// Package rounding rounds decimal numbers with a rule that you choose.
//
// The package rounds float32 and float64 values to decimal places, to
// significant figures, or to a multiple of a step. It also divides integers
// with a rounding mode, and it writes a rounded value as fixed or scientific
// text. It has seven rounding modes, including banker's rounding, and two
// readings: the exact binary value, or the shortest decimal text. Decimal
// places and significant figures use base ten. Multiples use the units of the
// input value. The package uses only the Go standard library.
//
// Example:
//
//	got, err := rounding.RoundDecimals(2.675, 2, rounding.ModeHalfEven, rounding.ReadingExact)
//
// The functions are listed in docs/go.md, each with its errors and a checked
// example. The module path is ricemath.com/rounding.
package rounding
