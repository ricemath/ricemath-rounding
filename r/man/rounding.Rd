\name{rounding}
\alias{rounding}
\alias{round_decimals}
\alias{round_decimals_f32}
\alias{round_significant}
\alias{round_significant_f32}
\alias{round_to_multiple}
\alias{round_to_multiple_f32}
\alias{divide_rounded}
\alias{write_fixed}
\alias{write_fixed_f32}
\alias{write_scientific}
\alias{write_scientific_f32}
\title{Round a Number with a Stated Rule}
\description{Round a scalar number to decimal places, significant figures or a
multiple. Write fixed or scientific text with one rounding. Divide whole numbers
with one of seven modes. Each function calls the C library.}
\usage{
round_decimals(x, decimals, mode = "half_even", reading = "exact")
round_decimals_f32(x, decimals, mode = "half_even", reading = "exact")
round_significant(x, figures, mode = "half_even", reading = "exact")
round_significant_f32(x, figures, mode = "half_even", reading = "exact")
round_to_multiple(x, step, mode = "half_even", reading = "exact")
round_to_multiple_f32(x, step, mode = "half_even", reading = "exact")
write_fixed(x, decimals, mode = "half_even", reading = "exact")
write_fixed_f32(x, decimals, mode = "half_even", reading = "exact")
write_scientific(x, decimals, mode = "half_even", reading = "exact")
write_scientific_f32(x, decimals, mode = "half_even", reading = "exact")
divide_rounded(a, b, mode = "half_even")
}
\arguments{
\item{x}{One finite number. An \code{_f32} function first converts it to binary32.}
\item{decimals}{A whole count of places. For rounding, -1100 to 1100.
Negative values round left of the point. For text, 0 to 1100.
Scientific text counts places after the first digit.}
\item{figures}{A whole count from 1 to 4294967295. Leading zeros do not count.}
\item{step}{One finite positive number, in the same units as \code{x}.}
\item{mode}{One of \code{half_even}, \code{half_up}, \code{half_down},
\code{up}, \code{down}, \code{ceiling}, \code{floor}.}
\item{reading}{\code{exact} uses the exact binary value.
\code{shortest} uses the shortest decimal text that gives the same float.}
\item{a, b}{Signed 64-bit whole numbers as decimal strings.
A numeric input must be a whole number with absolute value at most
9007199254740991. The divisor \code{b} must not be zero.}
}
\value{Rounding functions return one numeric value in the units of \code{x}.
Writers return one character string, with trailing zeros.
Integer division returns one decimal string. It preserves every bit of an i64.}
\details{Half-even sends a tie to the even digit. Half-up sends a tie away from
zero. Half-down sends it toward zero. Up rounds away from zero. Down rounds
toward zero. Ceiling rounds toward positive infinity. Floor rounds toward
negative infinity. The nearest modes choose the nearest result outside a tie.

Bad input or overflow raises an R error. The message names the argument and
rule. A C error also includes its status: 1 input, 2 length, 3 overflow,
4 null pointer, 5 internal error. Catch an error with \code{tryCatch}.
Zero results keep the input sign. All inputs are scalar; vectors are rejected.
Use \code{vapply} to apply a function to a vector.}
\examples{
stopifnot(identical(round_decimals(2.5, 0), 2))
stopifnot(identical(round_decimals_f32(2.5, 0), 2))
stopifnot(identical(round_significant(1.25, 2), 1.2))
stopifnot(identical(round_significant_f32(1.25, 2), as.double(1.2000000476837158)))
stopifnot(identical(round_to_multiple(1.25, 0.5), 1))
stopifnot(identical(round_to_multiple_f32(1.25, 0.5), 1))
stopifnot(identical(divide_rounded("5", "2"), "2"))
stopifnot(identical(write_fixed(1.5, 2), "1.50"))
stopifnot(identical(write_fixed_f32(1.5, 2), "1.50"))
stopifnot(identical(write_scientific(1.5, 2), "1.50e0"))
stopifnot(identical(write_scientific_f32(1.5, 2), "1.50e0"))
print(round_decimals(2.5, 0, "half_even", "exact"))
cat(write_fixed(2.675, 2, "half_up", "shortest"), "\n", sep = "")
}
