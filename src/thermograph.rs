//! Thermographs of short games built from numbers: the mast, the temperature and the walls.
//!
//! Status: implemented.
//!
//! The thermograph of a game is made by the scaffold construction (temperatures `t >= -1`).
//! A wall is a piecewise linear function of `t` on `[-1, T]`, given by the points `[t, v]`
//! where the slope changes, and the two ends; above `T` both walls are the mast value. For
//! `G = {GL | GR}`: the left scaffold is `LS(t) = max (RW(GL)(t) - t)`, the right scaffold is
//! `RS(t) = min (LW(GR)(t) + t)`, `T` is the smallest `t >= -1` with `LS(t) <= RS(t)`, the
//! mast is `LS(T)`, and the walls are the scaffolds on `[-1, T]`.
//!
//! An integer `n` has the mast `n` from `t = -1`; `x = m / 2^k` is `{x - 1/2^k | x + 1/2^k}`.
//!
//! Method: the times are the option points, `-1` and the crossings of flat and sloped lines;
//! the scaffolds are linear between two times. The times go into a stack array.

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
    /// Gives the mean value of a game. Use it to see how much a game is worth on average.
    ///
    /// The value of the mast (the mean).
    ///
    /// # Usage
    /// Use to read the exact mean of a constructed thermograph.
    /// `self` may be any [`Thermograph`]; the result is a `Dyadic` game value,
    /// not a temperature. Use [`Self::temperature`] for the meeting temperature.
    /// Above that temperature both walls remain at this value.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cgt::{Dyadic, thermograph_of_number};
    /// # fn main() -> Result<(), ricemath_cgt::Error> {
    /// let g = thermograph_of_number(Dyadic::from_int(2))?;
    /// assert_eq!(g.mast(), Dyadic::from_int(2));
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # See also
    /// [`Self::temperature`] gives where the walls meet;
    /// [`Self::left_wall`] gives the left wall below the mast.
    ///
    /// See the [hot game](https://en.wikipedia.org/wiki/Hot_game).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/thermograph.md#accessors`.
    /// - No outside source: the method section gives the definition or derivation.
    #[must_use]
    pub const fn mast(&self) -> Dyadic {
        self.mast
    }

    /// Gives the temperature of a game, the point where the two walls meet.
    ///
    /// The temperature: where the walls meet (at least -1).
    ///
    /// # Usage
    /// Use to read the exact meeting temperature of any [`Thermograph`].
    /// The result is in game-value units, at least `-1`; it is not a physical temperature.
    /// For a number `m / 2^k` in lowest terms it is `-1/2^k`, including `-1`
    /// for integers. Negative temperatures are valid. Use [`Self::mast`] for the mean.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cgt::{Dyadic, thermograph_of_number};
    /// # fn main() -> Result<(), ricemath_cgt::Error> {
    /// let g = thermograph_of_number(Dyadic::new(1, 1)?)?;
    /// assert_eq!(g.temperature(), Dyadic::new(-1, 1)?);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # See also
    /// [`Self::mast`] gives the mean;
    /// [`Self::right_wall`] gives the right wall ending at this temperature.
    ///
    /// See the [hot game](https://en.wikipedia.org/wiki/Hot_game).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/thermograph.md#accessors`.
    /// - No outside source: the method section gives the definition or derivation.
    #[must_use]
    pub const fn temperature(&self) -> Dyadic {
        self.temp
    }

    /// Gives the points of the left wall. Use it to draw the thermograph.
    ///
    /// The points `[t, v]` of the left wall, `t` from -1 up.
    ///
    /// # Usage
    /// Use to inspect or plot the left wall of any [`Thermograph`].
    /// The borrowed slice has 1 to [`MAX_POINTS`] exact `[temperature, value]` pairs,
    /// ordered from `t = -1` to [`Self::temperature`], including slope changes.
    /// Interpolate linearly between points; above the last point use [`Self::mast`].
    /// Do not swap the coordinates or assume equally spaced temperatures.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cgt::{Dyadic, thermograph_of_number};
    /// # fn main() -> Result<(), ricemath_cgt::Error> {
    /// let g = thermograph_of_number(Dyadic::from_int(2))?;
    /// assert_eq!(g.left_wall(), &[[Dyadic::from_int(-1), Dyadic::from_int(2)]]);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # See also
    /// [`Self::right_wall`] reads the other wall;
    /// [`Self::mast`] gives the constant value above the meeting temperature.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/thermograph.md#accessors`.
    /// - No outside source: the method section gives the definition or derivation.
    #[must_use]
    pub fn left_wall(&self) -> &[[Dyadic; 2]] {
        self.left.get(..self.nl).unwrap_or(&[])
    }

    /// Gives the points of the right wall. Use it to draw the thermograph.
    ///
    /// The points `[t, v]` of the right wall, `t` from -1 up.
    ///
    /// # Usage
    /// Use to inspect or plot the right wall of any [`Thermograph`].
    /// The borrowed slice has 1 to [`MAX_POINTS`] exact `[temperature, value]` pairs,
    /// ordered from `t = -1` to [`Self::temperature`], including slope changes.
    /// Interpolate linearly between points; above the last point use [`Self::mast`].
    /// Do not swap the coordinates or assume both walls have the same breakpoints.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cgt::{Dyadic, thermograph_of_number};
    /// # fn main() -> Result<(), ricemath_cgt::Error> {
    /// let g = thermograph_of_number(Dyadic::from_int(2))?;
    /// assert_eq!(g.right_wall(), &[[Dyadic::from_int(-1), Dyadic::from_int(2)]]);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # See also
    /// [`Self::left_wall`] reads the other wall;
    /// [`Self::temperature`] gives the temperature of the final point.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/thermograph.md#accessors`.
    /// - No outside source: the method section gives the definition or derivation.
    #[must_use]
    pub fn right_wall(&self) -> &[[Dyadic; 2]] {
        self.right.get(..self.nr).unwrap_or(&[])
    }
}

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

fn side_wall(g: &Thermograph, left_side: bool) -> &[[Dyadic; 2]] {
    if left_side {
        g.right_wall()
    } else {
        g.left_wall()
    }
}

fn line_at(g: &Thermograph, left_side: bool, t: Dyadic) -> Result<Dyadic, Error> {
    let v = wall_at(side_wall(g, left_side), t)?;
    if left_side {
        v.try_sub(t)
    } else {
        v.try_add(t)
    }
}

fn scaffold(opts: &[Thermograph], left_side: bool, t: Dyadic) -> Result<Dyadic, Error> {
    let mut best: Option<Dyadic> = None;
    for g in opts {
        let v = line_at(g, left_side, t)?;
        best = Some(best.map_or(v, |b| if left_side { b.max(v) } else { b.min(v) }));
    }
    best.ok_or_else(|| no_value("no options"))
}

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
    let collinear = match (
        n.checked_sub(1).and_then(|i| wall.get(i)),
        n.checked_sub(2).and_then(|i| wall.get(i)),
    ) {
        (Some(p1), Some(p0)) => p1[1].cmp(&p0[1]) == v.cmp(&p1[1]),
        _ => false,
    };
    if collinear {
        *n -= 1;
    }
    *wall.get_mut(*n).ok_or_else(|| no_value("wall too long"))? = [t, v];
    *n += 1;
    Ok(())
}

/// Builds the thermograph of a surreal number. Use it as a base to build the thermograph of a game.
///
/// The thermograph of the number `x`.
///
/// # Usage
/// Use for a finite surreal number; use [`fn@thermograph`] for a game
/// specified by option thermographs.
/// Every `Dyadic` input is accepted (`i64` numerator, exponent at most 62),
/// subject to representable intermediate coordinates and fixed buffer limits.
/// An integer has temperature `-1` and one point per wall; a noninteger
/// `m / 2^k` has temperature `-1/2^k`. Negative temperature is valid.
///
/// # Errors
/// [`Error::NoValue`] if coordinate arithmetic cannot fit `Dyadic`, a wall
/// needs more than [`MAX_POINTS`] points, or construction exhausts the internal
/// 1024-entry time buffer.
///
/// # Examples
/// ```
/// use ricemath_cgt::{Dyadic, thermograph_of_number};
/// # fn main() -> Result<(), ricemath_cgt::Error> {
/// let g = thermograph_of_number(Dyadic::new(1, 1)?)?;
/// assert_eq!(g.temperature(), Dyadic::new(-1, 1)?);
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// [`fn@thermograph`] builds from option thermographs;
/// [`Thermograph::mast`] reads the mean;
/// [`crate::canonical_options`] gives a number's canonical options.
///
/// See the [hot game](https://en.wikipedia.org/wiki/Hot_game).
///
/// # References
///
/// - Method: `docs/methods/thermograph.md#thermograph_of_number`.
/// - Berlekamp and others (1982), Winning Ways for your Mathematical Plays; role algorithm; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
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

/// Builds the thermograph of a game from the thermographs of its left and right options. Use it to find the mean value and the temperature of a game.
///
/// The thermograph of `{left | right}` from the thermographs of the options.
///
/// # Usage
/// Use to build a game's walls from nonempty `left` and `right` option lists;
/// use [`thermograph_of_number`] for a known number instead.
/// Temperatures and values are exact `Dyadic` coordinates, with `t >= -1`.
/// The walls follow `LS(t) = max (RW(GL)(t) - t)` and
/// `RS(t) = min (LW(GR)(t) + t)` until their first meeting.
/// A form with `LS(-1) < RS(-1)` hides a number and is unsupported;
/// for example, construct the value of `{-5 | 5}` as zero directly.
///
/// # Errors
/// [`Error::InvalidInput`] named `left`, then `right`, for an empty list.
/// [`Error::NoValue`] if `LS(-1) < RS(-1)`, a wall needs more than
/// [`MAX_POINTS`] points, the internal 1024-entry time buffer is exhausted,
/// or coordinate arithmetic cannot fit `Dyadic`.
///
/// # Examples
/// ```
/// use ricemath_cgt::{Dyadic, thermograph, thermograph_of_number};
/// # fn main() -> Result<(), ricemath_cgt::Error> {
/// let a = thermograph_of_number(Dyadic::ONE)?;
/// let b = thermograph_of_number(Dyadic::from_int(-1))?;
/// let g = thermograph(&[a], &[b])?;
/// assert_eq!(g.temperature(), Dyadic::ONE);
/// assert_eq!(g.mast(), Dyadic::ZERO);
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// [`thermograph_of_number`] starts from a number;
/// [`Thermograph::left_wall`] and [`Thermograph::right_wall`] expose wall points.
///
/// See the [hot game](https://en.wikipedia.org/wiki/Hot_game).
///
/// # References
///
/// - Method: `docs/methods/thermograph.md#thermograph`.
/// - Berlekamp and others (1982), Winning Ways for your Mathematical Plays; role algorithm; locator missing; not read: no source text was read for it.
/// - Siegel (2013), Combinatorial Game Theory; role see-also; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
pub fn thermograph(left: &[Thermograph], right: &[Thermograph]) -> Result<Thermograph, Error> {
    for (o, name) in [(left, "left"), (right, "right")] {
        if o.is_empty() {
            return Err(invalid(name, "no option"));
        }
    }
    let minus_one = Dyadic::from_int(-1);
    let sides = [(left, true), (right, false)];
    let (mut ts, mut n) = ([Dyadic::ZERO; MAX_TIMES], 0);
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
    let mut temp = (prev.1 <= Dyadic::ZERO).then_some(minus_one);
    for &t in times.iter().skip(1) {
        let d = diff(t)?;
        if temp.is_none() && d <= Dyadic::ZERO {
            let step = if prev.1.try_sub(d)? == t.try_sub(prev.0)? {
                prev.1
            } else {
                prev.1.try_half()?
            };
            temp = Some(prev.0.try_add(step)?);
        }
        prev = (t, d);
    }
    let temp = temp.map_or_else(|| prev.0.try_add(prev.1.try_half()?), Ok)?;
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

#[cfg(test)]
mod tests {
    use super::{crossing, thermograph, thermograph_of_number};
    use crate::{Dyadic, Error};

    #[test]
    fn crossing_excludes_the_existing_right_endpoint() -> Result<(), Error> {
        // The right scaffold of {2|-2}, minus t, is flat at -2 until t=2.
        // The number -1, minus t, meets it exactly at the right endpoint t=1.
        let number = |n| thermograph_of_number(Dyadic::from_int(n));
        let hot = thermograph(&[number(2)?], &[number(-2)?])?;
        let opts = [hot, number(-1)?];
        assert_eq!(crossing(&opts, true, Dyadic::ZERO, Dyadic::ONE)?, None);
        assert_eq!(
            crossing(&opts, true, Dyadic::ZERO, Dyadic::from_int(2))?,
            Some(Dyadic::ONE)
        );
        Ok(())
    }
}
