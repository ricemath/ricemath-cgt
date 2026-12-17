# Whole numbers above 2^53 cross as text; the checks below run before the C library.

.stop_cgt <- function(kind, field, reason, position = -1L) {
  stop(structure(
    class = c(paste0("cgt_", kind), "cgt_error", "error", "condition"),
    list(message = paste0(field, ": ", reason), call = NULL, kind = kind,
         field = field, reason = reason, position = position)
  ))
}

.call <- function(name, ...) {
  res <- .Call(cgt_call, name, list(...))
  if (inherits(res, "cgt_failure")) {
    .stop_cgt(res$kind, res$field, res$reason, res$position)
  }
  res
}

.u64 <- function(x, field = "a") {
  if (is.numeric(x) && length(x) == 1L && is.finite(x) && x >= 0 && x == floor(x) &&
        x <= 2^53) {
    return(format(x, scientific = FALSE, trim = TRUE))
  }
  if (is.character(x) && length(x) == 1L && grepl("^[0-9]{1,39}$", x)) {
    return(x)
  }
  .stop_cgt("invalid_input", field,
            "must be one whole number; pass a number above 2^53 as text")
}

.u64s <- function(x, field = "heaps") {
  if (is.null(x) || length(x) == 0L) {
    return(character(0))
  }
  vapply(as.list(x), .u64, "", field = field)
}

.num <- function(x, field) {
  if (is.null(x) || length(x) == 0L) {
    return(double(0))
  }
  if (is.numeric(x) && all(is.finite(x))) {
    return(as.double(x))
  }
  .stop_cgt("invalid_input", field, "must be numbers")
}

.num1 <- function(x, field) {
  if (is.numeric(x) && length(x) == 1L && is.finite(x)) {
    return(as.double(x))
  }
  .stop_cgt("invalid_input", field, "must be one number")
}

.dy <- function(x, field = "x") {
  if (is.numeric(x) && length(x) == 1L && is.finite(x) && x == floor(x) && abs(x) < 2^53) {
    return(format(x, scientific = FALSE, trim = TRUE))
  }
  if (is.character(x) && length(x) == 1L) {
    return(x)
  }
  .stop_cgt("invalid_input", field, "must be a whole number or text such as 3/8")
}

.text <- function(x, field) {
  if (is.character(x) && length(x) == 1L && !is.na(x)) {
    return(x)
  }
  .stop_cgt("invalid_input", field, "must be one text value")
}

cgt_version <- function() .call("version")

nim_product <- function(a, b) .call("nim_product", .u64(a, "a"), .u64(b, "b"))
nim_square <- function(a) .call("nim_square", .u64(a, "a"))
nim_power <- function(a, e) .call("nim_power", .u64(a, "a"), .u64(e, "e"))
nim_inverse <- function(a) .call("nim_inverse", .u64(a, "a"))
nim_sqrt <- function(a) .call("nim_sqrt", .u64(a, "a"))
nim_trace <- function(a) .call("nim_trace", .u64(a, "a"))
nim_order <- function(a) .call("nim_order", .u64(a, "a"))
nim_discrete_log <- function(base, a) .call("nim_discrete_log", .u64(base, "base"), .u64(a, "a"))
nim_is_primitive <- function(a) .call("nim_is_primitive", .u64(a, "a"))
nim_product_128 <- function(a, b) .call("nim_product_128", .u64(a, "a"), .u64(b, "b"))
nim_square_128 <- function(a) .call("nim_square_128", .u64(a, "a"))
nim_power_128 <- function(a, e) .call("nim_power_128", .u64(a, "a"), .u64(e, "e"))
nim_inverse_128 <- function(a) .call("nim_inverse_128", .u64(a, "a"))

nim_winning_move <- function(heaps) .call("nim_winning_move", .u64s(heaps))
misere_nim_is_p_position <- function(heaps) .call("misere_nim_is_p_position", .u64s(heaps))
moore_nim_is_p_position <- function(heaps, k) {
  .call("moore_nim_is_p_position", .u64s(heaps), .num1(k, "k"))
}
staircase_nim_winning_move <- function(coins) {
  .call("staircase_nim_winning_move", .u64s(coins, "coins"))
}
lasker_nim_grundy <- function(n) .call("lasker_nim_grundy", .u64(n, "n"))
lasker_nim_is_p_position <- function(heaps) .call("lasker_nim_is_p_position", .u64s(heaps))

subtraction_grundy <- function(set, n) {
  .call("subtraction_grundy", .num(set, "set"), .num1(n, "n"))
}
subtraction_period <- function(set) .call("subtraction_period", .num(set, "set"))
octal_grundy <- function(code, n) .call("octal_grundy", .text(code, "code"), .num1(n, "n"))
octal_period <- function(code, n) .call("octal_period", .text(code, "code"), .num1(n, "n"))
hex_grundy <- function(code, n) .call("hex_grundy", .text(code, "code"), .num1(n, "n"))

birthday <- function(x) .call("birthday", .dy(x))
simplest_between <- function(lo = NULL, hi = NULL) {
  .call("simplest_between", if (is.null(lo)) character(0) else .dy(lo, "lo"),
        if (is.null(hi)) character(0) else .dy(hi, "hi"))
}
sign_expansion <- function(x, n) .call("sign_expansion", .dy(x), .num1(n, "n"))
from_sign_expansion <- function(signs) .call("from_sign_expansion", .text(signs, "signs"))
canonical_options <- function(x) .call("canonical_options", .dy(x))
thermograph_of_number <- function(x) .call("thermograph_of_number", .dy(x))

blue_red_string_value <- function(blue) .call("blue_red_string_value", .text(blue, "blue"))
green_tree_value <- function(parent) .call("green_tree_value", .num(parent, "parent"))
green_graph_value <- function(edges) .call("green_graph_value", .num(edges, "edges"))

wythoff_pair <- function(k) .call("wythoff_pair", .u64(k, "k"))
is_wythoff_p_position <- function(a, b) .call("is_wythoff_p_position", .u64(a, "a"), .u64(b, "b"))
wythoff_winning_move <- function(a, b) .call("wythoff_winning_move", .u64(a, "a"), .u64(b, "b"))
