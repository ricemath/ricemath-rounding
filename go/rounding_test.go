package rounding

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-rounding/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	for _, line := range strings.Split(string(data), "\n") {
		if strings.HasPrefix(line, "version = ") {
			if got := strings.Trim(strings.TrimPrefix(line, "version = "), "\""); got != Version {
				t.Fatalf("Version = %q, Cargo version = %q", Version, got)
			}
			return
		}
	}
	t.Fatal("Cargo version is absent")
}

func TestErrors(t *testing.T) {
	sentinels := []error{ErrInvalidInput, ErrLength, ErrOverflow, ErrWrite}
	cases := []struct {
		name string
		err  error
		text string
	}{
		{"invalid", &InvalidInputError{Name: "step", Reason: "must be positive"}, "step: must be positive"},
		{"length", &LengthError{Name: "out", Expected: 8, Found: 3}, "out: length 3, expected 8"},
		{"overflow", &OverflowError{Function: "divide_rounded"}, "divide_rounded: the value does not fit"},
		{"write", &WriteError{}, "the writer reported an error"},
	}
	for i, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			if got := tc.err.Error(); got != tc.text {
				t.Fatalf("Error() = %q, want %q", got, tc.text)
			}
			wrapped := fmt.Errorf("wrapped: %w", tc.err)
			for j, sentinel := range sentinels {
				if got := errors.Is(wrapped, sentinel); got != (i == j) {
					t.Errorf("Is(%v) = %v", sentinel, got)
				}
			}
			if errors.Is(wrapped, errors.New("unrelated")) {
				t.Error("matched an unrelated error")
			}
			checkErrorAs(t, wrapped, i)
		})
	}
}

func checkErrorAs(t *testing.T, wrapped error, kind int) {
	t.Helper()
	switch kind {
	case 0:
		var target *InvalidInputError
		if !errors.As(wrapped, &target) || target.Name != "step" || target.Reason != "must be positive" {
			t.Error("As did not preserve InvalidInputError fields")
		}
	case 1:
		var target *LengthError
		if !errors.As(wrapped, &target) || target.Name != "out" || target.Expected != 8 || target.Found != 3 {
			t.Error("As did not preserve LengthError fields")
		}
	case 2:
		var target *OverflowError
		if !errors.As(wrapped, &target) || target.Function != "divide_rounded" {
			t.Error("As did not preserve OverflowError fields")
		}
	case 3:
		var target *WriteError
		if !errors.As(wrapped, &target) || target == nil {
			t.Error("As did not preserve WriteError")
		}
	}
}

func TestFixtureValues(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if len(table.Rows) != 12831 {
		t.Fatalf("rows = %d, want 12831", len(table.Rows))
	}
	want := []string{"function", "args", "error", "value", "scale"}
	if !reflect.DeepEqual(table.Columns, want) {
		t.Fatalf("columns = %v, want %v", table.Columns, want)
	}
	for i, name := range want {
		if got := table.Col(name); got != i {
			t.Errorf("Col(%q) = %d, want %d", name, got, i)
		}
	}
	if got := table.Col("absent"); got != -1 {
		t.Errorf("Col(absent) = %d", got)
	}
}

func TestFixtureRead(t *testing.T) {
	cases := []struct {
		name string
		text string
		bad  bool
	}{
		{"valid", "# comment\na\tb\n1\t\n# ignored\n2\t3\n", false},
		{"missing", "a\tb\n1\n", true},
		{"extra", "a\tb\n1\t2\t3\n", true},
		{"no header", "# comment\n", true},
		{"empty", "", true},
		{"windows", "# comment\r\na\tb\r\n1\t2\r\n", false},
		{"long row", "a\tb\n" + strings.Repeat("x", 70000) + "\t3\n", false},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			path := filepath.Join(t.TempDir(), "table.tsv")
			if err := os.WriteFile(path, []byte(tc.text), 0o600); err != nil {
				t.Fatal(err)
			}
			table, err := fixture.Read(path)
			if (err != nil) != tc.bad {
				t.Fatalf("Read error = %v, want error %v", err, tc.bad)
			}
			if !tc.bad && !reflect.DeepEqual(table.Columns, []string{"a", "b"}) {
				t.Fatalf("columns = %v", table.Columns)
			}
			if tc.name == "valid" && !reflect.DeepEqual(table.Rows, [][]string{{"1", ""}, {"2", "3"}}) {
				t.Fatalf("rows = %v", table.Rows)
			}
		})
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent")); err == nil {
		t.Error("Read accepted an absent file")
	}
}

func TestFixtureFloat(t *testing.T) {
	cases := []struct {
		field string
		want  float64
		ok    bool
		bad   bool
	}{
		{"-", 0, false, false},
		{"nan", math.NaN(), true, false},
		{"inf", math.Inf(1), true, false},
		{"-inf", math.Inf(-1), true, false},
		{"1.25", 1.25, true, false},
		{"-0", math.Copysign(0, -1), true, false},
		{"invalid", 0, false, true},
		{"", 0, false, true},
	}
	for _, tc := range cases {
		t.Run(tc.field, func(t *testing.T) {
			got, ok, err := fixture.Float(tc.field)
			if (err != nil) != tc.bad || ok != tc.ok {
				t.Fatalf("Float = (%v, %v, %v)", got, ok, err)
			}
			if tc.ok && !(math.IsNaN(got) && math.IsNaN(tc.want)) && math.Float64bits(got) != math.Float64bits(tc.want) {
				t.Errorf("Float = %v, want %v", got, tc.want)
			}
		})
	}
}

func TestFixtureFloats(t *testing.T) {
	for _, sep := range []string{",", ";", "|"} {
		got, err := fixture.Floats("1"+sep+"2.5"+sep+"-3", sep)
		if err != nil || !reflect.DeepEqual(got, []float64{1, 2.5, -3}) {
			t.Fatalf("Floats separator %q = (%v, %v)", sep, got, err)
		}
	}
	got, err := fixture.Floats("-", ",")
	if err != nil || len(got) != 0 {
		t.Fatalf("Floats(-) = (%v, %v)", got, err)
	}
	for _, field := range []string{"1,invalid", "1,-", "1,"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Errorf("Floats(%q) accepted an invalid item", field)
		}
	}
}

func ExampleInvalidInputError() {
	err := &InvalidInputError{Name: "step", Reason: "must be positive"}
	fmt.Println(err.Error())
	fmt.Println(errors.Is(err, ErrInvalidInput))
	// Output:
	// step: must be positive
	// true
}

func ExampleLengthError() {
	err := &LengthError{Name: "out", Expected: 8, Found: 3}
	fmt.Println(err.Error())
	fmt.Println(errors.Is(err, ErrLength))
	// Output:
	// out: length 3, expected 8
	// true
}

func ExampleOverflowError() {
	err := &OverflowError{Function: "divide_rounded"}
	fmt.Println(err.Error())
	fmt.Println(errors.Is(err, ErrOverflow))
	// Output:
	// divide_rounded: the value does not fit
	// true
}

func ExampleWriteError() {
	err := &WriteError{}
	fmt.Println(err.Error())
	fmt.Println(errors.Is(err, ErrWrite))
	// Output:
	// the writer reported an error
	// true
}
