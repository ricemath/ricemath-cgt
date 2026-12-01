//! Positions of nim and its variants: the winning move of nim, misere nim, and Moore's
//! `Nim_k`.
//!
//! Status: planned. Row `NIM-POSITIONS` writes this module and its test file
//! `tests/nimpos.rs`, and sets `status: implemented` in `spec/nimpos.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn nim_winning_move(heaps: &[u64]) -> Option<(usize, u64)>
//! pub fn misere_nim_is_p_position(heaps: &[u64]) -> bool
//! pub fn moore_nim_is_p_position(heaps: &[u64], k: u32) -> Result<bool, Error>
//! ```
//!
//! Inputs: `heaps` are the heap sizes (any length, 0 allowed; the empty slice is the
//! position with no heap). A P-position is a position that the player to move loses.
//!
//! Outputs and method:
//!
//! ```text
//! nim_winning_move: s = the nim sum (xor) of the heaps; None when s = 0 (a P-position);
//!     else Some((i, heaps[i] ^ s)) for the FIRST index i with heaps[i] ^ s < heaps[i]
//! misere_nim_is_p_position (Bouton): when every heap is 0 or 1, true exactly when the
//!     number of heaps of size 1 is odd; else true exactly when the nim sum is 0
//! moore_nim_is_p_position (Moore's Nim_k, a move takes from 1 to k heaps):
//!     k = 0 is Error::InvalidInput with the name "k"; true exactly when, for every bit
//!     position b, the number of heaps with bit b set is divisible by k + 1
//! ```
//!
//! No allocation.
