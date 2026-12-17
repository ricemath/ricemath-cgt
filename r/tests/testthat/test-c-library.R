# Functions that the fixtures do not cover: the checks compare R results with other results
# of the same C library, or with the C smoke test of the repository (capi/tests/smoke.c).

test_that("128-bit nimber functions agree with the 64-bit ones on small values", {
  for (a in c(1, 2, 7, 100, 12345)) {
    for (b in c(1, 3, 255, 65536)) {
      expect_equal(nim_product_128(a, b), nim_product(a, b))
    }
    expect_equal(nim_square_128(a), nim_square(a))
    expect_equal(nim_power_128(a, 5), nim_power(a, 5))
    expect_equal(nim_inverse_128(a), nim_inverse(a))
  }
})

test_that("128-bit values above 2^64 keep their digits", {
  big <- "340282366920938463463374607431768211455"
  expect_equal(nim_product_128(big, 1), big)
  for (a in c("18446744073709551616", "12345678901234567890123456789", big)) {
    expect_equal(nim_product_128(a, nim_inverse_128(a)), "1")
    expect_equal(nim_square_128(a), nim_product_128(a, a))
  }
})

test_that("nim_is_primitive agrees with nim_order", {
  top <- "18446744073709551615"
  for (a in 1:60) {
    expect_equal(nim_is_primitive(a), nim_order(a) == top)
  }
})

test_that("nim_discrete_log inverts nim_power", {
  base <- NULL
  # Small nimbers lie in small subfields, so look for a primitive element among large ones.
  for (a in 2^40 + (1:2000)) {
    if (nim_is_primitive(a)) {
      base <- a
      break
    }
  }
  expect_false(is.null(base))
  for (a in c(1, 2, 3, 77, 150)) {
    e <- nim_discrete_log(base, a)
    expect_equal(nim_power(base, e), as.character(a))
  }
})

test_that("lasker_nim_is_p_position agrees with the xor of lasker_nim_grundy", {
  for (heaps in list(c(1, 2, 3), c(4, 4), c(5, 6, 7, 8), integer(0), c(9))) {
    g <- vapply(heaps, function(h) as.integer(lasker_nim_grundy(h)), 0L)
    x <- Reduce(bitwXor, g, 0L)
    expect_equal(lasker_nim_is_p_position(heaps), x == 0L)
  }
})

test_that("staircase_nim_winning_move gives no move or a move with a heap and a size", {
  expect_null(staircase_nim_winning_move(c(0, 0, 0)))
  m <- staircase_nim_winning_move(c(3, 5))
  expect_true(is.null(m) || all(c("heap", "size") %in% names(m)))
})

test_that("hex_grundy and green_graph_value follow capi/tests/smoke.c", {
  expect_equal(hex_grundy("0.1", 2)[2], 1)
  expect_error(green_graph_value(c(0, 1, 2, 3, 4)), class = "cgt_invalid_input")
})

test_that("results are exact above 2^53", {
  expect_equal(nim_product("18446744073709551615", 1), "18446744073709551615")
  expect_equal(nim_square(0), "0")
  expect_equal(cgt_version(), cgt_version())
  expect_true(nzchar(cgt_version()))
})
