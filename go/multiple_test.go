package rounding

import (
	"errors"
	"io/fs"
	"math"
	"math/big"
	"os"
	"reflect"
	"regexp"
	"runtime"
	"slices"
	"strconv"
	"strings"
	"testing"
)

func TestRoundToMultipleReplaysTheFixtures(t *testing.T) {
	rep := replayReport{}
	for _, r := range fixtureRows(t, "round_to_multiple") {
		rep.rows++
		if r.args[0] != "f64" {
			t.Fatalf("float type %s", r.args[0])
		}
		x, _ := strconv.ParseFloat(r.args[1], 64)
		step, _ := strconv.ParseFloat(r.args[2], 64)
		m, errM := parseMode(r.args[3])
		rd, errR := parseReading(r.args[4])
		if err := errors.Join(errM, errR); err != nil {
			t.Fatal(err)
		}
		got, err := RoundToMultiple(x, step, m, rd)
		rel, same := checkValue(got, r.value)
		rep.worst = max(rep.worst, rel)
		if err != nil || !same {
			rep.failed = append(rep.failed, strings.Join(r.args, ";")+": want "+r.value+", got "+strconv.FormatFloat(got, 'g', -1, 64))
		}
	}
	t.Logf("round_to_multiple: %s", rep)
	rep.finish(t)
}

func TestDivideRoundedReplaysTheFixtures(t *testing.T) {
	rep := replayReport{}
	for _, r := range fixtureRows(t, "divide_rounded") {
		rep.rows++
		a, errA := strconv.ParseInt(r.args[0], 10, 64)
		b, errB := strconv.ParseInt(r.args[1], 10, 64)
		m, errM := parseMode(r.args[2])
		want, errW := strconv.ParseInt(r.value, 10, 64)
		if err := errors.Join(errA, errB, errM, errW); err != nil {
			t.Fatal(err)
		}
		if got, err := DivideRounded(a, b, m); err != nil || got != want {
			rep.failed = append(rep.failed, strings.Join(r.args, ";")+": want "+r.value+", got "+strconv.FormatInt(got, 10))
		}
	}
	t.Logf("divide_rounded: %s", rep)
	rep.finish(t)
}

func wantInvalid(t *testing.T, err error, name string) {
	t.Helper()
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != name {
		t.Errorf("want invalid input %q, got %v", name, err)
	}
}

func TestRoundToMultipleInputRulesNameTheArgument(t *testing.T) {
	for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := RoundToMultiple(x, 1, ModeHalfEven, ReadingExact)
		wantInvalid(t, err, "x")
	}
	for _, step := range []float64{0, math.Copysign(0, -1), -1, math.NaN(), math.Inf(1)} {
		for _, rd := range []Reading{ReadingExact, ReadingShortest} {
			_, err := RoundToMultiple(1, step, ModeHalfEven, rd)
			wantInvalid(t, err, "step")
		}
	}
	_, err := DivideRounded(5, 0, ModeUp)
	wantInvalid(t, err, "b")
	for _, m := range allModes {
		if v, err := DivideRounded(math.MinInt64, 1, m); err != nil || v != math.MinInt64 {
			t.Errorf("min/1: %v %v", v, err)
		}
		var o *OverflowError
		if _, err := DivideRounded(math.MinInt64, -1, m); !errors.As(err, &o) || o.Function != "divide_rounded" {
			t.Errorf("min/-1: %v", err)
		}
		if _, err := DivideRounded(math.MinInt64, math.MinInt64, m); err != nil {
			t.Error(err)
		}
		if _, err := DivideRounded(math.MaxInt64, math.MinInt64, m); err != nil {
			t.Error(err)
		}
	}
}

func TestRoundToMultipleZeroKeepsItsSignAndOverflowIsAnError(t *testing.T) {
	negZero := math.Copysign(0, -1)
	for _, rd := range []Reading{ReadingExact, ReadingShortest} {
		for _, x := range []float64{0, negZero} {
			got, err := RoundToMultiple(x, 0.5, ModeUp, rd)
			if err != nil || math.Float64bits(got) != math.Float64bits(x) {
				t.Errorf("zero %v: %v %v", x, got, err)
			}
		}
		if got, err := RoundToMultiple(-0.3, 5, ModeDown, rd); err != nil || !math.Signbit(got) || got != 0 {
			t.Errorf("-0.3 down: %v %v", got, err)
		}
		if got, err := RoundToMultiple(math.MaxFloat64, math.MaxFloat64, ModeUp, rd); err != nil || got != math.MaxFloat64 {
			t.Errorf("max/max: %v %v", got, err)
		}
		var o *OverflowError
		if _, err := RoundToMultiple(math.MaxFloat64, 1e308, ModeUp, rd); !errors.As(err, &o) || o.Function != "round_to_multiple" {
			t.Errorf("overflow: %v", err)
		}
		tiny := math.SmallestNonzeroFloat64
		if got, err := RoundToMultiple(tiny, tiny, ModeUp, rd); err != nil || got != tiny {
			t.Errorf("tiny: %v %v", got, err)
		}
		if got, err := RoundToMultiple(math.MaxFloat64, tiny, ModeDown, rd); err != nil || got != math.MaxFloat64 {
			t.Errorf("max/tiny: %v %v", got, err)
		}
		if got, err := RoundToMultiple(tiny, math.MaxFloat64, ModeDown, rd); err != nil || got != 0 {
			t.Errorf("tiny/max: %v %v", got, err)
		}
		if got, err := RoundToMultiple(float32(1.5), 0.5, ModeDown, rd); err != nil || got != 1.5 {
			t.Errorf("f32: %v %v", got, err)
		}
	}
}

func TestRoundToMultipleReadingsDifferWhereTheyShould(t *testing.T) {
	check := func(got float64, err error, want float64) {
		t.Helper()
		if err != nil || got != want {
			t.Errorf("got %v, %v, want %v", got, err, want)
		}
	}
	v, err := RoundToMultiple(0.3, 0.1, ModeDown, ReadingExact)
	check(v, err, 0.2)
	v, err = RoundToMultiple(0.3, 0.1, ModeDown, ReadingShortest)
	check(v, err, 0.3)
	w, err := RoundToMultiple(float32(0.7), 0.1, ModeDown, ReadingExact)
	check(float64(w), err, float64(float32(0.6)))
	w, err = RoundToMultiple(float32(0.7), 0.1, ModeDown, ReadingShortest)
	check(float64(w), err, float64(float32(0.7)))
}

func TestRoundToMultipleEachResultIsWithinOneStepOfX(t *testing.T) {
	bits := uint64(0x123456789abcdef0)
	next := func() uint64 {
		bits = bits*6364136223846793005 + 1
		return bits >> 8
	}
	for range 400 {
		sign := (next() & 1) << 63
		x := math.Float64frombits(sign | ((next()%80 + 1000) << 52) | (next() & (1<<52 - 1)))
		step := math.Float64frombits(((next()%80 + 1000) << 52) | (next() & (1<<52 - 1)))
		single := math.Float32frombits(uint32(next()&0x7fff) | 0x3f800000)
		step32 := math.Float32frombits(uint32(next()&0x7fff) | 0x3e800000)
		for _, rd := range []Reading{ReadingExact, ReadingShortest} {
			for _, m := range allModes {
				got, err := RoundToMultiple(x, step, m, rd)
				if err != nil || math.Abs(got-x) > step+math.Abs(x)*0x1p-52 {
					t.Fatalf("%v %v %v: %v %v", x, step, m, got, err)
				}
				got32, err := RoundToMultiple(single, step32, m, rd)
				gap := math.Abs(float64(got32) - float64(single))
				if err != nil || gap > float64(step32)+math.Abs(float64(single))*0x1p-23 {
					t.Fatalf("%v %v %v: %v %v", single, step32, m, got32, err)
				}
			}
			near, _ := RoundToMultiple(x, step, ModeHalfEven, rd)
			up, _ := RoundToMultiple(x, step, ModeUp, rd)
			down, _ := RoundToMultiple(x, step, ModeDown, rd)
			if !(math.Abs(down) <= math.Abs(near) && math.Abs(near) <= math.Abs(up)) {
				t.Fatalf("order %v %v %v", down, near, up)
			}
		}
	}
}

func TestDivideRoundedMatchesTheExactRule(t *testing.T) {
	state := uint64(7)
	next := func() int64 {
		state = state*6364136223846793005 + 1
		v := int64(state&math.MaxInt64) >> (state % 60)
		if state>>63 == 1 {
			return -v
		}
		return v
	}
	for range 2000 {
		a, b := next(), next()
		if b == 0 {
			continue
		}
		down, _ := DivideRounded(a, b, ModeDown)
		if down != a/b {
			t.Fatalf("down %d/%d = %d", a, b, down)
		}
		low, _ := DivideRounded(a, b, ModeFloor)
		high, _ := DivideRounded(a, b, ModeCeiling)
		if low > high || high-low > 1 {
			t.Fatalf("floor %d ceiling %d", low, high)
		}
		for _, m := range allModes {
			got, err := DivideRounded(a, b, m)
			if err != nil {
				t.Fatal(err)
			}
			// 128-bit check: |got*b - a| < |b|, and at most |b|/2 for a half mode.
			diff := absBig(got, b, a)
			if diff.Cmp(absBig(b, 1, 0)) >= 0 {
				t.Fatalf("%d/%d %v = %d", a, b, m, got)
			}
			if m <= ModeHalfDown && diff.Lsh(diff, 1).Cmp(absBig(b, 1, 0)) > 0 {
				t.Fatalf("half %d/%d %v = %d", a, b, m, got)
			}
		}
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"round_decimals":    RoundDecimals[float64],
		"round_significant": RoundSignificant[float64],
		"write_fixed":       WriteFixed[float64],
		"write_scientific":  WriteScientific[float64],
		"round_to_multiple": RoundToMultiple[float64],
		"divide_rounded":    DivideRounded,
	}
	src, err := os.ReadFile("../src/lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	// Generated forms follow their plain function in separate language tasks.
	generated := map[string]bool{}
	dir := os.DirFS("../src/generated")
	files, err := fs.Glob(dir, "*.rs")
	if err != nil {
		t.Fatal(err)
	}
	for _, path := range files {
		text, err := fs.ReadFile(dir, path)
		if err != nil {
			t.Fatal(err)
		}
		for _, match := range regexp.MustCompile(`(?m)^pub (?:const )?fn (\w+)`).FindAllStringSubmatch(string(text), -1) {
			generated[match[1]] = true
		}
	}
	var names []string
	for _, line := range regexp.MustCompile(`(?m)^pub use [a-z_]+::\{?([^};]*)\}?;`).FindAllStringSubmatch(string(src), -1) {
		for _, name := range strings.Split(line[1], ",") {
			name = strings.TrimSpace(name)
			if generated[name] || name == "" || name[0] < 'a' || name[0] > 'z' {
				continue // a type or a constant
			}
			names = append(names, name)
		}
	}
	keys := make([]string, 0, len(ports))
	for k, f := range ports {
		keys = append(keys, k)
		if reflect.TypeOf(f).Kind() != reflect.Func || runtime.FuncForPC(reflect.ValueOf(f).Pointer()) == nil {
			t.Errorf("%s is not a function", k)
		}
	}
	slices.Sort(names)
	slices.Sort(keys)
	if !slices.Equal(names, keys) {
		t.Errorf("Rust functions %v, Go ports %v", names, keys)
	}
	if len(names) != 6 {
		t.Errorf("want 6 functions, got %d", len(names))
	}
}

// absBig returns |p*q - r| without overflow.
func absBig(p, q, r int64) *big.Int {
	v := new(big.Int).Mul(big.NewInt(p), big.NewInt(q))
	return v.Sub(v, big.NewInt(r)).Abs(v)
}
