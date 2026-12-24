# Install the Go module

The module path is `ricemath.com/rounding`. It needs Go 1.24 or newer and uses only the standard library.

The module is not published yet. Use it from a clone:

```text
require ricemath.com/rounding v0.0.0
replace ricemath.com/rounding => ../ricemath-rounding/go
```

Then import it with `rounding "ricemath.com/rounding"`.
After the first release, run `go get ricemath.com/rounding@<version>`.
