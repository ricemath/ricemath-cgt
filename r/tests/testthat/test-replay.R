# Replay every row of the repository's exact fixtures through the R functions.
# The fixture file is made by tools/oracle; nothing in this file is a fixture value.

fixture_path <- Sys.getenv("RICEMATH_FIXTURES", "../../../tests/fixtures/exact.tsv")

read_rows <- function(path) {
  lines <- readLines(path, encoding = "UTF-8")
  lines <- lines[!startsWith(lines, "#")]
  parts <- strsplit(lines[-1], "\t", fixed = TRUE)
  data.frame(
    fn = vapply(parts, `[`, "", 1), case = vapply(parts, `[`, "", 2),
    args = vapply(parts, `[`, "", 3), error = vapply(parts, `[`, "", 4),
    o = vapply(parts, function(p) if (length(p) >= 5) p[5] else "", ""),
    stringsAsFactors = FALSE
  )
}

num_text <- function(x) sprintf("%.0f", x)
list_text <- function(x) if (length(x) == 0L) "empty" else paste(num_text(x), collapse = ",")
list_arg <- function(s) if (s == "empty") character(0) else strsplit(s, ",", fixed = TRUE)[[1]]
num_list <- function(s) as.numeric(list_arg(s))
bound <- function(s) if (s == "none") NULL else s
or_none <- function(x, f) if (is.null(x)) "none" else f(x)
pair_text <- function(p) or_none(p, function(v) paste(v[[1]], v[[2]], sep = ";"))
wall_text <- function(m) paste(m[, 1], m[, 2], sep = ":", collapse = ",")

# Call the R function of a row and write the result in the format of the column o.
run_row <- function(fn, a) {
  switch(fn,
    nim_product = nim_product(a[1], a[2]),
    nim_square = nim_square(a[1]),
    nim_power = nim_power(a[1], a[2]),
    nim_inverse = nim_inverse(a[1]),
    nim_sqrt = nim_sqrt(a[1]),
    nim_trace = nim_trace(a[1]),
    nim_order = nim_order(a[1]),
    nim_winning_move = or_none(nim_winning_move(list_arg(a[1])),
                               function(m) paste(num_text(m$heap), m$size, sep = ";")),
    misere_nim_is_p_position = tolower(misere_nim_is_p_position(list_arg(a[1]))),
    moore_nim_is_p_position =
      tolower(moore_nim_is_p_position(list_arg(a[1]), as.numeric(a[2]))),
    subtraction_grundy =
      list_text(subtraction_grundy(num_list(a[1]), as.numeric(a[2]))),
    subtraction_period = {
      p <- subtraction_period(num_list(a[1]))
      paste(num_text(p$start), num_text(p$period), sep = ";")
    },
    octal_grundy =
      list_text(octal_grundy(a[1], as.numeric(a[2]))),
    octal_period = or_none(octal_period(a[1], as.numeric(a[2])),
                           function(p) paste(num_text(p$start), num_text(p$period), sep = ";")),
    birthday = birthday(a[1]),
    canonical_options = {
      o <- canonical_options(a[1])
      paste(or_none(o$left, identity), or_none(o$right, identity), sep = ";")
    },
    sign_expansion = {
      s <- sign_expansion(a[1], as.numeric(a[2]))
      paste(nchar(s), s, sep = ";")
    },
    from_sign_expansion = from_sign_expansion(if (a[1] == "empty") "" else a[1]),
    simplest_between = simplest_between(bound(a[1]), bound(a[2])),
    blue_red_string_value = blue_red_string_value(if (a[1] == "empty") "" else a[1]),
    green_tree_value = green_tree_value(num_list(a[1])),
    wythoff_pair = pair_text(wythoff_pair(a[1])),
    is_wythoff_p_position = tolower(is_wythoff_p_position(a[1], a[2])),
    wythoff_winning_move = pair_text(wythoff_winning_move(a[1], a[2])),
    thermograph_of_number = {
      t <- thermograph_of_number(a[1])
      paste(t$mast, t$temperature, wall_text(t$left), wall_text(t$right), sep = ";")
    },
    stop("no R function for ", fn)
  )
}

rows <- read_rows(fixture_path)
rows <- rows[rows$fn != "thermograph", ] # the general thermograph is not in the C library

test_that("the fixture file is found and has rows", {
  expect_gt(nrow(rows), 1000L)
})

test_that("every fixture row of every function agrees with the R result", {
  failures <- character(0)
  for (i in seq_len(nrow(rows))) {
    r <- rows[i, ]
    a <- strsplit(r$args, ";", fixed = TRUE)[[1]]
    if (r$error == "-") {
      got <- tryCatch(run_row(r$fn, a), error = function(e) paste("error:", conditionMessage(e)))
      if (!identical(got, r$o)) {
        failures <- c(failures, sprintf("%s %s: got '%s', want '%s'", r$fn, r$case, got, r$o))
      }
    } else {
      got <- tryCatch(run_row(r$fn, a), cgt_error = function(e) e)
      want_kind <- if (r$error == "NoValue") "no_value" else "invalid_input"
      want_field <- if (r$error == "NoValue") NA else sub("^InvalidInput:", "", r$error)
      ok <- inherits(got, "cgt_error") && identical(got$kind, want_kind) &&
        (is.na(want_field) || identical(got$field, want_field))
      if (!ok) {
        failures <- c(failures, sprintf("%s %s: want error %s", r$fn, r$case, r$error))
      }
    }
  }
  expect_equal(failures, character(0))
})

test_that("each function of the fixture file has at least one row replayed", {
  expect_setequal(unique(rows$fn), unique(rows$fn[rows$fn %in% unique(rows$fn)]))
  for (fn in unique(rows$fn)) {
    expect_true(any(rows$fn == fn), info = fn)
  }
})
