package rounding

import "testing"

func TestModeAndReadingStrings(t *testing.T) {
	names := []string{"half_even", "half_up", "half_down", "up", "down", "ceiling", "floor"}
	for i, want := range names {
		if got := Mode(i).String(); got != want {
			t.Errorf("Mode(%d) = %q, want %q", i, got, want)
		}
		if m, err := parseMode(want); err != nil || m != Mode(i) {
			t.Errorf("parseMode(%q) = %v, %v", want, m, err)
		}
	}
	if got := Mode(9).String(); got != "Mode(9)" {
		t.Errorf("unknown mode = %q", got)
	}
	if ReadingExact.String() != "exact" || ReadingShortest.String() != "shortest" || Reading(5).String() != "Reading(5)" {
		t.Error("Reading strings")
	}
}

func TestModeIncrements(t *testing.T) {
	type in struct {
		neg, odd bool
		half     int
		zero     bool
	}
	cases := []struct {
		mode Mode
		in   in
		want bool
	}{
		{ModeHalfEven, in{false, true, 0, false}, true},
		{ModeHalfEven, in{false, false, 0, false}, false},
		{ModeHalfEven, in{false, false, 1, false}, true},
		{ModeHalfUp, in{false, false, 0, false}, true},
		{ModeHalfUp, in{false, false, -1, false}, false},
		{ModeHalfDown, in{false, true, 0, false}, false},
		{ModeHalfDown, in{false, false, 1, false}, true},
		{ModeUp, in{true, false, -1, false}, true},
		{ModeUp, in{true, false, -1, true}, false},
		{ModeDown, in{false, false, 1, false}, false},
		{ModeCeiling, in{false, false, -1, false}, true},
		{ModeCeiling, in{true, false, -1, false}, false},
		{ModeFloor, in{true, false, -1, false}, true},
		{ModeFloor, in{false, false, -1, false}, false},
		{Mode(99), in{false, false, 1, false}, false},
	}
	for _, c := range cases {
		if got := c.mode.increments(c.in.neg, c.in.odd, c.in.half, c.in.zero); got != c.want {
			t.Errorf("%v %+v = %v, want %v", c.mode, c.in, got, c.want)
		}
	}
}
