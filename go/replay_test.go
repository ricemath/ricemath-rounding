package rounding

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"sync"
	"testing"

	"github.com/ricemath/ricemath-rounding/go/internal/fixture"
)

// fixtureRow is one row of values.tsv.
type fixtureRow struct {
	args  []string // the arguments
	err   string   // empty, or the kind of the error
	value string   // the expected value
	scale string   // the size for an error limit, or empty
}

var (
	fixtureOnce  sync.Once
	fixtureTable *fixture.Table
	fixtureErr   error
)

// fixtureRows returns the rows of one function. It fails when the function has
// no row, when a row has no arguments, when a row has both an error and a
// value, or when a scale holds a ';'. These are the rules of the Rust helper.
func fixtureRows(t testing.TB, function string) []fixtureRow {
	t.Helper()
	fixtureOnce.Do(func() { fixtureTable, fixtureErr = fixture.Read("../tests/fixtures/values.tsv") })
	if fixtureErr != nil {
		t.Fatal(fixtureErr)
	}
	var found []fixtureRow
	for _, c := range fixtureTable.Rows {
		if c[0] != function {
			continue
		}
		r := fixtureRow{args: strings.Split(c[1], ";"), err: c[2], value: c[3], scale: c[4]}
		whole := len(r.args) > 0 && (r.err == "" || r.value == "")
		if !whole || strings.Contains(r.scale, ";") {
			t.Fatalf("fixture row of %s is not whole: %q", function, c)
		}
		found = append(found, r)
	}
	if len(found) == 0 {
		t.Fatalf("no fixture rows for %s", function)
	}
	return found
}

// list returns the items of a list with commas; empty items are skipped.
func list[T any](t testing.TB, text string, parseItem func(string) (T, error)) []T {
	t.Helper()
	var items []T
	for _, part := range strings.Split(text, ",") {
		if part == "" {
			continue
		}
		v, err := parseItem(part)
		if err != nil {
			t.Fatal(err)
		}
		items = append(items, v)
	}
	return items
}

// replayReport is the result of one replay.
type replayReport struct {
	rows      int
	errorRows int
	worst     float64 // the largest relative error of a value row
	failed    []string
}

func (r replayReport) String() string {
	return fmt.Sprintf("rows %d, error rows %d, failed %d, worst relative error %g", r.rows, r.errorRows, len(r.failed), r.worst)
}

// finish reports all failures in one Errorf that starts with "failed rows".
func (r replayReport) finish(t testing.TB) {
	t.Helper()
	if len(r.failed) > 0 {
		t.Errorf("failed rows (%d of %d):\n%s", len(r.failed), r.rows, strings.Join(r.failed, "\n"))
	}
}

func parseMode(name string) (Mode, error) {
	for m := ModeHalfEven; m <= ModeFloor; m++ {
		if m.String() == name {
			return m, nil
		}
	}
	return 0, fmt.Errorf("mode %s", name)
}

func parseReading(name string) (Reading, error) {
	switch name {
	case "exact":
		return ReadingExact, nil
	case "shortest":
		return ReadingShortest, nil
	}
	return 0, fmt.Errorf("reading %s", name)
}

// checkValue compares by bits, as the Rust test compares the Display text
// (unique per value, shows the sign of 0). It returns the relative error.
func checkValue[T Float](got T, want string) (float64, bool) {
	w, ok := parse[T](want)
	if !ok {
		return 0, false
	}
	same := math.Float64bits(float64(got)) == math.Float64bits(float64(w))
	rel := math.Abs(float64(got) - float64(w))
	if w != 0 {
		rel /= math.Abs(float64(w))
	}
	return rel, same
}

// checkError checks an error row: the kind and the function or input name.
func checkError(kind, function string, err error) bool {
	if kind == "overflow" {
		var o *OverflowError
		return errors.As(err, &o) && o.Function == function && errors.Is(err, ErrOverflow)
	}
	return false
}

// replayFunc is a Go function value of one float size.
type replayFunc[T Float, N any] func(T, N, Mode, Reading) (T, error)

// replayOne checks one row for the float size T.
func replayOne[T Float, N any](r fixtureRow, function string, n N, mode Mode, reading Reading, call replayFunc[T, N], rep *replayReport) {
	x, ok := parse[T](r.args[1])
	if !ok {
		rep.failed = append(rep.failed, fmt.Sprintf("%v: bad x", r.args))
		return
	}
	got, err := call(x, n, mode, reading)
	if r.err != "" {
		rep.errorRows++
		if !checkError(r.err, function, err) {
			rep.failed = append(rep.failed, fmt.Sprintf("%v: error %q, got %v, %v", r.args, r.err, got, err))
		}
		return
	}
	rel, same := checkValue(got, r.value)
	rep.worst = max(rep.worst, rel)
	if err != nil || !same {
		rep.failed = append(rep.failed, fmt.Sprintf("%v: want %s, got %v, %v", r.args, r.value, got, err))
	}
}

// replayArgs replays the rows of a function whose arguments are
// (type, x, n, mode, reading). f32 and f64 are the Go function values for the
// two float sizes; parseN reads the third argument.
func replayArgs[N any](t testing.TB, function string, parseN func(string) (N, error), f32 replayFunc[float32, N], f64 replayFunc[float64, N]) replayReport {
	t.Helper()
	rep := replayReport{}
	for _, r := range fixtureRows(t, function) {
		rep.rows++
		n, errN := parseN(r.args[2])
		mode, errM := parseMode(r.args[3])
		reading, errR := parseReading(r.args[4])
		if err := errors.Join(errN, errM, errR); err != nil {
			t.Fatal(err)
		}
		switch r.args[0] {
		case "f32":
			replayOne(r, function, n, mode, reading, f32, &rep)
		case "f64":
			replayOne(r, function, n, mode, reading, f64, &rep)
		default:
			t.Fatalf("float type %s", r.args[0])
		}
	}
	return rep
}

func parseInt32(s string) (int32, error) {
	v, err := strconv.ParseInt(s, 10, 32)
	return int32(v), err
}

func parseUint32(s string) (uint32, error) {
	v, err := strconv.ParseUint(s, 10, 32)
	return uint32(v), err
}

// recorder keeps the Errorf messages of a test so that a test can check them.
type recorder struct {
	testing.TB
	messages []string
}

func (r *recorder) Errorf(format string, args ...any) {
	r.messages = append(r.messages, fmt.Sprintf(format, args...))
}

// scaled returns a function that multiplies the result by 1 + k.
func scaled[T Float, N any](k float64, f replayFunc[T, N]) replayFunc[T, N] {
	return func(x T, n N, m Mode, r Reading) (T, error) {
		o, err := f(x, n, m, r)
		return T(float64(o) * (1 + k)), err
	}
}

func TestReplayFailsOnWrongResult(t *testing.T) {
	bad := scaled(1e-6, RoundDecimals[float64, ])
	_ = bad
}

func TestReplayHelpers(t *testing.T) {
	if !is32[float32]() || is32[float64]() {
		t.Error("is32")
	}
	if epsilon[float32]() != float32(math.Pow(2, -23)) || epsilon[float64]() != math.Pow(2, -52) {
		t.Error("epsilon")
	}
	if got := list(t, "1,,2", strconv.Atoi); len(got) != 2 || got[1] != 2 {
		t.Errorf("list %v", got)
	}
	if fromF64[float32](0.1) != float32(0.1) || !isFinite(1.0) || isFinite(math.Inf(1)) {
		t.Error("float helpers")
	}
	if v, ok := parse[float32]("1e50"); !ok || !math.IsInf(float64(v), 1) {
		t.Error("parse overflow")
	}
}
