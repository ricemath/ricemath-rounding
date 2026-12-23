package rounding

import (
	"bytes"
	"strconv"
)

// MaxDecimals is the largest number of decimal places, to the right or to the left of the point.
const MaxDecimals = 1100

// digitsSize is the room for one pad digit, 309 integer digits, 1074 fraction digits and an exponent.
const digitsSize = 1400

// digits holds the decimal digits of a value (ASCII) and the place of the decimal point.
type digits struct {
	text  []byte
	point int // index of the point in text; -1 when there is none.
}

// digitsOf returns the digits of size (not negative) with one 0 in front, for
// a carry. It reports false when the text does not fit in digitsSize.
func digitsOf[T Float](size T, reading Reading) (*digits, bool) {
	bits := 64
	if is32[T]() {
		bits = 32
	}
	precision := -1
	if reading == ReadingExact {
		precision = 1074
	}
	raw := strconv.FormatFloat(float64(size), 'f', precision, bits)
	if len(raw)+1 > digitsSize {
		return nil, false
	}
	d := &digits{text: append([]byte{'0'}, raw...), point: -1}
	if i := bytes.IndexByte(d.text, '.'); i >= 0 {
		d.point = i
		d.text = append(d.text[:i], d.text[i+1:]...)
	}
	return d, true
}

// pointAt returns the place of the decimal point, or the length when there is none.
func (d *digits) pointAt() int {
	if d.point < 0 {
		return len(d.text)
	}
	return d.point
}

// dropped returns the part from the digit cut against one half (-1, 0, 1),
// and whether that part is 0.
func (d *digits) dropped(cut int) (half int, zero bool) {
	first := byte('0')
	rest := false
	if cut < len(d.text) {
		first = d.text[cut]
		rest = bytes.ContainsFunc(d.text[cut+1:], func(r rune) bool { return r != '0' })
	}
	switch {
	case first > '5' || (first == '5' && rest):
		half = 1
	case first < '5':
		half = -1
	}
	return half, first == '0' && !rest
}

// increment adds 1 to the number that the first cut digits make.
func (d *digits) increment(cut int) {
	for i := cut - 1; i >= 0; i-- {
		if d.text[i] == '9' {
			d.text[i] = '0'
			continue
		}
		d.text[i]++
		return
	}
}

// significantStart returns the first nonzero digit and the place of the
// decimal point. It reports false when every digit is 0.
func (d *digits) significantStart() (first, point int, ok bool) {
	for i, c := range d.text {
		if c != '0' {
			return i, d.pointAt(), true
		}
	}
	return 0, 0, false
}

// roundDigits rounds the kept prefix and converts it to a float with the given
// exponent. A nil cut keeps no digit. It gives an OverflowError when the
// result is not finite.
func roundDigits[T Float](d *digits, x T, cut *int, exponent int, mode Mode, function string) (T, error) {
	if cut != nil && *cut >= len(d.text) {
		return x, nil
	}
	half, zero := -1, true // With no digit kept, the dropped part is less than one half.
	kept := 0
	if cut == nil {
		_, zero = d.dropped(0)
	} else {
		kept = *cut
		half, zero = d.dropped(kept)
	}
	odd := kept > 0 && d.text[kept-1]%2 == 1
	if kept == 0 {
		d.text = bytes.Repeat([]byte{'0'}, len(d.text))
	}
	kept = max(kept, 1)
	if mode.increments(isNegative(x), odd, half, zero) {
		d.increment(kept)
	}
	text := string(d.text[:kept]) + "e" + strconv.Itoa(exponent)
	size, ok := parse[T](text)
	if !ok || !isFinite(size) {
		return 0, &OverflowError{Function: function}
	}
	if isNegative(x) {
		return negate(size), nil
	}
	return size, nil
}

// RoundDecimals rounds x to decimals places after the decimal point. A
// negative decimals rounds to tens (-1), hundreds (-2) and so on. The result
// is the float nearest to the exact decimal result, and it keeps the sign of x
// when it is 0. Decimal places are in base ten; the unit is the unit of x.
//
// mode chooses the tie and direction rule; reading chooses whether x is read
// as its exact binary value or as its shortest decimal text.
//
// It returns an InvalidInputError named "x" when x is not finite, and one named
// "decimals" when decimals is outside -MaxDecimals..MaxDecimals. It returns an
// OverflowError when the result is not finite.
func RoundDecimals[T Float](x T, decimals int32, mode Mode, reading Reading) (T, error) {
	if !isFinite(x) {
		return 0, &InvalidInputError{Name: "x", Reason: "must be finite"}
	}
	if decimals < -MaxDecimals || decimals > MaxDecimals {
		return 0, &InvalidInputError{Name: "decimals", Reason: "must be from -1100 to 1100"}
	}
	const function = "round_decimals"
	d, ok := digitsOf(abs(x), reading)
	if !ok {
		return 0, &OverflowError{Function: function}
	}
	var cut *int
	if c := d.pointAt() + int(decimals); c >= 0 {
		cut = &c
	}
	return roundDigits(d, x, cut, -int(decimals), mode, function)
}
