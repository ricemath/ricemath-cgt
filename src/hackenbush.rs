//! Hackenbush: the value of a Blue-Red string and of a Green tree.
//!
//! Status: implemented. Row `HACKENBUSH` writes this module and its test file
//! `tests/hackenbush.rs`, and sets `status: implemented` in `spec/hackenbush.yaml`.
//!
//! [`blue_red_string_value`] is Berlekamp's rule for a string of blue and red edges.
//! [`green_tree_value`] is the colon principle for a rooted tree of green edges (at most
//! 256 edges), evaluated from the last vertex down in a stack array of 257 nimbers.
//! Neither function allocates.

use crate::Dyadic;
use crate::error::{Error, invalid, overflow};

/// Largest number of edges of a Green Hackenbush tree in this crate.
const MAX_EDGES: usize = 256;
/// Ground plus one vertex per edge.
const VERTICES: usize = MAX_EDGES + 1;
/// Why a Green tree has too many edges.
const TOO_MANY: &str = "a green Hackenbush tree has at most 256 edges";
/// Why a parent index is not strictly below its vertex.
const BAD_INDEX: &str = "a parent index is at or above its vertex";

/// `+1` for a blue edge and `-1` for a red edge.
const fn edge_sign(blue_edge: bool) -> i64 {
    if blue_edge { 1 } else { -1 }
}

/// The value of a Blue-Red Hackenbush string, by Berlekamp's rule.
///
/// `blue[i]` is `true` for a blue (Left) edge and `false` for a red (Right) edge.
/// Edges run from the ground up: index 0 is the edge at the ground. The empty string
/// has value 0.
///
/// Let `r` be the length of the first run of one colour, and let `s` and `s_i` be
/// `+1` for blue and `-1` for red. The value is `s * r + sum_{i >= r} s_i / 2^(i + 1 - r)`
/// (`i` from 0).
///
/// # Usage
///
/// Evaluate a single Blue-Red stalk; use [`green_tree_value`] for green trees.
/// The boolean edges run from ground upward (`true` is blue); do not reverse them.
/// The empty slice is zero; the exact value must fit an `i64` numerator and
/// a reduced denominator exponent at most 62.
///
/// # Errors
///
/// [`Error::NoValue`] when the value does not fit a [`Dyadic`] (an exponent above 62, or
/// a numerator outside `i64`).
///
/// # Examples
///
/// ```
/// use ricemath_cgt::{blue_red_string_value, Dyadic};
/// assert_eq!(blue_red_string_value(&[true, false]).unwrap(), Dyadic::new(1, 1).unwrap());
/// ```
///
/// # See also
///
/// [`green_tree_value`] evaluates green trees; [`crate::from_sign_expansion`] reads surreal signs.
pub fn blue_red_string_value(blue: &[bool]) -> Result<Dyadic, Error> {
    let Some(&first) = blue.first() else {
        return Ok(Dyadic::ZERO);
    };
    let tail = blue
        .iter()
        .skip(1)
        .take_while(|&&edge| edge == first)
        .count();
    let run_len = tail.checked_add(1).ok_or_else(overflow)?;
    let run = i64::try_from(run_len).map_err(|_| overflow())?;
    let mut value = Dyadic::from_int(edge_sign(first).checked_mul(run).ok_or_else(overflow)?);
    for (i, &edge) in blue.iter().enumerate().skip(run_len) {
        // Exponent `i + 1 - r`. Above 62, `Dyadic::new` reports `InvalidInput`; this
        // function reports `NoValue` (the value does not fit the type).
        let exp_us = i
            .checked_add(1)
            .and_then(|sum| sum.checked_sub(run_len))
            .ok_or_else(overflow)?;
        let exp = u32::try_from(exp_us).map_err(|_| overflow())?;
        let term = Dyadic::new(edge_sign(edge), exp).map_err(|_| overflow())?;
        value = value.try_add(term)?;
    }
    Ok(value)
}

/// Rejects a Green tree whose parent list is not a tree of at most 256 edges.
fn check_parents(parent: &[u32]) -> Result<(), Error> {
    if parent.len() > MAX_EDGES {
        return Err(invalid("parent", TOO_MANY));
    }
    for (idx, &p) in parent.iter().enumerate() {
        let vertex = idx
            .checked_add(1)
            .ok_or_else(|| invalid("parent", BAD_INDEX))?;
        let vertex = u32::try_from(vertex).map_err(|_| invalid("parent", BAD_INDEX))?;
        if p >= vertex {
            return Err(invalid("parent", BAD_INDEX));
        }
    }
    Ok(())
}

/// The nimber of a Green Hackenbush tree, by the colon principle.
///
/// `parent` lists one edge per entry. Vertex 0 is the ground. Vertex `i` (`i` from 1
/// to `parent.len()`) is joined to `parent[i - 1]`, and that index is below `i`. The
/// empty slice is the nimber 0.
///
/// The value of a vertex is the nim sum, over each child, of `v(child) + 1` (ordinary
/// addition, then the nim sum). The result is the value of the ground. Vertex values
/// are kept in a stack array `[u64; 257]` and filled from the last vertex down.
///
/// # Usage
///
/// Evaluate a rooted green tree of at most 256 edges; use
/// [`blue_red_string_value`] for a Blue-Red stalk. Entry `parent[i - 1]` names
/// the parent vertex of vertex `i`, with `0 <= parent[i - 1] < i`; vertex 0
/// is ground. An empty slice is zero; vertex labels are not edge lengths.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`parent`) when a parent index is at or above its vertex, or
/// when the tree has more than 256 edges.
/// [`Error::NoValue`] when a vertex value does not fit `u64`.
///
/// # Examples
///
/// ```
/// use ricemath_cgt::green_tree_value;
/// assert_eq!(green_tree_value(&[0, 1, 2]).unwrap(), 3);
/// ```
///
/// # See also
///
/// [`blue_red_string_value`] evaluates coloured stalks; [`crate::nim_product`] multiplies resulting nimbers.
pub fn green_tree_value(parent: &[u32]) -> Result<u64, Error> {
    check_parents(parent)?;
    let mut val = [0_u64; VERTICES];
    for vertex in (1..=parent.len()).rev() {
        let raw = parent
            .get(vertex - 1)
            .copied()
            .ok_or_else(|| invalid("parent", BAD_INDEX))?;
        let p = usize::try_from(raw).map_err(|_| invalid("parent", BAD_INDEX))?;
        let child = val
            .get(vertex)
            .copied()
            .ok_or_else(|| invalid("parent", BAD_INDEX))?;
        // Colon step: ordinary successor, then nim-sum into the parent.
        let bumped = child.checked_add(1).ok_or_else(overflow)?;
        let slot = val.get_mut(p).ok_or_else(|| invalid("parent", BAD_INDEX))?;
        *slot ^= bumped;
    }
    val.first()
        .copied()
        .ok_or_else(|| invalid("parent", BAD_INDEX))
}
