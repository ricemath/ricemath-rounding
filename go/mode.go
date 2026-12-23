package rounding

import "fmt"

// Mode says what to do with a value that is between two results.
type Mode int

// The rounding modes.
const (
	// ModeHalfEven goes to the nearest result; a tie goes to the even digit (banker's rounding).
	ModeHalfEven Mode = iota
	// ModeHalfUp goes to the nearest result; a tie goes away from 0 (the school rule).
	ModeHalfUp
	// ModeHalfDown goes to the nearest result; a tie goes toward 0.
	ModeHalfDown
	// ModeUp goes away from 0.
	ModeUp
	// ModeDown goes toward 0.
	ModeDown
	// ModeCeiling goes toward positive infinity.
	ModeCeiling
	// ModeFloor goes toward negative infinity.
	ModeFloor
)

// String returns the name of the mode, for example "half_even". An unknown
// value gives "Mode(n)". It cannot fail.
func (m Mode) String() string {
	switch m {
	case ModeHalfEven:
		return "half_even"
	case ModeHalfUp:
		return "half_up"
	case ModeHalfDown:
		return "half_down"
	case ModeUp:
		return "up"
	case ModeDown:
		return "down"
	case ModeCeiling:
		return "ceiling"
	case ModeFloor:
		return "floor"
	}
	return fmt.Sprintf("Mode(%d)", int(m))
}

// Reading says which decimal number a binary float stands for.
type Reading int

// The two readings.
const (
	// ReadingExact reads the exact binary value: 2.675 is a little less than 2.675.
	ReadingExact Reading = iota
	// ReadingShortest reads the shortest decimal text that gives the same float: 2.675 is 2.675.
	ReadingShortest
)

// String returns "exact" or "shortest". An unknown value gives "Reading(n)".
// It cannot fail.
func (r Reading) String() string {
	switch r {
	case ReadingExact:
		return "exact"
	case ReadingShortest:
		return "shortest"
	}
	return fmt.Sprintf("Reading(%d)", int(r))
}

// increments is true when the kept digits go up by one unit in size. odd: the
// last kept digit is odd; half: the dropped part against one half (-1, 0 or
// 1); zero: the dropped part is 0. An unknown mode never increments.
func (m Mode) increments(negative, odd bool, half int, zero bool) bool {
	switch m {
	case ModeHalfEven:
		return half > 0 || (half == 0 && odd)
	case ModeHalfUp:
		return half >= 0
	case ModeHalfDown:
		return half > 0
	case ModeUp:
		return !zero
	case ModeDown:
		return false
	case ModeCeiling:
		return !zero && !negative
	case ModeFloor:
		return !zero && negative
	}
	return false
}
