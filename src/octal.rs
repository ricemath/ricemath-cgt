//! Octal games: the Grundy values of one heap and the period that the octal periodicity
//! theorem proves.
//!
//! Status: planned. Row `OCTAL-GAMES` writes this module and its test file `tests/octal.rs`,
//! and sets `status: implemented` in `spec/octal.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn octal_grundy(code: &str, out: &mut [u32]) -> Result<(), Error>
//! pub fn octal_period(code: &str, out: &mut [u32]) -> Result<Option<(usize, usize)>, Error>
//! ```
//!
//! The code (checked first): the text `0.` and then 1 to 32 octal digits `d1 d2 ... dt`, the
//! last digit not 0; else `Error::InvalidInput` with the name `"code"`. Digit `dj` says how a
//! move may take `j` tokens from one heap of `n >= j`: bit 1, when it takes the whole heap
//! (`n = j`); bit 2, when it leaves one heap (`n - j >= 1`); bit 4, when it leaves two
//! nonempty heaps `a + b = n - j`, `a, b >= 1`. Kayles is `0.77`, Dawson's Kayles `0.07`.
//!
//! Outputs and method:
//!
//! ```text
//! octal_grundy: out[n] = G(n) for n = 0 .. out.len() - 1,
//!     G(n) = mex of: 0 (take all), G(n - j) (leave one), G(a) ^ G(n - j - a) for
//!     1 <= a <= (n - j) / 2 (leave two), over the digits that allow each move.
//!     The mex is found in a stack bit set of 8192 bits ([u64; 128]); a value of 8192 or
//!     more is Error::NoValue.
//! octal_period: fills out as octal_grundy, then gives the first p = 1, 2, ... (smallest
//!     period) for which, with n0 = the smallest index such that out[n + p] = out[n] for
//!     every n0 <= n < out.len() - p, the certificate 2 n0 + p + t <= out.len() holds
//!     (t = the number of digits); then Some((n0, p)). By the octal periodicity theorem
//!     G(n + p) = G(n) for every n >= n0. No such p: None.
//! ```
//!
//! No allocation. The cost is O(n^2 t) for `n = out.len()`.
