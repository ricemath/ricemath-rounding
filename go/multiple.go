package rounding

import (
	"math"
	"math/big"
	"strconv"
	"strings"
)

// parts is a positive float as mantissa * base^exponent, with base 2 (exact
// reading) or 10 (shortest reading).
type parts struct {
	mantissa uint64
	exponent int
}

// split splits a positive finite float. It reports false when the text does
// not give a mantissa that fits in 64 bits.
func split[T Float](x T, reading Reading) (parts, bool) {
	if reading == ReadingExact {
		// Every float32 widens to float64 without a rounding.
		bits := math.Float64bits(float64(x))
		field := int((bits >> 52) & 0x7ff)
		fraction := bits & (1<<52 - 1)
		if field == 0 {
			return parts{mantissa: fraction, exponent: -1074}, true
		}
		return parts{mantissa: fraction | 1<<52, exponent: field - 1075}, true
	}
	size := 64
	if is32[T]() {
		size = 32
	}
	text := strconv.FormatFloat(float64(x), 'f', -1, size)
	point := strings.IndexByte(text, '.')
	if point < 0 {
		point = len(text)
	}
	digitText := strings.Replace(text, ".", "", 1)
	trimmed := strings.TrimLeft(digitText, "0")
	if trimmed == "" {
		return parts{}, false
	}
	end := len(strings.TrimRight(digitText, "0"))
	mantissa, err := strconv.ParseUint(digitText[len(digitText)-len(trimmed):end], 10, 64)
	if err != nil {
		return parts{}, false
	}
	return parts{mantissa: mantissa, exponent: point - end}, true
}

// scalePow multiplies v by base^count.
func scalePow(v *big.Int, base int64, count int) {
	p := new(big.Int).Exp(big.NewInt(base), big.NewInt(int64(count)), nil)
	v.Mul(v, p)
}

// multipleOf returns the float nearest to the rounded multiple of the sizes.
// It reports false when the result is not finite.
func multipleOf[T Float](x, step T, mode Mode, reading Reading) (T, bool) {
	exact := reading == ReadingExact
	a, okA := split(abs(x), reading)
	s, okS := split(step, reading)
	if !okA || !okS {
		return 0, false
	}
	top := new(big.Int).SetUint64(a.mantissa)
	bottom := new(big.Int).SetUint64(s.mantissa)
	scaled, count := top, a.exponent-s.exponent
	if count < 0 {
		scaled, count = bottom, -count
	}
	if exact {
		scaled.Lsh(scaled, uint(count))
	} else {
		scalePow(scaled, 10, count)
	}
	quotient, rest := new(big.Int).QuoRem(top, bottom, new(big.Int))
	zero := rest.Sign() == 0
	half := rest.Lsh(rest, 1).Cmp(bottom)
	if mode.increments(isNegative(x), quotient.Bit(0) == 1, half, zero) {
		quotient.Add(quotient, big.NewInt(1))
	}
	quotient.Mul(quotient, new(big.Int).SetUint64(s.mantissa))
	shift := s.exponent
	if exact {
		if shift >= 0 {
			quotient.Lsh(quotient, uint(shift))
			shift = 0
		} else {
			scalePow(quotient, 5, -shift)
		}
	}
	size, ok := parse[T](quotient.String() + "e" + strconv.Itoa(shift))
	if !ok || !isFinite(size) {
		return 0, false
	}
	return size, true
}

// RoundToMultiple rounds x to the nearest multiple of step with mode and
// reading: the result is the float nearest to round(x / step) * step. The
// quotient is a ratio of two decimal numbers (the exact binary values with
// ReadingExact, the shortest decimal texts with ReadingShortest) and the mode
// decides on that exact ratio with integer arithmetic, never with a float
// division. Zero keeps the sign of x, and so does a result that rounds to
// zero. The unit is the unit of x and step. The Rust function is
// round_to_multiple.
//
// It returns an InvalidInputError named "x" when x is not finite and one named
// "step" when step is not finite or not greater than zero. It returns an
// OverflowError when the result is too large for T.
func RoundToMultiple[T Float](x T, step T, mode Mode, reading Reading) (T, error) {
	if !isFinite(x) {
		return 0, &InvalidInputError{Name: "x", Reason: "must be finite"}
	}
	if !isFinite(step) || step <= 0 {
		return 0, &InvalidInputError{Name: "step", Reason: "must be finite and greater than zero"}
	}
	if abs(x) <= 0 {
		return x, nil
	}
	size, ok := multipleOf(x, step, mode, reading)
	if !ok {
		return 0, &OverflowError{Function: "round_to_multiple"}
	}
	if isNegative(x) {
		return negate(size), nil
	}
	return size, nil
}

// DivideRounded divides a by b and rounds the quotient to a whole number with
// mode. The decision uses the exact remainder; a tie is a remainder of exactly
// half of b. ModeUp goes away from zero, ModeDown toward zero, ModeCeiling
// toward positive and ModeFloor toward negative infinity. The result has the
// unit of a divided by the unit of b. The Rust function is divide_rounded.
//
// It returns an InvalidInputError named "b" when b is zero and an
// OverflowError when the result does not fit in int64: only MinInt64 / -1.
func DivideRounded(a int64, b int64, mode Mode) (int64, error) {
	if b == 0 {
		return 0, &InvalidInputError{Name: "b", Reason: "must not be zero"}
	}
	negative := (a < 0) != (b < 0)
	sizeA, sizeB := magnitude(a), magnitude(b)
	quotient, rest := sizeA/sizeB, sizeA%sizeB
	// The rest is less than sizeB, at most 2^63, so doubling it fits in uint64.
	half := 0
	switch twice := rest * 2; {
	case twice > sizeB:
		half = 1
	case twice < sizeB:
		half = -1
	}
	if mode.increments(negative, quotient%2 == 1, half, rest == 0) {
		quotient++
	}
	switch {
	case negative && quotient == 1<<63:
		return math.MinInt64, nil
	case quotient >= 1<<63:
		return 0, &OverflowError{Function: "divide_rounded"}
	case negative:
		return -int64(quotient & math.MaxInt64), nil
	}
	return int64(quotient & math.MaxInt64), nil
}

// magnitude returns |v| as uint64, also for MinInt64.
func magnitude(v int64) uint64 {
	if v < 0 {
		return uint64(-(v+1)&math.MaxInt64) + 1
	}
	return uint64(v & math.MaxInt64)
}
