package rounding

import (
	"errors"
	"io"
	"strconv"
	"strings"
	"testing"
)

type writeFunc func(float64, uint32, Mode, Reading, io.Writer) error

// allModes lists the seven modes.
var allModes = []Mode{ModeHalfEven, ModeHalfUp, ModeHalfDown, ModeUp, ModeDown, ModeCeiling, ModeFloor}

// failingWriter reports an error on each write.
type failingWriter struct{}

func (failingWriter) Write([]byte) (int, error) { return 0, errors.New("full") }

// replayFormat replays the rows of one format function: args x;decimals;mode;reading.
func replayFormat(t *testing.T, function string, write writeFunc) {
	t.Helper()
	rep := replayReport{}
	for _, r := range fixtureRows(t, function) {
		rep.rows++
		x, err := strconv.ParseFloat(r.args[0], 64)
		if err != nil {
			t.Fatal(err)
		}
		d, errD := parseUint32(r.args[1])
		m, errM := parseMode(r.args[2])
		rd, errR := parseReading(r.args[3])
		if e := errors.Join(errD, errM, errR); e != nil {
			t.Fatal(e)
		}
		var sb strings.Builder
		if err := write(x, d, m, rd, &sb); err != nil || sb.String() != r.value {
			rep.failed = append(rep.failed, r.args[0]+": want "+r.value+", got "+sb.String())
		}
	}
	t.Logf("%s: %s", function, rep)
	if rep.rows < 600 {
		t.Errorf("only %d rows", rep.rows)
	}
	rep.finish(t)
}

func TestWriteFixedReplaysTheFixtures(t *testing.T) {
	replayFormat(t, "format_fixed", WriteFixed[float64])
}

func TestWriteScientificReplaysTheFixtures(t *testing.T) {
	replayFormat(t, "format_scientific", WriteScientific[float64])
}

func TestWriteFixedTextReadsBackAsRoundDecimals(t *testing.T) {
	state := uint64(0x9E3779B97F4A7C15)
	for i := range uint32(4000) {
		state = state*6364136223846793005 + 1442695040888963407
		scale := float64(int(state>>59) - 8)
		mantissa := float64(int((state>>16)&0xFFFFF) - 524288)
		x := mantissa * pow10(scale) / 1000.0
		decimals := i % 9
		m := allModes[i%7]
		reading := ReadingExact
		if i%2 == 1 {
			reading = ReadingShortest
		}
		var text, sci strings.Builder
		if err := WriteFixed(x, decimals, m, reading, &text); err != nil {
			t.Fatal(err)
		}
		want, err := RoundDecimals(x, int32(decimals), m, reading)
		if err != nil {
			t.Fatal(err)
		}
		back, _ := strconv.ParseFloat(text.String(), 64)
		if back != want {
			t.Fatalf("%v %d %v: text %s, round %v", x, decimals, m, text.String(), want)
		}
		if _, frac, ok := strings.Cut(text.String(), "."); (len(frac) != int(decimals)) || (ok != (decimals > 0)) {
			t.Fatalf("places of %s", text.String())
		}
		if err := WriteScientific(x, decimals, m, reading, &sci); err != nil {
			t.Fatal(err)
		}
		digits, _, _ := strings.Cut(sci.String(), "e")
		if _, frac, _ := strings.Cut(digits, "."); len(frac) != int(decimals) {
			t.Fatalf("places of %s", sci.String())
		}
	}
}

// pow10 returns 10^n for a whole n.
func pow10(n float64) float64 {
	r := 1.0
	for range int(abs(n)) {
		r *= 10
	}
	if n < 0 {
		return 1 / r
	}
	return r
}

func TestWriteEdgeCases(t *testing.T) {
	fixed := func(x float64, d uint32, m Mode, r Reading) string {
		var sb strings.Builder
		if err := WriteFixed(x, d, m, r, &sb); err != nil {
			t.Fatal(err)
		}
		return sb.String()
	}
	sci := func(x float64, d uint32, m Mode, r Reading) string {
		var sb strings.Builder
		if err := WriteScientific(x, d, m, r, &sb); err != nil {
			t.Fatal(err)
		}
		return sb.String()
	}
	negZero := -1 / pow10(400) // -0
	cases := []struct{ got, want string }{
		{fixed(0, 2, ModeHalfEven, ReadingExact), "0.00"},
		{fixed(negZero, 1, ModeHalfEven, ReadingExact), "-0.0"},
		{fixed(9.99, 1, ModeHalfUp, ReadingExact), "10.0"},
		{fixed(0.5, 0, ModeHalfUp, ReadingExact), "1"},
		{fixed(2.675, 2, ModeHalfUp, ReadingShortest), "2.68"},
		{fixed(2.675, 2, ModeHalfUp, ReadingExact), "2.67"},
		{fixed(-0.004, 2, ModeHalfEven, ReadingExact), "-0.00"},
		{fixed(1e21, 0, ModeDown, ReadingShortest), "1000000000000000000000"},
		{sci(0, 2, ModeUp, ReadingExact), "0.00e0"},
		{sci(negZero, 0, ModeUp, ReadingExact), "-0e0"},
		{sci(9.99, 1, ModeHalfUp, ReadingExact), "1.0e1"},
		{sci(0.0999, 1, ModeHalfUp, ReadingExact), "1.0e-1"},
		{sci(1.797693134862315708145274237317043567981e308, 3, ModeDown, ReadingShortest), "1.797e308"},
		{sci(1234.5, 2, ModeHalfEven, ReadingExact), "1.23e3"},
	}
	for _, c := range cases {
		if c.got != c.want {
			t.Errorf("got %q, want %q", c.got, c.want)
		}
	}
	if got := sci(5e-324, 2, ModeDown, ReadingExact); !strings.HasSuffix(got, "e-324") {
		t.Errorf("smallest: %s", got)
	}
}

func TestWriteInputRulesAndNoPanic(t *testing.T) {
	var sb strings.Builder
	nan := 0.0
	nan /= nan
	inf := 1 / pow10(400) // 0, replaced below
	inf = 1 / inf
	check := func(err error, name string) {
		t.Helper()
		var in *InvalidInputError
		if !errors.As(err, &in) || in.Name != name || !errors.Is(err, ErrInvalidInput) {
			t.Errorf("want invalid input %q, got %v", name, err)
		}
	}
	check(WriteFixed(nan, 1, ModeUp, ReadingExact, &sb), "x")
	check(WriteScientific(inf, 1, ModeUp, ReadingExact, &sb), "x")
	check(WriteFixed(1.0, 1101, ModeUp, ReadingExact, &sb), "decimals")
	check(WriteScientific(1.0, 1<<32-1, ModeUp, ReadingExact, &sb), "decimals")
	if sb.Len() != 0 {
		t.Errorf("text written: %q", sb.String())
	}
	if err := WriteFixed(1.0, 2, ModeUp, ReadingExact, failingWriter{}); !errors.Is(err, ErrWrite) {
		t.Errorf("write error: %v", err)
	}
	if err := WriteScientific(1.0, 2, ModeUp, ReadingExact, failingWriter{}); !errors.Is(err, ErrWrite) {
		t.Errorf("write error: %v", err)
	}
	for _, x := range []float64{2.2250738585072014e-308, 5e-324, 1.7976931348623157e308, -1.7976931348623157e308, 1e-5} {
		for _, d := range []uint32{0, 1, 17, 1100} {
			sb.Reset()
			if err := WriteFixed(x, d, ModeHalfEven, ReadingExact, &sb); err != nil {
				t.Errorf("fixed %v %d: %v", x, d, err)
			}
			if err := WriteScientific(x, d, ModeHalfEven, ReadingShortest, &sb); err != nil {
				t.Errorf("scientific %v %d: %v", x, d, err)
			}
		}
	}
}
