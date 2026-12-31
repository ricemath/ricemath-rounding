# Install the Go module

The module path is `ricemath.com/rounding`. It needs Go 1.24 or newer and uses only the standard library.

Install the module:

```text
go get ricemath.com/rounding@v0.1.0
```

If the registry does not have this version, use it from a clone:

```text
require ricemath.com/rounding v0.1.0
replace ricemath.com/rounding => ../ricemath-rounding/go
```

Then import it with `rounding "ricemath.com/rounding"`.
