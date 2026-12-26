package rounding_test

import (
	"encoding/csv"
	"errors"
	"io"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"

	rounding "ricemath.com/rounding"
)

func freshRows(t *testing.T) [][]string {
	t.Helper()
	f, err := os.Open("../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if err := f.Close(); err != nil {
			t.Error(err)
		}
	}()
	reader := csv.NewReader(f)
	reader.Comma = '\t'
	reader.Comment = '#'
	rows, err := reader.ReadAll()
	if err != nil {
		t.Fatal(err)
	}
	if len(rows) < 2 {
		t.Fatal("no fresh points")
	}
	return rows[1:]
}

func freshNumber(t *testing.T, text string, bits int) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(text, bits)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func freshMode(t *testing.T, text string) rounding.Mode {
	t.Helper()
	for m := rounding.ModeHalfEven; m <= rounding.ModeFloor; m++ {
		if m.String() == text {
			return m
		}
	}
	t.Fatalf("unknown mode %s", text)
	return 0
}

func TestFreshPoints(t *testing.T) {
	counts := make(map[string]int)
	for _, row := range freshRows(t) {
		counts[row[0]+row[1]]++
		switch {
		case row[0] == "divide_rounded":
			a, ea := strconv.ParseInt(row[2], 10, 64)
			b, eb := strconv.ParseInt(row[3], 10, 64)
			if err := errors.Join(ea, eb); err != nil {
				t.Fatal(err)
			}
			got, err := rounding.DivideRounded(a, b, freshMode(t, row[4]))
			if row[6] == "overflow" {
				var e *rounding.OverflowError
				if !errors.As(err, &e) || e.Function != row[0] {
					t.Fatalf("%v: %v", row, err)
				}
				continue
			}
			want, ew := strconv.ParseInt(row[6], 10, 64)
			if ew != nil {
				t.Fatal(ew)
			}
			if err != nil || got != want {
				t.Fatalf("%v: %d %v", row, got, err)
			}
		case row[1] == "f32":
			fresh32(t, row)
		default:
			fresh64(t, row)
		}
	}
	if len(counts) != 11 {
		t.Fatalf("missing surface: %v", counts)
	}
}

func fresh32(t *testing.T, row []string) {
	t.Helper()
	x := float32(freshNumber(t, row[2], 32))
	m := freshMode(t, row[4])
	rd := rounding.ReadingExact
	if row[5] == "shortest" {
		rd = rounding.ReadingShortest
	}
	var got float32
	var err error
	var text strings.Builder
	n := freshNumber(t, row[3], 32)
	switch row[0] {
	case "round_decimals":
		got, err = rounding.RoundDecimals[float32](x, int32(n), m, rd)
	case "round_significant":
		got, err = rounding.RoundSignificant[float32](x, uint32(n), m, rd)
	case "round_to_multiple":
		got, err = rounding.RoundToMultiple[float32](x, float32(n), m, rd)
	case "write_fixed":
		err = rounding.WriteFixed[float32](x, uint32(n), m, rd, &text)
	case "write_scientific":
		err = rounding.WriteScientific[float32](x, uint32(n), m, rd, &text)
	default:
		t.Fatalf("unknown function %s", row[0])
	}
	if row[6] == "overflow" {
		var e *rounding.OverflowError
		if !errors.As(err, &e) || e.Function != row[0] {
			t.Fatalf("%v: %v", row, err)
		}
		return
	}
	if err != nil {
		t.Fatalf("%v: %v", row, err)
	}
	if strings.HasPrefix(row[0], "write_") {
		if text.String() != row[6] {
			t.Fatalf("%v: %q", row, text.String())
		}
	} else if math.Float32bits(got) != math.Float32bits(float32(freshNumber(t, row[6], 32))) {
		t.Fatalf("%v: %v", row, got)
	}
}

func fresh64(t *testing.T, row []string) {
	t.Helper()
	x := float64(freshNumber(t, row[2], 64))
	m := freshMode(t, row[4])
	rd := rounding.ReadingExact
	if row[5] == "shortest" {
		rd = rounding.ReadingShortest
	}
	var got float64
	var err error
	var text strings.Builder
	n := freshNumber(t, row[3], 64)
	switch row[0] {
	case "round_decimals":
		got, err = rounding.RoundDecimals[float64](x, int32(n), m, rd)
	case "round_significant":
		got, err = rounding.RoundSignificant[float64](x, uint32(n), m, rd)
	case "round_to_multiple":
		got, err = rounding.RoundToMultiple[float64](x, float64(n), m, rd)
	case "write_fixed":
		err = rounding.WriteFixed[float64](x, uint32(n), m, rd, &text)
	case "write_scientific":
		err = rounding.WriteScientific[float64](x, uint32(n), m, rd, &text)
	default:
		t.Fatalf("unknown function %s", row[0])
	}
	if row[6] == "overflow" {
		var e *rounding.OverflowError
		if !errors.As(err, &e) || e.Function != row[0] {
			t.Fatalf("%v: %v", row, err)
		}
		return
	}
	if err != nil {
		t.Fatalf("%v: %v", row, err)
	}
	if strings.HasPrefix(row[0], "write_") {
		if text.String() != row[6] {
			t.Fatalf("%v: %q", row, text.String())
		}
	} else if math.Float64bits(got) != math.Float64bits(float64(freshNumber(t, row[6], 64))) {
		t.Fatalf("%v: %v", row, got)
	}
}

func freshInput(t *testing.T, name string, err error) {
	t.Helper()
	var e *rounding.InvalidInputError
	if !errors.As(err, &e) || e.Name != name || !errors.Is(err, rounding.ErrInvalidInput) {
		t.Fatalf("want input %s, got %v", name, err)
	}
}

func TestRustInputErrors32(t *testing.T) {
	for _, x := range []float32{float32(math.NaN()), float32(math.Inf(1)), float32(math.Inf(-1))} {
		_, e := rounding.RoundDecimals[float32](x, 1, 0, 0)
		freshInput(t, "x", e)
		_, e = rounding.RoundSignificant[float32](x, 1, 0, 0)
		freshInput(t, "x", e)
		_, e = rounding.RoundToMultiple[float32](x, 1, 0, 0)
		freshInput(t, "x", e)
		freshInput(t, "x", rounding.WriteFixed[float32](x, 1, 0, 0, io.Discard))
		freshInput(t, "x", rounding.WriteScientific[float32](x, 1, 0, 0, io.Discard))
	}
	for _, d := range []int32{1101, -1101, math.MinInt32, math.MaxInt32} {
		_, e := rounding.RoundDecimals[float32](1.5, d, 0, 0)
		freshInput(t, "decimals", e)
	}
	_, e := rounding.RoundSignificant[float32](1.5, 0, 0, 0)
	freshInput(t, "figures", e)
	for _, step := range []float32{0, -1, float32(math.NaN()), float32(math.Inf(1)), float32(math.Inf(-1))} {
		_, e := rounding.RoundToMultiple[float32](1.5, step, 0, 0)
		freshInput(t, "step", e)
	}
	freshInput(t, "decimals", rounding.WriteFixed[float32](1.5, 1101, 0, 0, io.Discard))
	freshInput(t, "decimals", rounding.WriteScientific[float32](1.5, 1101, 0, 0, io.Discard))
	_, e = rounding.DivideRounded(7, 0, 0)
	freshInput(t, "b", e)
}

func TestRustInputErrors64(t *testing.T) {
	for _, x := range []float64{float64(math.NaN()), float64(math.Inf(1)), float64(math.Inf(-1))} {
		_, e := rounding.RoundDecimals[float64](x, 1, 0, 0)
		freshInput(t, "x", e)
		_, e = rounding.RoundSignificant[float64](x, 1, 0, 0)
		freshInput(t, "x", e)
		_, e = rounding.RoundToMultiple[float64](x, 1, 0, 0)
		freshInput(t, "x", e)
		freshInput(t, "x", rounding.WriteFixed[float64](x, 1, 0, 0, io.Discard))
		freshInput(t, "x", rounding.WriteScientific[float64](x, 1, 0, 0, io.Discard))
	}
	for _, d := range []int32{1101, -1101, math.MinInt32, math.MaxInt32} {
		_, e := rounding.RoundDecimals[float64](1.5, d, 0, 0)
		freshInput(t, "decimals", e)
	}
	_, e := rounding.RoundSignificant[float64](1.5, 0, 0, 0)
	freshInput(t, "figures", e)
	for _, step := range []float64{0, -1, float64(math.NaN()), float64(math.Inf(1)), float64(math.Inf(-1))} {
		_, e := rounding.RoundToMultiple[float64](1.5, step, 0, 0)
		freshInput(t, "step", e)
	}
	freshInput(t, "decimals", rounding.WriteFixed[float64](1.5, 1101, 0, 0, io.Discard))
	freshInput(t, "decimals", rounding.WriteScientific[float64](1.5, 1101, 0, 0, io.Discard))
	_, e = rounding.DivideRounded(7, 0, 0)
	freshInput(t, "b", e)
}
