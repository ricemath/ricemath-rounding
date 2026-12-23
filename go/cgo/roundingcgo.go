//go:build cgo

package roundingcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_rounding_capi.a -ldl -lpthread -lm
#include "ricemath_rounding.h"
*/
import "C"

import (
	"io"

	rounding "github.com/ricemath/ricemath-rounding/go"
)

// C status numbers of docs/c-api.md.
const (
	statusOK       = 0
	statusLength   = 2
	statusOverflow = 3
	statusInternal = 5
)

// text returns the bytes of a C text array up to the first zero byte.
func text(a []C.uint8_t) string {
	n := 0
	for n < len(a) && a[n] != 0 {
		n++
	}
	b := make([]byte, n)
	for i := range b {
		b[i] = byte(a[i])
	}
	return string(b)
}

// failure maps a C status and its error record to an error of package rounding.
func failure(status C.int32_t, info *C.rm_rounding_detail) error {
	name := text(info.argument[:])
	switch status {
	case statusOK:
		return nil
	case statusLength:
		return &rounding.LengthError{Name: name}
	case statusOverflow:
		return &rounding.OverflowError{Function: name}
	case statusInternal:
		return &rounding.WriteError{}
	}
	// Status 1 (invalid input) and 4 (null pointer, which no wrapper causes).
	return &rounding.InvalidInputError{Name: name, Reason: text(info.reason[:])}
}

// scalar64 runs a C call with a double result and returns its value or error.
func scalar64(call func(out *C.double, info *C.rm_rounding_detail) C.int32_t) (float64, error) {
	var out C.double
	var info C.rm_rounding_detail
	if status := call(&out, &info); status != statusOK {
		return 0, failure(status, &info)
	}
	return float64(out), nil
}

// scalar32 runs a C call with a float result and returns its value or error.
func scalar32(call func(out *C.float, info *C.rm_rounding_detail) C.int32_t) (float32, error) {
	var out C.float
	var info C.rm_rounding_detail
	if status := call(&out, &info); status != statusOK {
		return 0, failure(status, &info)
	}
	return float32(out), nil
}

// writeText asks the C call for the size, then for the text, and writes the
// text to out in one call. call gets a buffer (or nil), its capacity, and the
// place for the size.
func writeText(out io.Writer, call func(buf *C.uint8_t, capacity C.size_t, needed *C.size_t, info *C.rm_rounding_detail) C.int32_t) error {
	var needed C.size_t
	var info C.rm_rounding_detail
	if status := call(nil, 0, &needed, &info); status != statusOK {
		return failure(status, &info)
	}
	buf := make([]C.uint8_t, needed)
	if needed > 0 {
		if status := call(&buf[0], needed, &needed, &info); status != statusOK {
			return failure(status, &info)
		}
	}
	bytes := make([]byte, needed)
	for i := range bytes {
		bytes[i] = byte(buf[i])
	}
	if _, err := out.Write(bytes); err != nil {
		return &rounding.WriteError{}
	}
	return nil
}

// RoundDecimals calls the Rust function round_decimals for a float64.
func RoundDecimals(x float64, decimals int32, mode rounding.Mode, reading rounding.Reading) (float64, error) {
	return scalar64(func(out *C.double, info *C.rm_rounding_detail) C.int32_t {
		return C.rm_rounding_round_decimals(C.double(x), C.int32_t(decimals), C.int32_t(mode), C.int32_t(reading), out, info)
	})
}

// RoundDecimalsF32 calls the Rust function round_decimals for a float32.
func RoundDecimalsF32(x float32, decimals int32, mode rounding.Mode, reading rounding.Reading) (float32, error) {
	return scalar32(func(out *C.float, info *C.rm_rounding_detail) C.int32_t {
		return C.rm_rounding_round_decimals_f32(C.float(x), C.int32_t(decimals), C.int32_t(mode), C.int32_t(reading), out, info)
	})
}

// RoundSignificant calls the Rust function round_significant for a float64.
func RoundSignificant(x float64, figures uint32, mode rounding.Mode, reading rounding.Reading) (float64, error) {
	return scalar64(func(out *C.double, info *C.rm_rounding_detail) C.int32_t {
		return C.rm_rounding_round_significant(C.double(x), C.uint32_t(figures), C.int32_t(mode), C.int32_t(reading), out, info)
	})
}

// RoundSignificantF32 calls the Rust function round_significant for a float32.
func RoundSignificantF32(x float32, figures uint32, mode rounding.Mode, reading rounding.Reading) (float32, error) {
	return scalar32(func(out *C.float, info *C.rm_rounding_detail) C.int32_t {
		return C.rm_rounding_round_significant_f32(C.float(x), C.uint32_t(figures), C.int32_t(mode), C.int32_t(reading), out, info)
	})
}

// RoundToMultiple calls the Rust function round_to_multiple for a float64.
func RoundToMultiple(x, step float64, mode rounding.Mode, reading rounding.Reading) (float64, error) {
	return scalar64(func(out *C.double, info *C.rm_rounding_detail) C.int32_t {
		return C.rm_rounding_round_to_multiple(C.double(x), C.double(step), C.int32_t(mode), C.int32_t(reading), out, info)
	})
}

// RoundToMultipleF32 calls the Rust function round_to_multiple for a float32.
func RoundToMultipleF32(x, step float32, mode rounding.Mode, reading rounding.Reading) (float32, error) {
	return scalar32(func(out *C.float, info *C.rm_rounding_detail) C.int32_t {
		return C.rm_rounding_round_to_multiple_f32(C.float(x), C.float(step), C.int32_t(mode), C.int32_t(reading), out, info)
	})
}

// WriteFixed calls the Rust function write_fixed for a float64.
func WriteFixed(x float64, decimals uint32, mode rounding.Mode, reading rounding.Reading, out io.Writer) error {
	return writeText(out, func(buf *C.uint8_t, capacity C.size_t, needed *C.size_t, info *C.rm_rounding_detail) C.int32_t {
		return C.rm_rounding_write_fixed(C.double(x), C.uint32_t(decimals), C.int32_t(mode), C.int32_t(reading), buf, capacity, needed, info)
	})
}

// WriteFixedF32 calls the Rust function write_fixed for a float32.
func WriteFixedF32(x float32, decimals uint32, mode rounding.Mode, reading rounding.Reading, out io.Writer) error {
	return writeText(out, func(buf *C.uint8_t, capacity C.size_t, needed *C.size_t, info *C.rm_rounding_detail) C.int32_t {
		return C.rm_rounding_write_fixed_f32(C.float(x), C.uint32_t(decimals), C.int32_t(mode), C.int32_t(reading), buf, capacity, needed, info)
	})
}

// WriteScientific calls the Rust function write_scientific for a float64.
func WriteScientific(x float64, decimals uint32, mode rounding.Mode, reading rounding.Reading, out io.Writer) error {
	return writeText(out, func(buf *C.uint8_t, capacity C.size_t, needed *C.size_t, info *C.rm_rounding_detail) C.int32_t {
		return C.rm_rounding_write_scientific(C.double(x), C.uint32_t(decimals), C.int32_t(mode), C.int32_t(reading), buf, capacity, needed, info)
	})
}

// WriteScientificF32 calls the Rust function write_scientific for a float32.
func WriteScientificF32(x float32, decimals uint32, mode rounding.Mode, reading rounding.Reading, out io.Writer) error {
	return writeText(out, func(buf *C.uint8_t, capacity C.size_t, needed *C.size_t, info *C.rm_rounding_detail) C.int32_t {
		return C.rm_rounding_write_scientific_f32(C.float(x), C.uint32_t(decimals), C.int32_t(mode), C.int32_t(reading), buf, capacity, needed, info)
	})
}

// DivideRounded calls the Rust function divide_rounded.
func DivideRounded(a, b int64, mode rounding.Mode) (int64, error) {
	var out C.int64_t
	var info C.rm_rounding_detail
	if status := C.rm_rounding_divide_rounded(C.int64_t(a), C.int64_t(b), C.int32_t(mode), &out, &info); status != statusOK {
		return 0, failure(status, &info)
	}
	return int64(out), nil
}
