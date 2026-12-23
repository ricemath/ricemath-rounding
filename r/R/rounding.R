#' Round a number with a stated rule.
#'
#' The scalar functions return a number, text, or an error that names the
#' argument and rule. See the rounding help page for limits and units.
#' @examples
#' round_decimals(2.5, 0, "half_even", "exact")
#' write_fixed(2.675, 2, "half_up", "shortest")
NULL

mode_code <- function(mode) {
  modes <- c("half_even", "half_up", "half_down", "up", "down", "ceiling", "floor")
  if (!is.character(mode) || length(mode) != 1L || is.na(mode) || !mode %in% modes)
    stop("mode: must be a mode name", call. = FALSE)
  as.integer(match(mode, modes) - 1L)
}

reading_code <- function(reading) {
  if (!is.character(reading) || length(reading) != 1L || is.na(reading) ||
      !reading %in% c("exact", "shortest"))
    stop("reading: must be exact or shortest", call. = FALSE)
  as.integer(match(reading, c("exact", "shortest")) - 1L)
}

round_call <- function(op, x, arg, mode, reading) {
  .Call(C_rounding_call, as.integer(op), x, arg, mode_code(mode), reading_code(reading))
}

#' Round to decimal places. Negative places round left of the point.
#' Errors name invalid input or overflow. Example: round_decimals(2.5, 0).
round_decimals <- function(x, decimals, mode = "half_even", reading = "exact") {
  round_call(0L, x, decimals, mode, reading)
}
#' Round to decimal places as a 32-bit float.
#' Errors name invalid input or overflow. Example: round_decimals_f32(2.5, 0).
round_decimals_f32 <- function(x, decimals, mode = "half_even", reading = "exact") {
  round_call(1L, x, decimals, mode, reading)
}
#' Round to significant figures.
#' Errors name invalid input or overflow. Example: round_significant(1.25, 2).
round_significant <- function(x, figures, mode = "half_even", reading = "exact") {
  round_call(2L, x, figures, mode, reading)
}
#' Round to significant figures as a 32-bit float.
#' Errors name invalid input or overflow. Example: round_significant_f32(1.25, 2).
round_significant_f32 <- function(x, figures, mode = "half_even", reading = "exact") {
  round_call(3L, x, figures, mode, reading)
}
#' Round to a multiple of a positive step.
#' Errors name invalid input or overflow. Example: round_to_multiple(1.25, 0.5).
round_to_multiple <- function(x, step, mode = "half_even", reading = "exact") {
  round_call(4L, x, step, mode, reading)
}
#' Round to a multiple as a 32-bit float.
#' Errors name invalid input or overflow. Example: round_to_multiple_f32(1.25, 0.5).
round_to_multiple_f32 <- function(x, step, mode = "half_even", reading = "exact") {
  round_call(5L, x, step, mode, reading)
}
#' Write fixed decimal text, with one rounding.
#' Errors name invalid input or overflow. Example: write_fixed(1.5, 2).
write_fixed <- function(x, decimals, mode = "half_even", reading = "exact") {
  round_call(6L, x, decimals, mode, reading)
}
#' Write fixed decimal text from a 32-bit float.
#' Errors name invalid input or overflow. Example: write_fixed_f32(1.5, 2).
write_fixed_f32 <- function(x, decimals, mode = "half_even", reading = "exact") {
  round_call(7L, x, decimals, mode, reading)
}
#' Write scientific decimal text, with one rounding.
#' Errors name invalid input or overflow. Example: write_scientific(1.5, 2).
write_scientific <- function(x, decimals, mode = "half_even", reading = "exact") {
  round_call(8L, x, decimals, mode, reading)
}
#' Write scientific decimal text from a 32-bit float.
#' Errors name invalid input or overflow. Example: write_scientific_f32(1.5, 2).
write_scientific_f32 <- function(x, decimals, mode = "half_even", reading = "exact") {
  round_call(9L, x, decimals, mode, reading)
}
#' Divide signed 64-bit integers and return a decimal string.
#' Errors name invalid input or overflow. Example: divide_rounded("5", "2").
divide_rounded <- function(a, b, mode = "half_even") {
  round_call(10L, a, b, mode, "exact")
}
