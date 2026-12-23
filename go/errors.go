package rounding

import (
	"errors"
	"fmt"
)

// Error categories can be checked with errors.Is.
var (
	ErrInvalidInput = errors.New("invalid input")
	ErrLength       = errors.New("invalid length")
	ErrOverflow     = errors.New("overflow")
	ErrWrite        = errors.New("write failed")
)

// InvalidInputError reports the argument and the rule it breaks.
type InvalidInputError struct {
	Name   string
	Reason string
}

// Error returns "name: reason". It cannot fail. See ExampleInvalidInputError.
func (e *InvalidInputError) Error() string {
	return e.Name + ": " + e.Reason
}

// Is matches only ErrInvalidInput. It cannot fail. See ExampleInvalidInputError.
func (e *InvalidInputError) Is(target error) bool {
	return target == ErrInvalidInput
}

// LengthError reports the required and actual slice lengths.
type LengthError struct {
	Name     string
	Expected int
	Found    int
}

// Error returns the slice length rule. It cannot fail. See ExampleLengthError.
func (e *LengthError) Error() string {
	return fmt.Sprintf("%s: length %d, expected %d", e.Name, e.Found, e.Expected)
}

// Is matches only ErrLength. It cannot fail. See ExampleLengthError.
func (e *LengthError) Is(target error) bool {
	return target == ErrLength
}

// OverflowError reports the function whose value does not fit.
type OverflowError struct {
	Function string
}

// Error returns the overflow rule. It cannot fail. See ExampleOverflowError.
func (e *OverflowError) Error() string {
	return e.Function + ": the value does not fit"
}

// Is matches only ErrOverflow. It cannot fail. See ExampleOverflowError.
func (e *OverflowError) Is(target error) bool {
	return target == ErrOverflow
}

// WriteError reports an error from the caller's writer.
type WriteError struct{}

// Error returns the writer error text. It cannot fail. See ExampleWriteError.
func (e *WriteError) Error() string {
	return "the writer reported an error"
}

// Is matches only ErrWrite. It cannot fail. See ExampleWriteError.
func (e *WriteError) Is(target error) bool {
	return target == ErrWrite
}
