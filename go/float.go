package rounding

import (
	"errors"
	"math"
	"strconv"
)

// The wrappers in this file convert a value to float64, call the standard
// library, and convert the result back to T. abs, negate, isNegative and
// isFinite give the exact bits of the Rust trait methods for float32 and
// float64: they clear or test one bit, or compare, so no rounding happens.
// parse uses strconv.ParseFloat, which rounds the decimal text correctly to
// the nearest value of the target size, also for float32 (it is not done in
// float64 first). The other helpers are not libm algorithms: is32 and epsilon
// are computed by arithmetic in T, and fromF64 is one conversion that rounds
// to nearest. Where float32 needs a computation, it runs in float64, so
// results agree with the Rust inside the fixture tolerances.

// is32 is true when T has the size of float32.
func is32[T Float]() bool {
	v := 16777216.0 // 2^24: the first float32 integer whose successor is not exact.
	return T(v)+1 == T(v)
}

// epsilon returns the distance from 1 to the next value of T.
func epsilon[T Float]() T {
	one := 1.0
	e := T(one)
	for T(one)+e/2 > T(one) {
		e /= 2
	}
	return e
}

// fromF64 converts v to T, as T::from_f64 does in the Rust code.
func fromF64[T Float](v float64) T {
	return T(v)
}

// isFinite is true when x is neither infinite nor NaN.
func isFinite[T Float](x T) bool {
	f := float64(x)
	return !math.IsInf(f, 0) && !math.IsNaN(f)
}

// isNegative is true when the sign bit is set.
func isNegative[T Float](x T) bool {
	return math.Signbit(float64(x))
}

// abs returns the absolute value.
func abs[T Float](x T) T {
	return T(math.Abs(float64(x)))
}

// negate returns the value with the other sign.
func negate[T Float](x T) T {
	return -x
}

// parse returns the value of a decimal text, rounded once to the nearest T.
// A text that is too large gives an infinity, as in the Rust code.
func parse[T Float](text string) (T, bool) {
	bits := 64
	if is32[T]() {
		bits = 32
	}
	v, err := strconv.ParseFloat(text, bits)
	if err != nil && !errors.Is(err, strconv.ErrRange) {
		return 0, false
	}
	return T(v), true
}
