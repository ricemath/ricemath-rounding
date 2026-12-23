test_that("Given the repository fixtures, all calls agree with their results", {
  rows <- read.delim(file.path(Sys.getenv("ROUNDING_REPO"), "tests/fixtures/values.tsv"),
                     skip = 1, colClasses = "character", quote = "", comment.char = "",
                     na.strings = NULL, check.names = FALSE)
  seen <- character()
  # Compare binary32 results after one conversion, including signed zero.
  as_f32 <- function(x) readBin(writeBin(x, raw(), size = 4), "double", size = 4)
  failures <- character()
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]
    a <- strsplit(row$args, ";", fixed = TRUE)[[1]]
    name <- row[["function"]]
    if (name == "divide_rounded") {
      args <- list(a[[1]], a[[2]], a[[3]])
      want <- row$value
    } else if (startsWith(name, "format_")) {
      name <- sub("format_", "write_", name, fixed = TRUE)
      args <- list(as.double(a[[1]]), as.double(a[[2]]), a[[3]], a[[4]])
      want <- row$value
    } else {
      if (a[[1]] == "f32") name <- paste0(name, "_f32")
      args <- list(as.double(a[[2]]), as.double(a[[3]]), a[[4]], a[[5]])
      want <- as.double(row$value)
      if (a[[1]] == "f32") want <- as_f32(want)
    }
    seen <- union(seen, name)
    got <- tryCatch(do.call(getExportedValue("ricemathrounding", name), args), error = identity)
    if (nzchar(row$error)) {
      ok <- inherits(got, "error")
    } else {
      ok <- !inherits(got, "error") && identical(got, want)
      if (ok && is.numeric(want) && want == 0) ok <- identical(1 / got, 1 / want)
    }
    if (!ok) failures <- c(failures, paste("row", i, row[["function"]], row$args))
  }
  expect_identical(failures, character())
  expect_setequal(seen, c("round_decimals", "round_decimals_f32", "round_significant",
                          "round_to_multiple", "divide_rounded", "write_fixed", "write_scientific"))
  expect_gt(nrow(rows), 10000L)
})

test_that("Given binary32 inputs without fixtures, results agree with the C library", {
  reference <- Sys.getenv("ROUNDING_R_REFERENCE")
  expect_true(file.exists(reference))
  dll <- dyn.load(reference)
  on.exit(dyn.unload(reference))
  symbol <- getNativeSymbolInfo("rounding_reference", dll)
  rows <- read.delim(file.path(Sys.getenv("ROUNDING_REPO"), "tests/fixtures/values.tsv"),
                     skip = 1, colClasses = "character", quote = "", comment.char = "",
                     na.strings = NULL, check.names = FALSE)
  reference_names <- c("round_significant", "round_to_multiple", "format_fixed", "format_scientific")
  rows <- rows[rows[["function"]] %in% reference_names, ]
  failures <- character()
  modes <- c("half_even", "half_up", "half_down", "up", "down", "ceiling", "floor")
  for (i in seq_len(nrow(rows))) {
    a <- strsplit(rows$args[[i]], ";", fixed = TRUE)[[1]]
    op <- as.integer(match(rows[["function"]][[i]], reference_names) - 1L)
    if (op < 2L) a <- a[-1L]
    x <- as.double(a[[1]])
    d <- as.double(a[[2]])
    m <- as.integer(match(a[[3]], modes) - 1L)
    r <- as.integer(match(a[[4]], c("exact", "shortest")) - 1L)
    expected <- tryCatch(.Call(symbol, x, d, m, r, op), error = identity)
    name <- paste0(sub("format_", "write_", rows[["function"]][[i]], fixed = TRUE), "_f32")
    fn <- getExportedValue("ricemathrounding", name)
    got <- tryCatch(fn(x, d, a[[3]], a[[4]]), error = identity)
    ok <- if (inherits(expected, "error")) inherits(got, "error") else identical(got, expected)
    if (!ok) failures <- c(failures, rows$args[[i]])
  }
  expect_identical(failures, character())
  expect_gt(nrow(rows), 0L)
})
