//go:build cgo

package roundingcgo

import (
	"errors"
	"fmt"
	"io"
	"math"
	"strconv"
	"strings"
	"sync"
	"testing"

	rounding "github.com/ricemath/ricemath-rounding/go"
	"github.com/ricemath/ricemath-rounding/go/internal/fixture"
)

// rowTolerance is the relative tolerance of the replay helper of package
// rounding: it compares the bits of a value with the fixture value.
const rowTolerance = 0.0

// fixtureRow is one row of values.tsv.
type fixtureRow struct {
	args  []string
	err   string
	value string
}

var (
	fixtureOnce  sync.Once
	fixtureTable *fixture.Table
	fixtureErr   error
)

// fixtureRows returns the rows of one function. It fails when there is none.
// It is a short copy of the helper of go/replay_test.go.
func fixtureRows(t testing.TB, function string) []fixtureRow {
	t.Helper()
	fixtureOnce.Do(func() { fixtureTable, fixtureErr = fixture.Read("../../tests/fixtures/values.tsv") })
	if fixtureErr != nil {
		t.Fatal(fixtureErr)
	}
	var found []fixtureRow
	for _, c := range fixtureTable.Rows {
		if c[0] == function {
			found = append(found, fixtureRow{args: strings.Split(c[1], ";"), err: c[2], value: c[3]})
		}
	}
	if len(found) == 0 {
		t.Fatalf("no fixture rows for %s", function)
	}
	return found
}

// firstGood returns the arguments of the first row of a function without an error.
func firstGood(t testing.TB, function string) []string {
	t.Helper()
	for _, r := range fixtureRows(t, function) {
		if r.err == "" {
			return r.args
		}
	}
	t.Fatalf("no good row for %s", function)
	return nil
}

func parseMode(t testing.TB, name string) rounding.Mode {
	t.Helper()
	for m := rounding.ModeHalfEven; m <= rounding.ModeFloor; m++ {
		if m.String() == name {
			return m
		}
	}
	t.Fatalf("mode %s", name)
	return 0
}

func parseReading(t testing.TB, name string) rounding.Reading {
	t.Helper()
	switch name {
	case "exact":
		return rounding.ReadingExact
	case "shortest":
		return rounding.ReadingShortest
	}
	t.Fatalf("reading %s", name)
	return 0
}

func parseFloat[T rounding.Float](t testing.TB, s string) T {
	t.Helper()
	bits := 64
	if _, is32 := any(T(0)).(float32); is32 {
		bits = 32
	}
	v, err := strconv.ParseFloat(s, bits)
	if err != nil && !errors.Is(err, strconv.ErrRange) {
		t.Fatal(err)
	}
	return T(v)
}

func parseUint(t testing.TB, s string) uint32 {
	t.Helper()
	v, err := strconv.ParseUint(s, 10, 32)
	if err != nil {
		t.Fatal(err)
	}
	return uint32(v)
}

func parseInt(t testing.TB, s string) int32 {
	t.Helper()
	v, err := strconv.ParseInt(s, 10, 32)
	if err != nil {
		t.Fatal(err)
	}
	return int32(v)
}

// stats counts the rows of one function.
type stats struct {
	rows, equalBits, errorRows int
}

// rowCheck is the row check of the replay helper: the bits of the value are the
// bits of the fixture value.
func rowCheck[T rounding.Float](got T, want string, t testing.TB) bool {
	return math.Float64bits(float64(got)) == math.Float64bits(float64(parseFloat[T](t, want)))
}

// sameKind reports whether both errors have the same type and the same name.
func sameKind(a, b error) bool {
	var ia, ib *rounding.InvalidInputError
	var oa, ob *rounding.OverflowError
	switch {
	case errors.As(a, &ia):
		return errors.As(b, &ib) && ia.Name == ib.Name
	case errors.As(a, &oa):
		return errors.As(b, &ob) && oa.Function == ob.Function
	}
	return false
}

// agree compares the cgo and the pure Go result of one row.
func agree[T rounding.Float](t *testing.T, r fixtureRow, cgoV, goV T, cgoErr, goErr error, st *stats) {
	t.Helper()
	st.rows++
	if r.err != "" {
		st.errorRows++
		if cgoErr == nil || goErr == nil || !sameKind(cgoErr, goErr) {
			t.Errorf("%v: error rows differ: cgo %v, go %v", r.args, cgoErr, goErr)
		}
		return
	}
	if cgoErr != nil || goErr != nil {
		t.Errorf("%v: cgo %v, go %v", r.args, cgoErr, goErr)
		return
	}
	if !rowCheck(cgoV, r.value, t) || !rowCheck(goV, r.value, t) {
		t.Errorf("%v: want %s, cgo %v, go %v", r.args, r.value, cgoV, goV)
	}
	if diff := math.Abs(float64(cgoV) - float64(goV)); diff > 2*rowTolerance*math.Abs(float64(goV)) {
		t.Errorf("%v: cgo %v and go %v differ", r.args, cgoV, goV)
	}
	if math.Float64bits(float64(cgoV)) == math.Float64bits(float64(goV)) {
		st.equalBits++
	}
}

// scalarFuncs are the functions of one float size for a scalar row.
type scalarFuncs[T rounding.Float, N any] struct {
	cgo, pure func(T, N, rounding.Mode, rounding.Reading) (T, error)
}

func runRow[T rounding.Float, N any](t *testing.T, r fixtureRow, n N, m rounding.Mode, rd rounding.Reading, f scalarFuncs[T, N], st *stats) {
	t.Helper()
	x := parseFloat[T](t, r.args[1])
	cv, ce := f.cgo(x, n, m, rd)
	gv, ge := f.pure(x, n, m, rd)
	agree(t, r, cv, gv, ce, ge, st)
}

// replayScalar replays the rows of a function with the arguments
// type;x;n;mode;reading.
func replayScalar[N any](t *testing.T, function string, parseN func(testing.TB, string) N,
	f32 scalarFuncs[float32, N], f64 scalarFuncs[float64, N],
) {
	t.Helper()
	st := stats{}
	for _, r := range fixtureRows(t, function) {
		n, m, rd := parseN(t, r.args[2]), parseMode(t, r.args[3]), parseReading(t, r.args[4])
		switch r.args[0] {
		case "f32":
			runRow(t, r, n, m, rd, f32, &st)
		case "f64":
			runRow(t, r, n, m, rd, f64, &st)
		default:
			t.Fatalf("float type %s", r.args[0])
		}
	}
	t.Logf("%s: rows %d, error rows %d, equal bits %d", function, st.rows, st.errorRows, st.equalBits)
}

func TestRoundDecimalsAgrees(t *testing.T) {
	replayScalar(t, "round_decimals", parseInt,
		scalarFuncs[float32, int32]{RoundDecimalsF32, rounding.RoundDecimals[float32]},
		scalarFuncs[float64, int32]{RoundDecimals, rounding.RoundDecimals[float64]})
}

func TestRoundSignificantAgrees(t *testing.T) {
	replayScalar(t, "round_significant", parseUint,
		scalarFuncs[float32, uint32]{RoundSignificantF32, rounding.RoundSignificant[float32]},
		scalarFuncs[float64, uint32]{RoundSignificant, rounding.RoundSignificant[float64]})
}

func TestRoundToMultipleAgrees(t *testing.T) {
	st := stats{}
	for _, r := range fixtureRows(t, "round_to_multiple") {
		m, rd := parseMode(t, r.args[3]), parseReading(t, r.args[4])
		switch r.args[0] {
		case "f32":
			x, s := parseFloat[float32](t, r.args[1]), parseFloat[float32](t, r.args[2])
			cv, ce := RoundToMultipleF32(x, s, m, rd)
			gv, ge := rounding.RoundToMultiple(x, s, m, rd)
			agree(t, r, cv, gv, ce, ge, &st)
		case "f64":
			x, s := parseFloat[float64](t, r.args[1]), parseFloat[float64](t, r.args[2])
			cv, ce := RoundToMultiple(x, s, m, rd)
			gv, ge := rounding.RoundToMultiple(x, s, m, rd)
			agree(t, r, cv, gv, ce, ge, &st)
		default:
			t.Fatalf("float type %s", r.args[0])
		}
	}
	t.Logf("round_to_multiple: rows %d, error rows %d, equal bits %d", st.rows, st.errorRows, st.equalBits)
}

func TestDivideRoundedAgrees(t *testing.T) {
	st := stats{}
	for _, r := range fixtureRows(t, "divide_rounded") {
		a, errA := strconv.ParseInt(r.args[0], 10, 64)
		b, errB := strconv.ParseInt(r.args[1], 10, 64)
		want, errW := strconv.ParseInt(r.value, 10, 64)
		if err := errors.Join(errA, errB, errW); err != nil {
			t.Fatal(err)
		}
		m := parseMode(t, r.args[2])
		cv, ce := DivideRounded(a, b, m)
		gv, ge := rounding.DivideRounded(a, b, m)
		st.rows++
		if ce != nil || ge != nil || cv != want || gv != want {
			t.Errorf("%v: want %d, cgo %d %v, go %d %v", r.args, want, cv, ce, gv, ge)
		} else {
			st.equalBits++
		}
	}
	t.Logf("divide_rounded: rows %d, equal bits %d", st.rows, st.equalBits)
}

// replayText replays the rows of a text function. The rows have float64 values;
// the float32 form is compared with the pure Go function for float32.
func replayText(t *testing.T, function string,
	cgo64 func(float64, uint32, rounding.Mode, rounding.Reading, io.Writer) error,
	cgo32 func(float32, uint32, rounding.Mode, rounding.Reading, io.Writer) error,
	pure64 func(float64, uint32, rounding.Mode, rounding.Reading, io.Writer) error,
	pure32 func(float32, uint32, rounding.Mode, rounding.Reading, io.Writer) error,
) {
	t.Helper()
	rows, same32 := 0, 0
	for _, r := range fixtureRows(t, function) {
		rows++
		d, m, rd := parseUint(t, r.args[1]), parseMode(t, r.args[2]), parseReading(t, r.args[3])
		x := parseFloat[float64](t, r.args[0])
		var c64, g64, c32, g32 strings.Builder
		if err := cgo64(x, d, m, rd, &c64); err != nil || c64.String() != r.value {
			t.Errorf("%v: want %s, cgo %q, %v", r.args, r.value, c64.String(), err)
		}
		if err := pure64(x, d, m, rd, &g64); err != nil || g64.String() != r.value {
			t.Errorf("%v: want %s, go %q, %v", r.args, r.value, g64.String(), err)
		}
		x32 := float32(x)
		ce, ge := cgo32(x32, d, m, rd, &c32), pure32(x32, d, m, rd, &g32)
		if (ce == nil) != (ge == nil) || (ce == nil && c32.String() != g32.String()) {
			t.Errorf("%v: float32 cgo %q %v, go %q %v", r.args, c32.String(), ce, g32.String(), ge)
		} else {
			same32++
		}
	}
	t.Logf("%s: rows %d, equal text %d, equal float32 text %d", function, rows, rows, same32)
}

func TestWriteFixedAgrees(t *testing.T) {
	replayText(t, "format_fixed", WriteFixed, WriteFixedF32, rounding.WriteFixed[float64], rounding.WriteFixed[float32])
}

func TestWriteScientificAgrees(t *testing.T) {
	replayText(t, "format_scientific", WriteScientific, WriteScientificF32, rounding.WriteScientific[float64], rounding.WriteScientific[float32])
}

// invalidCase is one call with an invalid input; call runs the cgo and the pure Go function.
type invalidCase struct {
	name string
	cgo  func() error
	pure func() error
}

func invalidCases() []invalidCase {
	bad := rounding.Mode(99)
	badR := rounding.Reading(7)
	nan := math.NaN()
	discard := io.Discard
	return []invalidCase{
		{"mode", func() error { _, e := RoundDecimals(1.5, 1, bad, 0); return e }, func() error { _, e := rounding.RoundDecimals(1.5, 1, bad, 0); return e }},
		{"reading", func() error { _, e := RoundDecimals(1.5, 1, 0, badR); return e }, func() error { _, e := rounding.RoundDecimals(1.5, 1, 0, badR); return e }},
		{"nan", func() error { _, e := RoundDecimals(nan, 1, 0, 0); return e }, func() error { _, e := rounding.RoundDecimals(nan, 1, 0, 0); return e }},
		{"figures", func() error { _, e := RoundSignificant(1.5, 0, 0, 0); return e }, func() error { _, e := rounding.RoundSignificant(1.5, 0, 0, 0); return e }},
		{"figures f32", func() error { _, e := RoundSignificantF32(1.5, 0, 0, 0); return e }, func() error { _, e := rounding.RoundSignificant(float32(1.5), 0, 0, 0); return e }},
		{"step", func() error { _, e := RoundToMultiple(1.5, 0, 0, 0); return e }, func() error { _, e := rounding.RoundToMultiple(1.5, 0, 0, 0); return e }},
		{"divisor", func() error { _, e := DivideRounded(1, 0, 0); return e }, func() error { _, e := rounding.DivideRounded(1, 0, 0); return e }},
		{"fixed", func() error { return WriteFixed(nan, 2, 0, 0, discard) }, func() error { return rounding.WriteFixed(nan, 2, 0, 0, discard) }},
		{"scientific", func() error { return WriteScientific(1.5, 2, bad, 0, discard) }, func() error { return rounding.WriteScientific(1.5, 2, bad, 0, discard) }},
	}
}

func TestInvalidInputGivesTheErrorOfPackageRounding(t *testing.T) {
	for _, c := range invalidCases() {
		ce, ge := c.cgo(), c.pure()
		var ci, gi *rounding.InvalidInputError
		if !errors.As(ce, &ci) || !errors.Is(ce, rounding.ErrInvalidInput) {
			t.Errorf("%s: cgo %v", c.name, ce)
			continue
		}
		// The pure Go package has no invalid mode or reading check: the C
		// library does. The error then has the input name of the C library.
		if ge == nil {
			if ci.Name != "mode" && ci.Name != "reading" {
				t.Errorf("%s: go gave no error, cgo %v", c.name, ce)
			}
			continue
		}
		if !errors.As(ge, &gi) || ci.Name != gi.Name {
			t.Errorf("%s: cgo %v, go %v", c.name, ce, ge)
		}
	}
}

func TestOverflowAndWriteErrors(t *testing.T) {
	var o *rounding.OverflowError
	_, err := DivideRounded(math.MinInt64, -1, rounding.ModeHalfEven)
	if !errors.As(err, &o) || o.Function != "divide_rounded" {
		t.Errorf("overflow: %v", err)
	}
	var w *rounding.WriteError
	if err := WriteFixed(1.5, 2, rounding.ModeHalfEven, rounding.ReadingExact, failingWriter{}); !errors.As(err, &w) {
		t.Errorf("write error: %v", err)
	}
}

type failingWriter struct{}

func (failingWriter) Write([]byte) (int, error) { return 0, errors.New("full") }

// goroutineResult is what one goroutine observed.
type goroutineResult struct {
	id   int
	text string
	err  string
}

func TestEightGoroutinesGetTheirOwnResults(t *testing.T) {
	const workers, loops = 8, 300
	results := make(chan goroutineResult, workers*loops)
	var wg sync.WaitGroup
	for id, w := range [workers]struct {
		places uint32
		signed int32
	}{{0, 0}, {1, 1}, {2, 2}, {3, 3}, {4, 4}, {5, 5}, {6, 6}, {7, 7}} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := range loops {
				x := float64(id*1000+i) + 0.125
				if id%2 == 1 && i%3 == 0 {
					_, err := RoundDecimals(x, 2, rounding.Mode(100+id), rounding.ReadingExact)
					var in *rounding.InvalidInputError
					if !errors.As(err, &in) {
						results <- goroutineResult{id: id, err: fmt.Sprint(err)}
					}
					continue
				}
				places, signed := w.places, w.signed
				var sb strings.Builder
				if err := WriteFixed(x, places, rounding.ModeHalfEven, rounding.ReadingExact, &sb); err != nil {
					results <- goroutineResult{id: id, err: err.Error()}
					continue
				}
				v, err := RoundDecimals(x, signed, rounding.ModeHalfEven, rounding.ReadingExact)
				want, _ := rounding.RoundDecimals(x, signed, rounding.ModeHalfEven, rounding.ReadingExact)
				var ref strings.Builder
				_ = rounding.WriteFixed(x, places, rounding.ModeHalfEven, rounding.ReadingExact, &ref)
				if err != nil || v != want || sb.String() != ref.String() {
					results <- goroutineResult{id: id, text: sb.String(), err: fmt.Sprintf("got %v %v, want %v %s", v, err, want, ref.String())}
				}
			}
		}()
	}
	wg.Wait()
	close(results)
	for r := range results {
		t.Errorf("goroutine %d got another result: %q %s", r.id, r.text, r.err)
	}
}

// benchRow holds the arguments of the first good row of a function.
func benchDecimals(b *testing.B) (float64, int32, rounding.Mode, rounding.Reading) {
	b.Helper()
	a := firstGood(b, "round_decimals")
	return parseFloat[float64](b, a[1]), parseInt(b, a[2]), parseMode(b, a[3]), parseReading(b, a[4])
}

func benchFixed(b *testing.B) (float64, uint32, rounding.Mode, rounding.Reading) {
	b.Helper()
	a := firstGood(b, "format_fixed")
	return parseFloat[float64](b, a[0]), parseUint(b, a[1]), parseMode(b, a[2]), parseReading(b, a[3])
}

func BenchmarkWriteFixedGo(b *testing.B) {
	x, d, m, rd := benchFixed(b)
	for range b.N {
		if err := rounding.WriteFixed(x, d, m, rd, io.Discard); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkWriteFixedCgo(b *testing.B) {
	x, d, m, rd := benchFixed(b)
	for range b.N {
		if err := WriteFixed(x, d, m, rd, io.Discard); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkRoundDecimalsGo(b *testing.B) {
	x, d, m, rd := benchDecimals(b)
	for range b.N {
		if _, err := rounding.RoundDecimals(x, d, m, rd); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkRoundDecimalsCgo(b *testing.B) {
	x, d, m, rd := benchDecimals(b)
	for range b.N {
		if _, err := RoundDecimals(x, d, m, rd); err != nil {
			b.Fatal(err)
		}
	}
}
