package rounding_test

import (
	"errors"
	"fmt"
	"os"

	rounding "github.com/ricemath/ricemath-rounding/go"
)

func ExampleRoundDecimals() {
	// docs:start
	got, err := rounding.RoundDecimals(0.0, -309, rounding.ModeHalfEven, rounding.ReadingExact)
	fmt.Printf("value %.10g, error %v\n", got, err)
	// docs:end

	// Output:
	// value 0, error <nil>
}

func ExampleWriteFixed() {
	err := rounding.WriteFixed(0.0, 0, rounding.ModeHalfEven, rounding.ReadingExact, os.Stdout)
	fmt.Printf("\nerror %v\n", err)
	// Output:
	// 0
	// error <nil>
}

func Example_errors() {
	// docs:start
	_, err := rounding.RoundDecimals(0.5, -309, rounding.ModeUp, rounding.ReadingExact)
	var overflow *rounding.OverflowError
	fmt.Printf("is overflow: %t\n", errors.Is(err, rounding.ErrOverflow))
	if errors.As(err, &overflow) {
		fmt.Printf("function: %s\n", overflow.Function)
	}
	fmt.Println(err)
	// docs:end

	// Output:
	// is overflow: true
	// function: round_decimals
	// round_decimals: the value does not fit
}
