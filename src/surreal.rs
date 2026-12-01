//! Surreal numbers with a finite birthday (the dyadic rationals): the birthday, the
//! simplest number between two numbers, sign expansions and the canonical form.
//!
//! Status: planned. Row `SURREAL-NUMBERS` writes this module and its test file
//! `tests/surreal.rs`, and sets `status: implemented` in `spec/surreal.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn birthday(x: Dyadic) -> u64
//! pub fn simplest_between(lo: Option<Dyadic>, hi: Option<Dyadic>) -> Result<Dyadic, Error>
//! pub fn sign_expansion(x: Dyadic, out: &mut [i8]) -> Result<usize, Error>
//! pub fn from_sign_expansion(signs: &[i8]) -> Result<Dyadic, Error>
//! pub fn canonical_options(x: Dyadic) -> (Option<Dyadic>, Option<Dyadic>)
//! ```
//!
//! Outputs and method (`x = m / 2^k` in lowest terms, the seed type `crate::Dyadic`):
//!
//! ```text
//! birthday: |x| for an integer; floor(|x|) + 1 + k for k >= 1
//! simplest_between: the number of the smallest birthday with lo < x < hi (None: no
//!     bound). lo >= hi: Error::InvalidInput "hi". 0 when lo < 0 < hi; else the integer
//!     nearest to 0 in the interval; else the dyadic of the smallest k in the interval
//!     (m = floor(lo 2^k) + 1, check m / 2^k < hi, k = 1, 2, ...). A result outside the
//!     type (k > 62, or an integer outside i64): Error::NoValue.
//! sign_expansion: writes +1 / -1 into out (s = the sign of x): |x| = n integer gives
//!     n times s; else n + 1 times s, one -s, then for each step of the binary search
//!     from n + 1/2 toward |x| (interval [n, n + 1] halved) s when |x| is above the
//!     midpoint, -s when below. Returns the length (= the birthday); 0 for x = 0.
//!     out shorter than the length: Error::InvalidInput "out".
//! from_sign_expansion: walk the tree from 0: lo, hi = no bound; for each sign: +1 sets
//!     lo = x, -1 sets hi = x; x = lo + 1 (no hi), hi - 1 (no lo), else (lo + hi) / 2.
//!     An entry other than +1 or -1: Error::InvalidInput "signs". A value outside the
//!     type: Error::NoValue. The empty slice gives 0.
//! canonical_options: (left, right) of the canonical form: 0 gives (None, None); an
//!     integer n > 0 gives (Some(n - 1), None); n < 0 gives (None, Some(n + 1));
//!     k >= 1 gives (Some(x - 1/2^k), Some(x + 1/2^k)).
//! ```
//!
//! Use the `try_*` and `checked_*` methods of `Dyadic` (exact; `None` or `NoValue` when a
//! result does not fit). No allocation.
