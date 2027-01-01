library(ricemathrounding)

test_that("Given the header, every function has an R entry point", {
  header <- readLines(file.path(Sys.getenv("ROUNDING_REPO"), "capi/include/ricemath_rounding.h"))
  declarations <- grep("^int32_t rm_rounding_", header, value = TRUE)
  names <- sub("^int32_t rm_rounding_([a-z0-9_]+).*", "\\1", declarations)
  expect_gt(length(names), 0L)
  page <- readLines(file.path(Sys.getenv("ROUNDING_REPO"), "docs/language-coverage.md"))
  for (name in names) {
    bound <- name %in% getNamespaceExports("ricemathrounding")
    if (!bound && endsWith(name, "_batch")) {
      scalar <- sub("_batch$", "", name)
      expect_true(scalar %in% getNamespaceExports("ricemathrounding"), info = name)
      reason <- paste0("| r | round_*_batch | This binding has a scalar call interface. ",
                       "The batch ABI takes C slice records and caller-owned output. ",
                       "Use the C or Python buffer interface for table calls. |")
      expect_true(reason %in% page, info = name)
    } else if (!bound) {
      expect_true(grepl("_(ratio|i64)$", name), info = name)
      expect_true(sub("_(ratio|i64)$", "", name) %in% names, info = name)
      reason <- paste0("| r | ", name,
                       " | The forms of this language come with its own task. |")
      expect_true(reason %in% page, info = name)
    } else {
      expect_true(is.function(getExportedValue("ricemathrounding", name)), info = name)
    }
  }
})

test_that("Given rejected input, calls raise an error and later calls work", {
  expect_error(round_decimals(Inf, 2), "x:")
  expect_error(round_decimals(NaN, 2), "x:")
  expect_error(round_significant(1, 0), "figures:")
  expect_error(round_to_multiple(1, 0), "step:")
  expect_error(write_fixed(1, 1101), "decimals:")
  expect_error(divide_rounded("1", "0"), "b:")
  expect_error(divide_rounded("-9223372036854775808", "-1"), "does not fit")
  expect_error(round_decimals(1, 2, "bad"), "mode:")
  expect_error(round_decimals(1, 2, reading = "bad"), "reading:")
  expect_error(round_decimals(c(1, 2), 2), "x:")
  expect_error(round_decimals(1, 1.5), "decimals:")
  expect_error(round_significant(1, -1), "figures:")
  expect_error(divide_rounded(2^53, 1), "a:")
  expect_error(divide_rounded("9223372036854775808", "1"), "a:")
  expect_error(divide_rounded("1x", "1"), "a:")
  expect_identical(divide_rounded("9223372036854775807", "1"), "9223372036854775807")
  expect_identical(divide_rounded("-9223372036854775808", "1"), "-9223372036854775808")
  expect_identical(round_decimals(2.5, 0), 2)
})

test_that("Given the user example, its output is reproducible", {
  expect_output(print(round_decimals(2.5, 0, "half_even", "exact")), "[1] 2", fixed = TRUE)
  expect_output(cat(write_fixed(2.675, 2, "half_up", "shortest"), "\n", sep = ""), "2.68", fixed = TRUE)
})

test_that("Given any float entry point, nonfinite input raises a recoverable error", {
  for (name in c("round_decimals", "round_significant", "round_to_multiple",
                 "write_fixed", "write_scientific")) {
    for (suffix in c("", "_f32")) {
      fn <- getExportedValue("ricemathrounding", paste0(name, suffix))
      for (bad in c(Inf, -Inf, NaN, NA_real_)) {
        expect_error(fn(bad, 2), "x:")
      }
      expect_error(fn(1, NA_real_), if (name == "round_to_multiple") "step:" else ":")
      expect_error(fn(numeric(), 2), "x:")
      expect_error(fn("1", 2), "x:")
      expect_error(fn(1, 2, reading = NA_character_), "reading:")
      expect_error(fn(1, 2, mode = character()), "mode:")
      expect_error(fn(1, 2, mode = c("up", "down")), "mode:")
      expect_false(inherits(tryCatch(fn(1.5, 2), error = identity), "error"))
    }
  }
  expect_error(divide_rounded(NA_integer_, 1), "a:")
  expect_error(divide_rounded("", "1"), "a:")
  expect_error(divide_rounded(" 1", "1"), "a:")
  expect_error(divide_rounded("1", "-9223372036854775809"), "b:")
})
