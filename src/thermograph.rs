//! Thermographs of short games built from numbers: the mast, the temperature and the walls.
//!
//! Status: implemented. Row `THERMOGRAPHS` wrote this module and its test file
//! `tests/thermograph.rs`.
//!
//! The thermograph of a game is made by the scaffold construction (temperatures `t >= -1`).
//! A wall is a piecewise linear function of `t` on `[-1, T]`, given by the points `[t, v]`
//! where the slope changes, and the two ends; above `T` both walls are the mast value. For
//! `G = {GL | GR}`: the left scaffold is `LS(t) = max (RW(GL)(t) - t)`, the right scaffold is
//! `RS(t) = min (LW(GR)(t) + t)`, `T` is the smallest `t >= -1` with `LS(t) <= RS(t)`, the
//! mast is `LS(T)`, and the walls are the scaffolds on `[-1, T]`.
//!
//! An integer `n` has the mast `n` from `t = -1`. A number `x = m / 2^k` (`k >= 1`) is
//! `{x - 1/2^k | x + 1/2^k}`, with `T = -1/2^k`.
//!
//! Method: the times are the option points and `-1`, plus the crossings of the lines of
//! slope 0 and of slope `-1` (`+1`) inside each interval; the scaffolds are linear between
//! two times. No allocation: the times go into a stack array of 1024 entries.

use crate::Dyadic;
use crate::error::{Error, invalid, no_value, overflow};
use core::cmp::Ordering;

/// The most points of a wall.
pub const MAX_POINTS: usize = 32;
const MAX_TIMES: usize = 1024;

type Wall = [[Dyadic; 2]; MAX_POINTS];

/// The thermograph of a game: the mast, the temperature and the two walls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Thermograph {
    mast: Dyadic,
    temp: Dyadic,
    left: Wall,
    right: Wall,
    nl: usize,
    nr: usize,
}

impl Thermograph {
    /// The value of the mast (the mean).
    #[must_use]
    pub const fn mast(&self) -> Dyadic {
        self.mast
    }

    /// The temperature: where the walls meet (at least -1).
    #[must_use]
    pub const fn temperature(&self) -> Dyadic {
        self.temp
    }

    /// The points `[t, v]` of the left wall, `t` from -1 up.
    #[must_use]
    pub fn left_wall(&self) -> &[[Dyadic; 2]] {
        self.left.get(..self.nl).unwrap_or(&[])
    }

    /// The points `[t, v]` of the right wall, `t` from -1 up.
    #[must_use]
    pub fn right_wall(&self) -> &[[Dyadic; 2]] {
        self.right.get(..self.nr).unwrap_or(&[])
    }
}

/// `v0` moved by `d` in the direction from `v0` to `v1` (the slopes are 0 or ±1).
fn slide(v0: Dyadic, v1: Dyadic, d: Dyadic) -> Result<Dyadic, Error> {
    match v1.cmp(&v0) {
        Ordering::Greater => v0.try_add(d),
        Ordering::Less => v0.try_sub(d),
        Ordering::Equal => Ok(v0),
    }
}

/// The value of a wall at `t` (linear between points; the last value above the last point).
fn wall_at(points: &[[Dyadic; 2]], t: Dyadic) -> Result<Dyadic, Error> {
    let mut prev: Option<[Dyadic; 2]> = None;
    for &[pt, pv] in points {
        if t <= pt {
            return match prev {
                None => Ok(pv),
                Some([qt, qv]) => slide(qv, pv, t.try_sub(qt)?),
            };
        }
        prev = Some([pt, pv]);
    }
    prev.map(|[_, v]| v).ok_or_else(|| no_value("empty wall"))
}

/// The wall of an option that bounds the scaffold of a side.
fn side_wall(g: &Thermograph, left_side: bool) -> &[[Dyadic; 2]] {
    if left_side {
        g.right_wall()
    } else {
        g.left_wall()
    }
}

/// The value of the option `g` for the scaffold of a side, at `t`.
fn line_at(g: &Thermograph, left_side: bool, t: Dyadic) -> Result<Dyadic, Error> {
    let v = wall_at(side_wall(g, left_side), t)?;
    if left_side {
        v.try_sub(t)
    } else {
        v.try_add(t)
    }
}

/// The scaffold of a side (`LS` for the Left options, `RS` for the Right options) at `t`.
fn scaffold(opts: &[Thermograph], left_side: bool, t: Dyadic) -> Result<Dyadic, Error> {
    let mut best: Option<Dyadic> = None;
    for g in opts {
        let v = line_at(g, left_side, t)?;
        best = Some(best.map_or(v, |b| if left_side { b.max(v) } else { b.min(v) }));
    }
    best.ok_or_else(|| no_value("no options"))
}

/// The time in `(a, b)` where the sloped lines of a side pass the flat lines, if any.
fn crossing(
    opts: &[Thermograph],
    left_side: bool,
    a: Dyadic,
    b: Dyadic,
) -> Result<Option<Dyadic>, Error> {
    let (mut flat, mut sloped): (Option<Dyadic>, Option<Dyadic>) = (None, None);
    for g in opts {
        let (va, vb) = (line_at(g, left_side, a)?, line_at(g, left_side, b)?);
        let slot = if va == vb { &mut flat } else { &mut sloped };
        *slot = Some(slot.map_or(va, |s| if left_side { s.max(va) } else { s.min(va) }));
    }
    let (Some(f), Some(s)) = (flat, sloped) else {
        return Ok(None);
    };
    let gap = if left_side {
        s.try_sub(f)?
    } else {
        f.try_sub(s)?
    };
    if gap <= Dyadic::ZERO {
        return Ok(None);
    }
    let t = a.try_add(gap)?;
    Ok((t < b).then_some(t))
}

fn push_time(ts: &mut [Dyadic; MAX_TIMES], n: &mut usize, v: Dyadic) -> Result<(), Error> {
    *ts.get_mut(*n).ok_or_else(|| no_value("too many times"))? = v;
    *n += 1;
    Ok(())
}

/// Sorts `ts[..n]` and removes repeated values.
fn normalize(ts: &mut [Dyadic; MAX_TIMES], n: &mut usize) {
    if let Some(s) = ts.get_mut(..*n) {
        s.sort_unstable();
    }
    let mut w: usize = 0;
    for r in 0..*n {
        let (Some(&v), prev) = (ts.get(r), w.checked_sub(1).and_then(|p| ts.get(p))) else {
            break;
        };
        if prev != Some(&v) {
            if let Some(slot) = ts.get_mut(w) {
                *slot = v;
            }
            w += 1;
        }
    }
    *n = w;
}

/// Adds the point `(t, v)` to a wall; a point on the line of the last two replaces the last.
fn push_point(wall: &mut Wall, n: &mut usize, t: Dyadic, v: Dyadic) -> Result<(), Error> {
    if let (Some(p1), Some(p0)) = (
        n.checked_sub(1).and_then(|i| wall.get(i)),
        n.checked_sub(2).and_then(|i| wall.get(i)),
    ) && p1[1].cmp(&p0[1]) == v.cmp(&p1[1])
    {
        *n -= 1;
    }
    *wall.get_mut(*n).ok_or_else(|| no_value("wall too long"))? = [t, v];
    *n += 1;
    Ok(())
}

/// The thermograph of the number `x`.
///
/// An integer has the temperature -1 and one point per wall; `m / 2^k` (`k >= 1`) is the game
/// `{x - 1/2^k | x + 1/2^k}`.
///
/// # Errors
///
/// [`Error::NoValue`] when a coordinate does not fit in `Dyadic`.
///
/// # Example
///
/// ```
/// use ricemath_cgt::Dyadic;
/// let t = ricemath_cgt::thermograph::thermograph_of_number(Dyadic::new(1, 1).unwrap()).unwrap();
/// assert_eq!(t.temperature().to_string(), "-1/2");
/// ```
pub fn thermograph_of_number(x: Dyadic) -> Result<Thermograph, Error> {
    let minus_one = Dyadic::from_int(-1);
    if x.is_integer() {
        let mut left = [[Dyadic::ZERO; 2]; MAX_POINTS];
        *left.first_mut().ok_or_else(overflow)? = [minus_one, x];
        return Ok(Thermograph {
            mast: x,
            temp: minus_one,
            left,
            right: left,
            nl: 1,
            nr: 1,
        });
    }
    let d = Dyadic::new(1, x.exponent())?;
    let lo = thermograph_of_number(x.try_sub(d)?)?;
    let hi = thermograph_of_number(x.try_add(d)?)?;
    thermograph(&[lo], &[hi])
}

/// The thermograph of `{left | right}` from the thermographs of the options.
///
/// The walls are the scaffolds `LS(t) = max (RW(GL)(t) - t)` and `RS(t) = min (LW(GR)(t) + t)`
/// up to the temperature, the first `t >= -1` with `LS(t) <= RS(t)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`left`, then `right`) for an empty list; [`Error::NoValue`] when
/// `LS(-1) < RS(-1)` (the form hides a number), a wall has more than `MAX_POINTS` points, or a
/// coordinate does not fit in `Dyadic`.
///
/// # Example
///
/// ```
/// use ricemath_cgt::thermograph::{thermograph, thermograph_of_number};
/// use ricemath_cgt::Dyadic;
/// let a = thermograph_of_number(Dyadic::from_int(1)).unwrap();
/// let b = thermograph_of_number(Dyadic::from_int(-1)).unwrap();
/// let t = thermograph(&[a], &[b]).unwrap();
/// assert_eq!(t.temperature().to_string(), "1");
/// ```
pub fn thermograph(left: &[Thermograph], right: &[Thermograph]) -> Result<Thermograph, Error> {
    if left.is_empty() {
        return Err(invalid("left", "no Left option"));
    }
    if right.is_empty() {
        return Err(invalid("right", "no Right option"));
    }
    let minus_one = Dyadic::from_int(-1);
    let sides = [(left, true), (right, false)];
    let mut ts = [Dyadic::ZERO; MAX_TIMES];
    let mut n = 0;
    push_time(&mut ts, &mut n, minus_one)?;
    for (opts, ls) in sides {
        for g in opts {
            for p in side_wall(g, ls) {
                push_time(&mut ts, &mut n, p[0])?;
            }
        }
    }
    normalize(&mut ts, &mut n);
    let base = n;
    for i in 1..base {
        if let (Some(&a), Some(&b)) = (ts.get(i - 1), ts.get(i)) {
            for (opts, ls) in sides {
                if let Some(t) = crossing(opts, ls, a, b)? {
                    push_time(&mut ts, &mut n, t)?;
                }
            }
        }
    }
    normalize(&mut ts, &mut n);
    let times = ts.get(..n).unwrap_or(&[]);
    let diff = |t: Dyadic| scaffold(left, true, t)?.try_sub(scaffold(right, false, t)?);
    if scaffold(left, true, minus_one)? < scaffold(right, false, minus_one)? {
        return Err(no_value("the form hides a number"));
    }
    let mut prev = (minus_one, diff(minus_one)?);
    let mut temp = None;
    if prev.1 <= Dyadic::ZERO {
        temp = Some(minus_one);
    }
    for &t in times.iter().skip(1) {
        if temp.is_some() {
            break;
        }
        let d = diff(t)?;
        if d <= Dyadic::ZERO {
            let step = if prev.1.try_sub(d)? == t.try_sub(prev.0)? {
                prev.1
            } else {
                prev.1.try_half()?
            };
            temp = Some(prev.0.try_add(step)?);
        }
        prev = (t, d);
    }
    let temp = match temp {
        Some(t) => t,
        None => prev.0.try_add(prev.1.try_half()?)?,
    };
    let mut out = Thermograph {
        mast: scaffold(left, true, temp)?,
        temp,
        left: [[Dyadic::ZERO; 2]; MAX_POINTS],
        right: [[Dyadic::ZERO; 2]; MAX_POINTS],
        nl: 0,
        nr: 0,
    };
    for &t in times.iter().filter(|&&t| t < temp) {
        push_point(&mut out.left, &mut out.nl, t, scaffold(left, true, t)?)?;
        push_point(&mut out.right, &mut out.nr, t, scaffold(right, false, t)?)?;
    }
    push_point(&mut out.left, &mut out.nl, temp, out.mast)?;
    push_point(&mut out.right, &mut out.nr, temp, out.mast)?;
    Ok(out)
}
