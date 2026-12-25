//! Hackenbush: Blue-Red strings, Green trees and Green graphs.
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

/// Gives the value of a stalk of blue and red edges. Blue edges help the left player. Red edges help the right player.
///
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
///
/// See [Hackenbush](https://en.wikipedia.org/wiki/Hackenbush).
///
/// # References
///
/// - Method: `docs/methods/hackenbush.md#blue_red_string_value`.
/// - Berlekamp and others (1982), Winning Ways for your Mathematical Plays; role algorithm; locator missing; not read: no source text was read for it.
/// - Siegel (2013), Combinatorial Game Theory; role see-also; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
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

/// Gives the nimber of a green tree. Both players may cut any edge of a green tree. Use it to find who wins.
///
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
///
/// See [Hackenbush](https://en.wikipedia.org/wiki/Hackenbush) and the [tree](https://en.wikipedia.org/wiki/Tree_(graph_theory)).
///
/// # References
///
/// - Method: `docs/methods/hackenbush.md#green_tree_value`.
/// - Berlekamp and others (1982), Winning Ways for your Mathematical Plays; role algorithm; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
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

/// One vertex of the iterative edge-indexed low-link walk.
#[derive(Clone, Copy, Default)]
struct GraphVertex {
    time: usize,
    low: usize,
    parent: usize,
    incoming: usize,
    next: usize,
}
/// Find ground-reachable vertices and bridges, skipping only the incoming edge.
fn graph_bridges(
    edges: &[(usize, usize)],
) -> Result<([GraphVertex; VERTICES], [bool; MAX_EDGES]), Error> {
    let mut nodes = [GraphVertex::default(); VERTICES];
    let mut bridges = [false; MAX_EDGES];
    *nodes.first_mut().ok_or_else(overflow)? = GraphVertex {
        time: 1,
        low: 1,
        incoming: MAX_EDGES,
        ..GraphVertex::default()
    };
    let (mut current, mut clock) = (0, 1);
    loop {
        let node = *nodes.get(current).ok_or_else(overflow)?;
        let next = edges
            .iter()
            .enumerate()
            .skip(node.next)
            .find_map(|(i, &(u, v))| {
                if i == node.incoming {
                    None
                } else if u == current {
                    Some((i, v))
                } else if v == current {
                    Some((i, u))
                } else {
                    None
                }
            });
        if let Some((edge, other)) = next {
            nodes.get_mut(current).ok_or_else(overflow)?.next = edge + 1;
            let target = *nodes.get(other).ok_or_else(overflow)?;
            if target.time == 0 {
                clock += 1;
                *nodes.get_mut(other).ok_or_else(overflow)? = GraphVertex {
                    time: clock,
                    low: clock,
                    parent: current,
                    incoming: edge,
                    next: 0,
                };
                current = other;
            } else {
                nodes.get_mut(current).ok_or_else(overflow)?.low = node.low.min(target.time);
            }
        } else {
            if current == 0 {
                break;
            }
            let parent = nodes.get_mut(node.parent).ok_or_else(overflow)?;
            *bridges.get_mut(node.incoming).ok_or_else(overflow)? = node.low > parent.time;
            parent.low = parent.low.min(node.low);
            current = node.parent;
        }
    }
    Ok((nodes, bridges))
}
/// Find the representative of a fused class without allocation.
fn graph_class(classes: &[usize; VERTICES], mut vertex: usize) -> Result<usize, Error> {
    loop {
        let parent = *classes.get(vertex).ok_or_else(overflow)?;
        if parent == vertex {
            return Ok(vertex);
        }
        vertex = parent;
    }
}
/// Gives the nimber of a green drawing that may have loops and cycles. Use it when the picture is not a tree.
///
/// The nimber of a Green Hackenbush graph by fusion, using fixed stack arrays.
/// An iterative edge-indexed low-link walk finds bridges. Non-bridge endpoints
/// fuse into classes with value `(loops mod 2) xor XOR_children(value + 1)`.
///
/// # Usage
/// Pass at most `256` undirected edges with labels in `0..=256`; `0` is ground.
/// Loops and parallel edges are allowed. Floating parts contribute nothing;
/// the empty graph is zero. Edge order does not matter.
///
/// # Errors
/// [`Error::InvalidInput`] (`edges`) for more than `256` edges or any label above
/// `256`, even in floating parts. [`Error::NoValue`] on overflow.
///
/// # Examples
/// ```
/// use ricemath_cgt::hackenbush::green_graph_value;
/// assert_eq!(green_graph_value(&[(0, 1), (1, 2), (2, 0)]).unwrap(), 1);
/// ```
///
/// # See also
/// [`green_tree_value`] accepts rooted trees as parent lists.
///
/// See [Hackenbush](https://en.wikipedia.org/wiki/Hackenbush) and the [bridge](https://en.wikipedia.org/wiki/Bridge_(graph_theory)) of a graph.
///
/// # References
///
/// - Method: `docs/methods/hackenbush.md#green_graph_value`.
/// - Berlekamp and others (1982), Winning Ways for your Mathematical Plays; role algorithm; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
pub fn green_graph_value(edges: &[(u32, u32)]) -> Result<u64, Error> {
    if edges.len() > MAX_EDGES || edges.iter().any(|&(u, v)| u > 256 || v > 256) {
        return Err(invalid(
            "edges",
            "at most 256 edges with vertex labels at most 256",
        ));
    }
    let mut converted = [(0_usize, 0_usize); MAX_EDGES];
    for (slot, &(u, v)) in converted.iter_mut().zip(edges) {
        *slot = (
            usize::try_from(u).map_err(|_| overflow())?,
            usize::try_from(v).map_err(|_| overflow())?,
        );
    }
    let edges = converted.get(..edges.len()).ok_or_else(overflow)?;
    let (nodes, bridges) = graph_bridges(edges)?;
    let mut classes = core::array::from_fn(|i| i);
    for (&(u, v), &bridge) in edges.iter().zip(&bridges) {
        if !bridge && nodes.get(u).ok_or_else(overflow)?.time != 0 {
            let a = graph_class(&classes, u)?;
            let b = graph_class(&classes, v)?;
            *classes.get_mut(a).ok_or_else(overflow)? = b;
        }
    }
    let mut values = [0_u64; VERTICES];
    for (&(u, _), &bridge) in edges.iter().zip(&bridges) {
        if !bridge && nodes.get(u).ok_or_else(overflow)?.time != 0 {
            let class = graph_class(&classes, u)?;
            *values.get_mut(class).ok_or_else(overflow)? ^= 1;
        }
    }
    // Reverse discovery order evaluates every bridge child before its parent.
    for time in (2..=VERTICES).rev() {
        if let Some((vertex, node)) = nodes.iter().enumerate().find(|(_, n)| n.time == time) {
            if *bridges.get(node.incoming).ok_or_else(overflow)? {
                let child = graph_class(&classes, vertex)?;
                let parent = graph_class(&classes, node.parent)?;
                let value = values
                    .get(child)
                    .ok_or_else(overflow)?
                    .checked_add(1)
                    .ok_or_else(overflow)?;
                *values.get_mut(parent).ok_or_else(overflow)? ^= value;
            }
        }
    }
    values
        .get(graph_class(&classes, 0)?)
        .copied()
        .ok_or_else(overflow)
}

#[cfg(test)]
mod tests {
    #[test]
    fn ground_low_link_starts_at_its_discovery_time() -> Result<(), crate::Error> {
        // Given isolated ground or a bridge or cycle at ground, when walking
        // the graph, then ground's low link is its discovery time, one.
        let empty: &[(usize, usize)] = &[];
        for (edges, count) in [(empty, 0), (&[(0, 1)], 1), (&[(0, 1), (1, 2), (2, 0)], 0)] {
            let (nodes, bridges) = super::graph_bridges(edges)?;
            assert_eq!(bridges.iter().filter(|&&bridge| bridge).count(), count);
            let ground = nodes.first().ok_or_else(crate::error::overflow)?;
            assert_eq!(ground.time, 1);
            assert_eq!(ground.low, ground.time);
        }
        Ok(())
    }
}
