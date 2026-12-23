package rounding

import (
	"errors"
	"math"
	"testing"
)

var allModes = []Mode{ModeHalfEven, ModeHalfUp, ModeHalfDown, ModeUp, ModeDown, ModeCeiling, ModeFloor}

var allReadings = []Reading{ReadingExact, ReadingShortest}

func TestRoundSignificantReplaysTheFixtures(t *testing.T) {
	rep := replayArgs(t, "round_significant", parseUint32, RoundSignificant[float32], RoundSignificant[float64])
	t.Logf("round_significant: %v", rep)
	if rep.rows != 2940 {
		t.Fatalf("%d rows, want 2940", rep.rows)
	}
	for _, r := range fixtureRows(t, "round_significant") {
		if r.args[0] != "f64" {
			t.Fatalf("float type %s", r.args[0])
		}
	}
	rep.finish(t)
}

func TestRoundSignificantInputRulesNameTheArgument(t *testing.T) {
	var in *InvalidInputError
	for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := RoundSignificant(x, 1, ModeHalfEven, ReadingExact)
		if !errors.As(err, &in) || in.Name != "x" {
			t.Errorf("x=%v: %v", x, err)
		}
	}
	for _, x := range []float64{0, math.Copysign(0, -1), 1, math.MaxFloat64} {
		_, err := RoundSignificant(x, 0, ModeHalfEven, ReadingShortest)
		if !errors.As(err, &in) || in.Name != "figures" {
			t.Errorf("x=%v: %v", x, err)
		}
	}
}

func mustSig[T Float](t *testing.T, x T, figures uint32, m Mode, r Reading) T {
	t.Helper()
	v, err := RoundSignificant(x, figures, m, r)
	if err != nil {
		t.Fatalf("RoundSignificant(%v, %d): %v", x, figures, err)
	}
	return v
}

func TestRoundSignificantZeroCarryAndLargePrecisions(t *testing.T) {
	for _, reading := range allReadings {
		for _, x := range []float64{0, math.Copysign(0, -1)} {
			if got := mustSig(t, x, 1, ModeUp, reading); math.Float64bits(got) != math.Float64bits(x) {
				t.Errorf("zero %v became %v", x, got)
			}
		}
		if got := mustSig(t, 9.99, 2, ModeHalfEven, reading); got != 10 {
			t.Errorf("9.99 = %v", got)
		}
		if got := mustSig(t, float32(-9.99), 2, ModeHalfEven, reading); got != -10 {
			t.Errorf("-9.99 = %v", got)
		}
		tiny := math.Float64frombits(1)
		for _, figures := range []uint32{309, 1000, 1074, 1400, math.MaxUint32} {
			if got := mustSig(t, math.MaxFloat64, figures, ModeDown, reading); got != math.MaxFloat64 {
				t.Errorf("max with %d figures = %v", figures, got)
			}
			if got := mustSig(t, tiny, figures, ModeHalfEven, reading); got != tiny {
				t.Errorf("tiny with %d figures = %v", figures, got)
			}
		}
	}
}

func TestIntegerRoundingIsIdempotentForBothFloatSizes(t *testing.T) {
	for _, mode := range allModes {
		for _, reading := range allReadings {
			for n := -160; n <= 160; n++ {
				x := float64(n) * 137
				single := float32(n) * 137
				for _, figures := range []uint32{1, 2, 3, 4, 5, 8, 16, 100, math.MaxUint32} {
					first := mustSig(t, x, figures, mode, reading)
					if got := mustSig(t, first, figures, mode, reading); got != first {
						t.Fatalf("f64 %v: %v then %v", x, first, got)
					}
					firstS := mustSig(t, single, figures, mode, reading)
					if got := mustSig(t, firstS, figures, mode, reading); got != firstS {
						t.Fatalf("f32 %v: %v then %v", single, firstS, got)
					}
				}
			}
		}
	}
}

func TestFiniteBitPatternsAndExtremePrecisionsDoNotPanic(t *testing.T) {
	bits := uint64(0x123456789abcdef0)
	figuresList := []uint32{1, 7, 17, 1100, math.MaxUint32}
	for range 256 {
		bits = bits*6364136223846793005 + 1
		x := math.Float64frombits(bits)
		single := math.Float32frombits(uint32(bits >> 32))
		for _, reading := range allReadings {
			for _, mode := range allModes {
				for _, figures := range figuresList {
					v, err := RoundSignificant(x, figures, mode, reading)
					checkTotal(t, isFinite(x), isFinite(v), err)
					w, err := RoundSignificant(single, figures, mode, reading)
					checkTotal(t, isFinite(single), isFinite(w), err)
				}
			}
		}
	}
}

// checkTotal checks that a result is finite, or an error of the allowed kind.
func checkTotal(t *testing.T, finiteIn, finiteOut bool, err error) {
	t.Helper()
	var in *InvalidInputError
	var ov *OverflowError
	switch {
	case err == nil:
		if !finiteIn || !finiteOut {
			t.Fatal("non-finite value accepted or returned")
		}
	case errors.As(err, &in):
		if finiteIn || in.Name != "x" {
			t.Fatalf("unexpected input error %v", err)
		}
	case errors.As(err, &ov):
		if ov.Function != "round_significant" {
			t.Fatalf("unexpected overflow %v", err)
		}
	default:
		t.Fatalf("unexpected error %v", err)
	}
}

func TestShortestNearestRoundingIsIdempotentAcrossBitPatterns(t *testing.T) {
	bits := uint64(0xfedcba9876543210)
	for range 512 {
		bits = bits*6364136223846793005 + 1
		x := math.Float64frombits(bits)
		single := math.Float32frombits(uint32(bits >> 32))
		for _, figures := range []uint32{1, 2, 4, 5, 7, 8, 16, 17, 100, math.MaxUint32} {
			if first, err := RoundSignificant(x, figures, ModeHalfEven, ReadingShortest); err == nil {
				if got := mustSig(t, first, figures, ModeHalfEven, ReadingShortest); got != first {
					t.Fatalf("f64 %v: %v then %v", x, first, got)
				}
			}
			if first, err := RoundSignificant(single, figures, ModeHalfEven, ReadingShortest); err == nil {
				if got := mustSig(t, first, figures, ModeHalfEven, ReadingShortest); got != first {
					t.Fatalf("f32 %v: %v then %v", single, first, got)
				}
			}
		}
	}
}

func TestExactDirectedRoundingReadsTheBinaryResultAgain(t *testing.T) {
	first := mustSig(t, 1.25, 2, ModeDown, ReadingExact)
	if first != 1.2 {
		t.Fatalf("first = %v", first)
	}
	if got := mustSig(t, first, 2, ModeDown, ReadingExact); got != 1.1 {
		t.Fatalf("second = %v", got)
	}
}
