//! Field functions of the nimbers below `2^64`: the square root, the trace and the
//! multiplicative order.
//!
//! Status: planned. Row `NIM-FIELD-FUNCTIONS` writes this module and its test file
//! `tests/nimfield.rs`, and sets `status: implemented` in `spec/nimfield.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn nim_sqrt(a: u64) -> u64
//! pub fn nim_trace(a: u64) -> u64
//! pub fn nim_order(a: u64) -> Result<u64, Error>
//! ```
//!
//! Outputs: `nim_sqrt(a)` is the one nimber `s` with `s (x) s = a` (the square is a
//! bijection of a field of characteristic 2). `nim_trace(a)` is the trace from the field of
//! `2^64` nimbers to `{0, 1}`: the nim sum of `a, a^2, a^4, ..., a^(2^63)` (0 or 1).
//! `nim_order(a)` is the smallest `n >= 1` with `a^n = 1` (a divisor of `2^64 - 1`); the
//! nimber 0 is `Error::InvalidInput` with the name `"a"`.
//!
//! Method (use `crate::nim::{nim_product, nim_square, nim_power}` from the seed):
//!
//! ```text
//! nim_sqrt(a)  = a^(2^63)                        (63 squarings of a)
//! nim_trace(a) = a ^ a^2 ^ a^4 ^ ... ^ a^(2^63)  (64 terms, each the square of the last)
//! nim_order(a): n = 2^64 - 1; for each prime p of
//!     2^64 - 1 = 3 * 5 * 17 * 257 * 641 * 65537 * 6700417
//!   while p divides n and a^(n / p) = 1: n = n / p
//! ```
//!
//! No allocation; the seven primes are a constant array.
