\name{ricemath.cgt-package}
\alias{ricemath.cgt-package}
\alias{ricemath.cgt}
\alias{cgt_version}
\alias{nim_product}
\alias{nim_square}
\alias{nim_power}
\alias{nim_inverse}
\alias{nim_sqrt}
\alias{nim_trace}
\alias{nim_order}
\alias{nim_discrete_log}
\alias{nim_is_primitive}
\alias{nim_product_128}
\alias{nim_square_128}
\alias{nim_power_128}
\alias{nim_inverse_128}
\alias{nim_winning_move}
\alias{misere_nim_is_p_position}
\alias{moore_nim_is_p_position}
\alias{staircase_nim_winning_move}
\alias{lasker_nim_grundy}
\alias{lasker_nim_is_p_position}
\alias{subtraction_grundy}
\alias{subtraction_period}
\alias{octal_grundy}
\alias{octal_period}
\alias{hex_grundy}
\alias{birthday}
\alias{simplest_between}
\alias{sign_expansion}
\alias{from_sign_expansion}
\alias{canonical_options}
\alias{thermograph_of_number}
\alias{blue_red_string_value}
\alias{green_tree_value}
\alias{green_graph_value}
\alias{wythoff_pair}
\alias{is_wythoff_p_position}
\alias{wythoff_winning_move}
\title{Exact Results for Two-Player Games with No Luck}
\description{
  Exact answers for nim and its variants, nimber arithmetic, subtraction, octal and
  hexadecimal games, Wythoff's game, Hackenbush and surreal numbers. Every result is exact.
}
\usage{
cgt_version()
nim_product(a, b)
nim_square(a)
nim_power(a, e)
nim_inverse(a)
nim_sqrt(a)
nim_trace(a)
nim_order(a)
nim_discrete_log(base, a)
nim_is_primitive(a)
nim_product_128(a, b)
nim_square_128(a)
nim_power_128(a, e)
nim_inverse_128(a)
nim_winning_move(heaps)
misere_nim_is_p_position(heaps)
moore_nim_is_p_position(heaps, k)
staircase_nim_winning_move(coins)
lasker_nim_grundy(n)
lasker_nim_is_p_position(heaps)
subtraction_grundy(set, n)
subtraction_period(set)
octal_grundy(code, n)
octal_period(code, n)
hex_grundy(code, n)
birthday(x)
simplest_between(lo = NULL, hi = NULL)
sign_expansion(x, n)
from_sign_expansion(signs)
canonical_options(x)
thermograph_of_number(x)
blue_red_string_value(blue)
green_tree_value(parent)
green_graph_value(edges)
wythoff_pair(k)
is_wythoff_p_position(a, b)
wythoff_winning_move(a, b)
}
\arguments{
  \item{a, b, e, base, k, n}{whole numbers. A number above 2^53 is given as text, for
    example \code{"18446744073709551615"}.}
  \item{heaps, coins}{a vector of whole numbers (or of text for large numbers).}
  \item{set, parent, edges}{a vector of whole numbers from 0 to 2^32 - 1.}
  \item{code}{the code of an octal or hexadecimal game, as text such as \code{"0.77"}.}
  \item{x, lo, hi}{a dyadic rational as text, such as \code{"-5/8"}, or a whole number.}
  \item{signs}{text of \code{+} and \code{-} signs.}
  \item{blue}{text of \code{B} and \code{R} letters.}
}
\value{
  Whole numbers above 2^53 and dyadic rationals are returned as text. A move is a list
  with \code{heap} (counted from 0) and \code{size}, or \code{NULL} when there is no move.
  An input that the library rejects raises an error of class \code{cgt_error}, with the
  fields \code{kind}, \code{field}, \code{reason} and \code{position}.
}
\examples{
nim_winning_move(c(3, 4, 5))
nim_product(2, 3)
}
