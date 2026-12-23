package rounding

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func replayDecimals(t testing.TB, f32 replayFunc[float32, int32], f64 replayFunc[float64, int32]) replayReport {
	t.Helper()
	return replayArgs(t, "round_decimals", parseInt32, f32, f64)
}

func TestRoundDecimalsReplaysTheFixtures(t *testing.T) {
	rep := replayDecimals(t, RoundDecimals[float32], RoundDecimals[float64])
	t.Logf("round_decimals: %v", rep)
	if rep.rows <= 6000 {
		t.Fatalf("only %d rows", rep.rows)
	}
	rep.finish(t)
}

func TestReplayFailsOnWrongResult(t *testing.T) {
	bad32 := scaled(1e-6, RoundDecimals[float32])
	bad64 := scaled(1e-6, RoundDecimals[float64])
	rec := &recorder{TB: t}
	replayDecimals(t, bad32, bad64).finish(rec)
	if len(rec.messages) != 1 || !strings.HasPrefix(rec.messages[0], "failed rows") {
		t.Fatalf("messages: %q", rec.messages)
	}
}

func TestReplayFailsOnTinyScale(t *testing.T) {
	// The check is exact: a factor 1 + 2^-40 changes the bits of a float64 result.
	bad64 := scaled(math.Pow(2, -40), RoundDecimals[float64])
	rep := replayDecimals(t, RoundDecimals[float32], bad64)
	if len(rep.failed) == 0 {
		t.Fatal("the replay accepted a wrong result")
	}
}

func TestRoundDecimalsInputRules(t *testing.T) {
	round := func(x float64, d int32) error {
		_, err := RoundDecimals(x, d, ModeHalfEven, ReadingExact)
		return err
	}
	cases := []struct {
		x    float64
		d    int32
		name string
	}{
		{math.NaN(), 0, "x"},
		{math.Inf(1), 0, "x"},
		{math.Inf(-1), 0, "x"},
		{1, 1101, "decimals"},
		{1, math.MinInt32, "decimals"},
		{1, -1101, "decimals"},
	}
	for _, c := range cases {
		var in *InvalidInputError
		err := round(c.x, c.d)
		if !errors.As(err, &in) || in.Name != c.name || !errors.Is(err, ErrInvalidInput) {
			t.Errorf("round(%v, %d) = %v, want invalid input %q", c.x, c.d, err, c.name)
		}
	}
	if err := round(1, 1100); err != nil {
		t.Errorf("round(1, 1100) = %v", err)
	}
	if err := round(1, -1100); err != nil {
		t.Errorf("round(1, -1100) = %v", err)
	}
}

func TestRoundDecimalsExamples(t *testing.T) {
	check := func(got float64, err error, want float64) {
		t.Helper()
		if err != nil || got != want {
			t.Errorf("got %v, %v, want %v", got, err, want)
		}
	}
	v, err := RoundDecimals(2.675, 2, ModeHalfUp, ReadingExact)
	check(v, err, 2.67)
	v, err = RoundDecimals(2.675, 2, ModeHalfUp, ReadingShortest)
	check(v, err, 2.68)
	v, err = RoundDecimals(1250.0, -2, ModeHalfEven, ReadingExact)
	check(v, err, 1200)
	if v, err := RoundDecimals(math.MaxFloat64, -308, ModeUp, ReadingShortest); !errors.Is(err, ErrOverflow) {
		t.Errorf("overflow: %v, %v", v, err)
	}
	if v, _ := RoundDecimals(math.Copysign(0, -1), 3, ModeUp, ReadingExact); !math.Signbit(v) {
		t.Error("sign of zero lost")
	}
}
