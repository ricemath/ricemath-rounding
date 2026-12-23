package rounding

// RoundSignificant rounds x to figures significant decimal digits with mode
// and reading. Leading zeros do not count. The result is the float nearest to
// the decimal result. Zero keeps its sign. A carry can add an integer digit.
// Every positive figures is valid; excess precision leaves x unchanged. The
// digits are in base ten; the unit is the unit of x.
//
// A second rounding with the same arguments changes nothing with
// ReadingShortest, with ModeHalfEven, ModeHalfUp or ModeHalfDown, and when the
// result is an exact decimal number. With ReadingExact and a directed mode
// (ModeUp, ModeDown, ModeCeiling, ModeFloor) it can change the result: 1.25 to
// two figures with ModeDown gives 1.2, and 1.2 is a little below 1.2 in binary,
// so the same call on it gives 1.1.
//
// It returns an InvalidInputError named "x" when x is not finite, and one named
// "figures" when figures is zero. It returns an OverflowError when the result
// is not finite.
func RoundSignificant[T Float](x T, figures uint32, mode Mode, reading Reading) (T, error) {
	if !isFinite(x) {
		return 0, &InvalidInputError{Name: "x", Reason: "must be finite"}
	}
	if figures == 0 {
		return 0, &InvalidInputError{Name: "figures", Reason: "must be positive"}
	}
	const function = "round_significant"
	d, ok := digitsOf(abs(x), reading)
	if !ok {
		return 0, &OverflowError{Function: function}
	}
	first, point, found := d.significantStart()
	if !found {
		return x, nil
	}
	// The buffer bounds each position. A larger precision cannot drop a digit.
	if uint64(figures) > uint64(len(d.text)) {
		return x, nil
	}
	cut := first + int(figures)
	return roundDigits(d, x, &cut, point-cut, mode, function)
}
