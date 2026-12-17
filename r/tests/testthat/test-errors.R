# Input that the C library rejects gives an R error, and the R process goes on.

test_that("an input the library rejects raises a classed error", {
  e <- tryCatch(nim_inverse(0), error = function(e) e)
  expect_s3_class(e, "cgt_invalid_input")
  expect_s3_class(e, "cgt_error")
  expect_s3_class(e, "error")
  expect_equal(e$kind, "invalid_input")
  expect_equal(e$field, "a")
  expect_true(nzchar(e$reason))
  expect_equal(nim_square(3), nim_product(3, 3)) # the process goes on
})

test_that("a result that does not fit raises no_value", {
  expect_error(wythoff_pair("7049000000000000000"), class = "cgt_no_value")
  expect_equal(wythoff_pair(0), list(a = "0", b = "0"))
})

test_that("each input kind is checked", {
  expect_error(moore_nim_is_p_position(c(1, 2, 3), 0), class = "cgt_invalid_input")
  expect_error(octal_grundy("1.07", 5), class = "cgt_invalid_input")
  expect_error(green_tree_value(c(0, 2)), class = "cgt_invalid_input")
  expect_error(sign_expansion("-9", 8), class = "cgt_invalid_input")
  expect_error(subtraction_grundy(numeric(0), 10), class = "cgt_invalid_input")
})

test_that("input of the wrong form is refused before the library runs", {
  expect_error(nim_square("abc"), class = "cgt_invalid_input")
  expect_error(nim_square(-1), class = "cgt_invalid_input")
  expect_error(nim_square(1.5), class = "cgt_invalid_input")
  expect_error(nim_square(2^60), class = "cgt_invalid_input")
  expect_error(nim_square(c(1, 2)), class = "cgt_invalid_input")
  expect_error(nim_square(NA_real_), class = "cgt_invalid_input")
  expect_error(nim_square("18446744073709551616"), class = "cgt_invalid_input")
  expect_error(birthday("3/6"), class = "cgt_invalid_input")
  expect_error(birthday("abc"), class = "cgt_invalid_input")
  expect_error(from_sign_expansion("+x"), class = "cgt_invalid_input")
  expect_error(blue_red_string_value("BX"), class = "cgt_invalid_input")
  expect_error(octal_grundy(5, 5), class = "cgt_invalid_input")
  expect_error(subtraction_grundy(c(1, -2), 5), class = "cgt_invalid_input")
  expect_error(nim_winning_move(c(1, -2)), class = "cgt_invalid_input")
})

test_that("a valid call after many failed calls still works", {
  for (i in 1:200) {
    try(nim_inverse(0), silent = TRUE)
  }
  expect_equal(nim_product(2, 3), "1")
})
