//! Hackenbush: the value of a Blue-Red string and of a Green tree.
//!
//! Status: planned. Row `HACKENBUSH` writes this module and its test file
//! `tests/hackenbush.rs`, and sets `status: implemented` in `spec/hackenbush.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn blue_red_string_value(blue: &[bool]) -> Result<Dyadic, Error>
//! pub fn green_tree_value(parent: &[u32]) -> Result<u64, Error>
//! ```
//!
//! Inputs and outputs:
//!
//! ```text
//! blue_red_string_value: a string of edges from the ground up, blue[i] = true for a blue
//!     (Left) edge, false for a red (Right) edge; the empty string is 0.
//!     Berlekamp's rule: r = the length of the first run of one colour; value =
//!     s r + sum_{i >= r} s_i / 2^(i + 1 - r)  (s, s_i = +1 blue, -1 red; i from 0).
//!     A value outside the type (exponent above 62): Error::NoValue.
//! green_tree_value: a rooted tree of green edges; vertex 0 is the ground; vertex
//!     i = 1 .. parent.len() has the edge to its parent parent[i - 1] < i. The value is a
//!     nimber (the Grundy value). parent[i - 1] >= i, or more than 256 edges:
//!     Error::InvalidInput "parent". The empty slice is 0.
//!     Colon principle: v(vertex) = nim sum over its children c of (v(c) + 1); the value is
//!     v(0). Go from the last vertex to the first with a stack array [u64; 257].
//! ```
//!
//! No allocation.
