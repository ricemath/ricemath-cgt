//! Thermographs of short games built from numbers: the mast, the temperature and the walls.
//!
//! Status: planned. Row `THERMOGRAPHS` writes this module and its test file
//! `tests/thermograph.rs`, and sets `status: implemented` in `spec/thermograph.yaml`.
//! Nothing else is in this file yet.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub const MAX_POINTS: usize = 32;
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! pub struct Thermograph { /* private: mast, temperature, two walls of at most
//!                              MAX_POINTS points [Dyadic; 2] each, and their lengths */ }
//! impl Thermograph {
//!     pub fn mast(&self) -> Dyadic          // the value of the mast (the mean)
//!     pub fn temperature(&self) -> Dyadic   // where the walls meet (at least -1)
//!     pub fn left_wall(&self) -> &[[Dyadic; 2]]   // points [t, v], t from -1 up
//!     pub fn right_wall(&self) -> &[[Dyadic; 2]]
//! }
//! pub fn thermograph_of_number(x: Dyadic) -> Result<Thermograph, Error>
//! pub fn thermograph(left: &[Thermograph], right: &[Thermograph]) -> Result<Thermograph, Error>
//! ```
//!
//! Definition (the scaffold construction, temperatures t >= -1; design point C6 of
//! `PLAN.md`). A wall is a piecewise linear function of t on [-1, T], given by its points
//! from t = -1 to t = T (only the points where the slope changes, and the two ends; one
//! point when T = -1); above T both walls are the mast value. For G = {GL | GR}:
//!
//! ```text
//! left scaffold   LS(t) = max over GL of (RW(GL)(t) - t)
//! right scaffold  RS(t) = min over GR of (LW(GR)(t) + t)
//! T = the smallest t >= -1 with LS(t) <= RS(t); mast = LS(T) = RS(T);
//! LW = LS and RW = RS on [-1, T].
//! ```
//!
//! An integer n: the mast n from t = -1 (T = -1, one point each). A number x = m / 2^k,
//! k >= 1: `thermograph(&[of x - 1/2^k], &[of x + 1/2^k])` (its canonical form; T = -1/2^k).
//!
//! Errors, in this order: `left` empty: `Error::InvalidInput` "left"; `right` empty:
//! "right"; LS(-1) < RS(-1) (the form hides a number, for example {-5 | 5} = 0: give that
//! number to `thermograph_of_number`): `Error::NoValue`; a wall of more than `MAX_POINTS`
//! points or a coordinate outside `Dyadic`: `Error::NoValue`.
//!
//! Method: the walls of the options have slopes 0 or -1 (left wall) and 0 or +1 (right
//! wall), so LS has slopes 0 or -1, RS 0 or +1, and LS - RS falls. Collect the times of the
//! option points and -1; on each interval between two times every candidate line is linear,
//! and the max (min) changes at most once (the lines of slope 0 against the lines of slope
//! -1): add that crossing time. Evaluate LS and RS at the times; find the first interval
//! where LS - RS reaches 0 and solve the linear equation there (above the last time the
//! difference falls with slope -2). Every crossing is a half or a whole difference of
//! dyadic coordinates, so the result is exact (`Dyadic::try_half`). Remove repeated and
//! collinear points. No allocation: the times go into a stack array of 1024 entries (more
//! times: `Error::NoValue`).
