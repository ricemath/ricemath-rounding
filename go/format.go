package rounding

import (
	"bytes"
	"io"
	"strconv"
)

// prepareDigits checks the arguments and makes the digits of |x|. The checks
// run in the order of the Rust function prepare: x, then decimals.
func prepareDigits[T Float](x T, decimals uint32, reading Reading) (*digits, error) {
	if !isFinite(x) {
		return nil, &InvalidInputError{Name: "x", Reason: "must be finite"}
	}
	if decimals > MaxDecimals {
		return nil, &InvalidInputError{Name: "decimals", Reason: "must be at most 1100"}
	}
	d, ok := digitsOf(abs(x), reading)
	if !ok {
		return nil, &OverflowError{Function: "format"}
	}
	return d, nil
}

// roundAt rounds the prefix of cut digits once. Digits after the cut are no
// longer used.
func (d *digits) roundAt(negative bool, cut int, mode Mode) {
	if cut >= len(d.text) {
		return
	}
	half, zero := d.dropped(cut)
	odd := cut > 0 && d.text[cut-1]%2 == 1
	if mode.increments(negative, odd, half, zero) {
		d.increment(cut)
	}
}

// part appends the digits text[from:to] that exist, then zeros up to width characters.
func (d *digits) part(buf *bytes.Buffer, from, to, width int) {
	end := min(to, len(d.text))
	n := 0
	if from < end {
		buf.Write(d.text[from:end])
		n = end - from
	}
	buf.Write(bytes.Repeat([]byte{'0'}, max(width-n, 0)))
}

// flush writes the text to out and reports a failure as a WriteError.
func flush(out io.Writer, buf *bytes.Buffer) error {
	if _, err := out.Write(buf.Bytes()); err != nil {
		return &WriteError{}
	}
	return nil
}

// WriteFixed writes x rounded to decimals places after the point, as fixed
// decimal text with trailing zeros: 1.5 with two places is "1.50". The text is
// the exact result of one rounding; the sign stays, also for "-0.00". With 0
// places there is no point. The unit is the unit of x. The Rust function is
// write_fixed.
//
// It returns an InvalidInputError named "x" when x is not finite and one named
// "decimals" when decimals is more than MaxDecimals; in both cases nothing is
// written. It returns an OverflowError when the digits do not fit the buffer
// and a WriteError when out reports an error.
func WriteFixed[T Float](x T, decimals uint32, mode Mode, reading Reading, out io.Writer) error {
	d, err := prepareDigits(x, decimals, reading)
	if err != nil {
		return err
	}
	places := int(decimals)
	point := d.pointAt()
	cut := point + places
	negative := isNegative(x)
	d.roundAt(negative, cut, mode)
	var buf bytes.Buffer
	if negative {
		buf.WriteByte('-')
	}
	first := max(point-1, 0)
	for i := 0; i < point && i < len(d.text); i++ {
		if d.text[i] != '0' {
			first = i
			break
		}
	}
	d.part(&buf, first, point, point-first)
	if places > 0 {
		buf.WriteByte('.')
		d.part(&buf, point, cut, places)
	}
	return flush(out, &buf)
}

// WriteScientific writes x rounded to decimals places after the first digit,
// as scientific text with trailing zeros and no plus sign or leading zeros in
// the exponent: 1.5 with two places is "1.50e0", and 0.05 with no place is
// "5e-2". The text is the exact result of one rounding; the sign stays. Zero is
// "0e0", "0.00e0" and so on. The Rust function is write_scientific.
//
// The errors are the same as those of WriteFixed.
func WriteScientific[T Float](x T, decimals uint32, mode Mode, reading Reading, out io.Writer) error {
	d, err := prepareDigits(x, decimals, reading)
	if err != nil {
		return err
	}
	places := int(decimals)
	negative := isNegative(x)
	first, point, found := d.significantStart()
	exponent := 0
	carried := false
	if found {
		exponent = point - first - 1
		d.roundAt(negative, first+places+1, mode)
		if first > 0 && d.text[first-1] != '0' {
			first--
			exponent++
			carried = true
		}
	}
	var buf bytes.Buffer
	if negative {
		buf.WriteByte('-')
	}
	switch {
	case !found:
		buf.WriteByte('0')
		writeZeroFraction(&buf, places)
	case carried:
		buf.WriteByte('1')
		writeZeroFraction(&buf, places)
	default:
		d.part(&buf, first, first+1, 1)
		if places > 0 {
			buf.WriteByte('.')
			d.part(&buf, first+1, first+1+places, places)
		}
	}
	buf.WriteString("e" + strconv.Itoa(exponent))
	return flush(out, &buf)
}

// writeZeroFraction writes a point and places zeros when places is not 0.
func writeZeroFraction(buf *bytes.Buffer, places int) {
	if places > 0 {
		buf.WriteByte('.')
		buf.Write(bytes.Repeat([]byte{'0'}, places))
	}
}
