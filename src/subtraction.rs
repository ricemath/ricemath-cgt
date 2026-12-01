//! Subtraction games: the Grundy values and their period.
//!
//! Status: planned. Row `SUBTRACTION-GAMES` writes this module and its test file
//! `tests/subtraction.rs`, and sets `status: implemented` in `spec/subtraction.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn subtraction_grundy(set: &[u32], out: &mut [u32]) -> Result<(), Error>
//! pub fn subtraction_period(set: &[u32]) -> Result<(usize, usize), Error>
//! ```
//!
//! The game: one heap of `n` tokens; a move takes `s` tokens, `s` in the subtraction set,
//! `s <= n`. Input rule (both functions, checked first): `set` is not empty, strictly
//! increasing, its first element is at least 1 and its last at most 64; else
//! `Error::InvalidInput` with the name `"set"`.
//!
//! Outputs and method:
//!
//! ```text
//! subtraction_grundy: out[n] = G(n) for n = 0 .. out.len() - 1,
//!     G(n) = mex { G(n - s) : s in set, s <= n }   (mex = the least natural number not in
//!     the set; every G(n) <= set.len() <= 64, so a u128 bit mask holds the options)
//! subtraction_period: (mu, lambda), the smallest lambda >= 1 and then the smallest
//!     mu >= 0 with G(n + lambda) = G(n) for every n >= mu.
//!     The state at n is the window (G(n), ..., G(n + w - 1)), w = max(set) (a [u8; 64]
//!     array); the next window follows from the window, so the sequence of windows is
//!     eventually periodic. Find the cycle of the windows by Brent's method (start: the
//!     window at n = 0; a power-of-two search for lambda, then two walkers lambda apart
//!     from n = 0 for mu). The mu and lambda of the windows are those of G.
//!     More than 2^24 steps without a cycle: Error::NoValue.
//! ```
//!
//! No allocation.
