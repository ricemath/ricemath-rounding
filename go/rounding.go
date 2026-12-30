package rounding

// Version is the version of the Rust crate in this repository.
const Version = "0.1.0"

// Float is a float32 or float64 type, including named types.
type Float interface {
	~float32 | ~float64
}
