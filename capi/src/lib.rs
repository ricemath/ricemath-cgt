//! C library for `ricemath-cgt`, nimbers, positions, games and surreal numbers.
//!
//! Every computing function returns a status code: 0, or `kind + 256 * (position + 1)`, where
//! `position` is the 0-based place of the argument in the C parameter list. Without an
//! argument the code is the kind alone. The library keeps no state and does not allocate.
#![cfg_attr(not(feature = "std"), no_std)]

// Hosted C library artifacts need a panic runtime even when the core uses `no_std`.
#[cfg(all(not(feature = "std"), not(target_os = "none")))]
extern crate std;

use core::ffi::c_char;
use ricemath_cgt::Error;
use ricemath_cgt::{
    Dyadic, hackenbush, nim, nimfield, nimpos, octal, subtraction, surreal, thermograph, wythoff,
};

/// No error.
pub const RM_CGT_OK: i32 = 0;
/// An input is not valid.
pub const RM_CGT_INVALID_INPUT: i32 = 1;
/// The inputs are valid, but the result does not exist or does not fit.
pub const RM_CGT_NO_VALUE: i32 = 2;
/// A pointer argument is null.
pub const RM_CGT_NULL_POINTER: i32 = 3;
/// The computation panicked.
pub const RM_CGT_PANIC: i32 = 4;
/// An error of a kind that this library does not know.
pub const RM_CGT_UNKNOWN_ERROR: i32 = 5;

/// The `expected` number is present.
pub const RM_CGT_DETAIL_EXPECTED: u32 = 1;
/// The `found` number is present.
pub const RM_CGT_DETAIL_FOUND: u32 = 2;
/// The `index` number is present.
pub const RM_CGT_DETAIL_INDEX: u32 = 4;
/// The `expected_value` number is present.
pub const RM_CGT_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The `found_value` number is present.
pub const RM_CGT_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned error details; numbers are valid only when their `set` bit is present.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCgtErrorDetail {
    /// The full status code.
    pub code: i32,
    /// The bits identifying valid numeric fields.
    pub set: u32,
    /// The expected integer, or 0.
    pub expected: u64,
    /// The found integer, or 0.
    pub found: u64,
    /// The index, or 0.
    pub index: u64,
    /// The expected value, or 0.
    pub expected_value: f64,
    /// The found value, or 0.
    pub found_value: f64,
    /// The core field name, as a terminated UTF-8 string.
    pub field: [c_char; 32],
    /// The reason, as a terminated UTF-8 string.
    pub reason: [c_char; 128],
}

/// A small failure value for computations at the C boundary.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

impl Fault {
    /// Builds a caller-owned detail with unused numbers and text bytes set to 0.
    #[must_use]
    pub fn detail(&self) -> RmCgtErrorDetail {
        let mut detail = RmCgtErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        copy_text(&mut detail.field, self.field);
        copy_text(&mut detail.reason, self.reason);
        detail
    }
}

fn copy_text<const N: usize>(out: &mut [c_char; N], text: &str) {
    out.fill(0);
    let mut end = text.len().min(N.saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (dest, byte) in out.iter_mut().zip(text.bytes().take(end)) {
        *dest = c_char::from_ne_bytes([byte]);
    }
}

/// Preserves a core error's texts and maps its code to the C `inputs`.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

/// A dyadic rational `num / 2^exp`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmCgtDyadic {
    /// The numerator.
    pub num: i64,
    /// The exponent of the denominator.
    pub exp: u32,
}

/// A 128-bit unsigned value as two 64-bit halves.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmCgtU128 {
    /// The low 64 bits.
    pub lo: u64,
    /// The high 64 bits.
    pub hi: u64,
}

/// An optional pair of numbers; all fields are 0 for no pair.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmCgtPair {
    /// 1 when the pair exists, else 0.
    pub found: i32,
    /// The first number.
    pub a: u64,
    /// The second number.
    pub b: u64,
}

/// Maximum number of points on each thermograph wall.
pub const RM_CGT_MAX_POINTS: usize = 32;

/// An optional winning move; absent fields are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmCgtNimMove {
    /// 1 for a move, otherwise 0.
    pub found: i32,
    /// The heap index.
    pub heap: usize,
    /// The remaining heap size.
    pub size: u64,
}

/// An optional period certificate; absent fields are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmCgtPeriod {
    /// 1 for a period, otherwise 0.
    pub found: i32,
    /// The first periodic index.
    pub start: usize,
    /// The period length.
    pub period: usize,
}

/// Canonical options, with zeros for absent values.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmCgtOptions {
    /// Whether the left option exists.
    pub has_left: i32,
    /// Whether the right option exists.
    pub has_right: i32,
    /// The left option.
    pub left: RmCgtDyadic,
    /// The right option.
    pub right: RmCgtDyadic,
}

/// A thermograph with wall points `[t, v]`; unused points are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmCgtThermograph {
    /// The mean.
    pub mast: RmCgtDyadic,
    /// The temperature.
    pub temperature: RmCgtDyadic,
    /// The left wall length.
    pub left_len: usize,
    /// The right wall length.
    pub right_len: usize,
    /// The left wall.
    pub left: [[RmCgtDyadic; 2]; RM_CGT_MAX_POINTS],
    /// The right wall.
    pub right: [[RmCgtDyadic; 2]; RM_CGT_MAX_POINTS],
}

fn move_out(value: Option<(usize, u64)>) -> RmCgtNimMove {
    let (heap, size) = value.unwrap_or((0, 0));
    RmCgtNimMove {
        found: i32::from(value.is_some()),
        heap,
        size,
    }
}
fn period_out(value: Option<(usize, usize)>) -> RmCgtPeriod {
    let (start, period) = value.unwrap_or((0, 0));
    RmCgtPeriod {
        found: i32::from(value.is_some()),
        start,
        period,
    }
}
fn options_out((left, right): (Option<Dyadic>, Option<Dyadic>)) -> RmCgtOptions {
    RmCgtOptions {
        has_left: i32::from(left.is_some()),
        has_right: i32::from(right.is_some()),
        left: dyadic_out(left.unwrap_or(Dyadic::ZERO)),
        right: dyadic_out(right.unwrap_or(Dyadic::ZERO)),
    }
}
fn thermograph_out(value: &thermograph::Thermograph) -> RmCgtThermograph {
    let mut out = RmCgtThermograph {
        mast: dyadic_out(value.mast()),
        temperature: dyadic_out(value.temperature()),
        left_len: value.left_wall().len(),
        right_len: value.right_wall().len(),
        left: [[dyadic_out(Dyadic::ZERO); 2]; RM_CGT_MAX_POINTS],
        right: [[dyadic_out(Dyadic::ZERO); 2]; RM_CGT_MAX_POINTS],
    };
    for (dest, source) in [
        (&mut out.left, value.left_wall()),
        (&mut out.right, value.right_wall()),
    ] {
        for (point, value) in dest.iter_mut().zip(source) {
            *point = value.map(dyadic_out);
        }
    }
    out
}

/// A failure inside an export: a core error, or a bad value of a C argument.
enum Fail {
    Core(Error),
    Input {
        argument: &'static str,
        field: &'static str,
        reason: &'static str,
    },
}

impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}

/// The code for `kind` and the argument `name` in `params`; the kind alone if it is not there.
fn at(kind: i32, name: &str, params: &[&str]) -> i32 {
    params
        .iter()
        // A split 128-bit core input is identified by its first C half.
        .position(|p| *p == name || p.strip_suffix("_lo") == Some(name))
        .and_then(|i| i32::try_from(i + 1).ok())
        .map_or(kind, |n| kind + 256 * n)
}

/// The status code of a core error for a function with the C parameter names `params`.
#[must_use]
pub fn error_code(e: &Error, params: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => at(RM_CGT_INVALID_INPUT, name, params),
        Error::NoValue { .. } => RM_CGT_NO_VALUE,
        _ => RM_CGT_UNKNOWN_ERROR,
    }
}

/// Runs `f` (under `std`, catching a panic) and preserves failure details.
fn run<F: FnOnce() -> Result<(), Fail>>(params: &[&str], f: F) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let Ok(r) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return Err(Fault {
            code: RM_CGT_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let r = f();
    r.map_err(|failure| match failure {
        Fail::Core(e) => fault_of(&e, params),
        Fail::Input {
            argument,
            field,
            reason,
        } => Fault {
            code: at(RM_CGT_INVALID_INPUT, argument, params),
            field,
            reason,
        },
    })
}

/// Writes details once, after computation and panic handling, then returns the code.
fn finish(result: Result<(), Fault>, detail: *mut RmCgtErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: RM_CGT_OK,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: the C caller supplies an aligned writable struct disjoint from other arguments.
        unsafe { detail.write(fault.detail()) };
    }
    fault.code
}

/// Reads a C dyadic into the core type.
///
/// # Errors
/// The core error for an exponent that gives a denominator above `2^62` in lowest terms.
pub fn dyadic_of(d: RmCgtDyadic) -> Result<Dyadic, Error> {
    Dyadic::new(d.num, d.exp)
}

/// Writes a core dyadic as a C dyadic in lowest terms.
#[must_use]
pub fn dyadic_out(x: Dyadic) -> RmCgtDyadic {
    RmCgtDyadic {
        num: x.numerator(),
        exp: x.exponent(),
    }
}

/// The C pair for an optional core pair.
fn pair_out(p: Option<(u64, u64)>) -> RmCgtPair {
    p.map_or(
        RmCgtPair {
            found: 0,
            a: 0,
            b: 0,
        },
        |(a, b)| RmCgtPair { found: 1, a, b },
    )
}

/// Reads a value from a pointer that the caller has checked.
fn get<T: Copy>(p: *const T) -> T {
    // SAFETY: the export checked that `p` is not null; the C caller passes a valid place.
    unsafe { p.read() }
}

/// Writes a value to a pointer that the caller has checked.
fn put<T>(p: *mut T, v: T) {
    // SAFETY: the export checked that `p` is not null; the C caller passes a valid place.
    unsafe { p.write(v) }
}

fn slice_of<'a, T>(p: *const T, n: usize) -> &'a [T] {
    // SAFETY: null was checked; the caller provides aligned memory valid for the length.
    unsafe { core::slice::from_raw_parts(p, n) }
}
fn buffer_of<'a, T>(p: *mut T, n: usize) -> &'a mut [T] {
    // SAFETY: null was checked; the caller provides disjoint writable memory for the length.
    unsafe { core::slice::from_raw_parts_mut(p, n) }
}
fn text_of<'a>(p: *const c_char) -> &'a core::ffi::CStr {
    // SAFETY: null was checked; the caller provides a terminated C string.
    unsafe { core::ffi::CStr::from_ptr(p) }
}

macro_rules! load_one {
    (slice $p:ident $n:ident) => {
        let $p = slice_of($p, $n);
    };
    (buffer $p:ident $n:ident) => {
        let $p = buffer_of($p, $n);
    };
    (text $p:ident) => {
        let $p = text_of($p).to_str().map_err(|_| Fail::Input {
            argument: stringify!($p), field: stringify!($p), reason: "the text is not UTF-8",
        })?;
    };
    (bound $has:ident $p:ident) => {
        let $p = match $has {
            0 => None,
            1 => { load_one!(dyadic $p); Some($p) }
            _ => return Err(Fail::Input { argument: stringify!($has), field: stringify!($has), reason: "the flag is not 0 or 1" }),
        };
    };
    (blue $p:ident $n:ident) => {
        load_one!(slice $p $n);
        if $p.iter().any(|byte| *byte > 1) {
            return Err(Fail::Input { argument: stringify!($p), field: stringify!($p), reason: "each byte must be 0 or 1" });
        }
        // SAFETY: every byte was checked to be a valid bool; bool has byte size and alignment.
        let $p = unsafe { core::slice::from_raw_parts($p.as_ptr().cast::<bool>(), $n) };
    };

    (dyadic $x:ident) => {
        let $x = dyadic_of(get($x)).map_err(|e| {
            let fault = fault_of(&e, &[]);
            Fail::Input {
                argument: stringify!($x),
                field: fault.field,
                reason: fault.reason,
            }
        })?;
    };
}

macro_rules! export {
    { $doc:literal, $name:ident($($p:ident: $t:ty),*), null($($np:ident),*), load($(($lk:ident $($lp:ident)+)),*), store($($o:ident),*), $e:expr } => {
        #[doc = $doc]
        #[doc = "`detail` is null, or aligned and valid for writing one struct, with no overlap with another argument; overlap is not checked. Each call in progress uses its own struct."]
        #[doc = "Scalar and struct outputs are written only on success. Output arrays may contain partial values after `NO_VALUE`.

# Safety
Pointers must be null or aligned and valid for their lengths (at most `isize::MAX` bytes). Text must end in a zero byte. An output must overlap no other argument."]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($p: $t),*, detail: *mut RmCgtErrorDetail) -> i32 {
            const PARAMS: &[&str] = &[$(stringify!($p)),*];
            let result = (|| {
                $( if $np.is_null() {
                    return Err(Fault { code: at(RM_CGT_NULL_POINTER, stringify!($np), PARAMS),
                        field: stringify!($np), reason: "the pointer is null" });
                } )*
                run(PARAMS, || {
                    $( load_one!($lk $($lp)+); )*
                    let _value = $e;
                    $( put($o, _value); )*
                    Ok(())
                })
            })();
            finish(result, detail)
        }
    };
}

export! { "`nim::nim_product`.", rm_cgt_nim_product(a: u64, b: u64, out: *mut u64), null(out), load(), store(out), nim::nim_product(a, b) }
export! { "`nim::nim_square`.", rm_cgt_nim_square(a: u64, out: *mut u64), null(out), load(), store(out), nim::nim_square(a) }
export! { "`nim::nim_power`.", rm_cgt_nim_power(a: u64, e: u64, out: *mut u64), null(out), load(), store(out), nim::nim_power(a, e) }
export! { "`nim::nim_inverse`.", rm_cgt_nim_inverse(a: u64, out: *mut u64), null(out), load(), store(out), nim::nim_inverse(a)? }
export! { "`nimfield::nim_sqrt`.", rm_cgt_nim_sqrt(a: u64, out: *mut u64), null(out), load(), store(out), nimfield::nim_sqrt(a) }
export! { "`nimfield::nim_trace`.", rm_cgt_nim_trace(a: u64, out: *mut u64), null(out), load(), store(out), nimfield::nim_trace(a) }
export! { "`nimfield::nim_order`.", rm_cgt_nim_order(a: u64, out: *mut u64), null(out), load(), store(out), nimfield::nim_order(a)? }
export! { "`wythoff::wythoff_pair`.", rm_cgt_wythoff_pair(k: u64, out: *mut RmCgtPair), null(out), load(), store(out), pair_out(Some(wythoff::wythoff_pair(k)?)) }
export! { "`wythoff::is_wythoff_p_position`; 1 or 0.", rm_cgt_is_wythoff_p_position(a: u64, b: u64, out: *mut i32), null(out), load(), store(out), i32::from(wythoff::is_wythoff_p_position(a, b)) }
export! { "`wythoff::wythoff_winning_move`.", rm_cgt_wythoff_winning_move(a: u64, b: u64, out: *mut RmCgtPair), null(out), load(), store(out), pair_out(wythoff::wythoff_winning_move(a, b)) }
export! { "`surreal::birthday`.", rm_cgt_birthday(x: *const RmCgtDyadic, out: *mut u64), null(x, out), load((dyadic x)), store(out), surreal::birthday(x) }

export! { "`nimpos::nim_winning_move`.", rm_cgt_nim_winning_move(heaps: *const u64, heaps_len: usize, out: *mut RmCgtNimMove), null(heaps, out), load((slice heaps heaps_len)), store(out), move_out(nimpos::nim_winning_move(heaps)) }
export! { "`nimpos::misere_nim_is_p_position`.", rm_cgt_misere_nim_is_p_position(heaps: *const u64, heaps_len: usize, out: *mut i32), null(heaps, out), load((slice heaps heaps_len)), store(out), i32::from(nimpos::misere_nim_is_p_position(heaps)) }
export! { "`nimpos::moore_nim_is_p_position`.", rm_cgt_moore_nim_is_p_position(heaps: *const u64, heaps_len: usize, k: u32, out: *mut i32), null(heaps, out), load((slice heaps heaps_len)), store(out), i32::from(nimpos::moore_nim_is_p_position(heaps, k)?) }
export! { "`subtraction::subtraction_grundy`.", rm_cgt_subtraction_grundy(set: *const u32, set_len: usize, out: *mut u32, out_len: usize), null(set, out), load((slice set set_len), (buffer out out_len)), store(), subtraction::subtraction_grundy(set, out)? }
export! { "`subtraction::subtraction_period`.", rm_cgt_subtraction_period(set: *const u32, set_len: usize, out: *mut RmCgtPeriod), null(set, out), load((slice set set_len)), store(out), period_out(Some(subtraction::subtraction_period(set)?)) }
export! { "`octal::octal_grundy`.", rm_cgt_octal_grundy(code: *const c_char, out: *mut u32, out_len: usize), null(code, out), load((text code), (buffer out out_len)), store(), octal::octal_grundy(code, out)? }
export! { "`octal::octal_period`.", rm_cgt_octal_period(code: *const c_char, out: *mut u32, out_len: usize, period: *mut RmCgtPeriod), null(code, out, period), load((text code), (buffer out out_len)), store(period), period_out(octal::octal_period(code, out)?) }
export! { "`hackenbush::blue_red_string_value`.", rm_cgt_blue_red_string_value(blue: *const u8, blue_len: usize, out: *mut RmCgtDyadic), null(blue, out), load((blue blue blue_len)), store(out), dyadic_out(hackenbush::blue_red_string_value(blue)?) }
export! { "`hackenbush::green_tree_value`.", rm_cgt_green_tree_value(parent: *const u32, parent_len: usize, out: *mut u64), null(parent, out), load((slice parent parent_len)), store(out), hackenbush::green_tree_value(parent)? }
export! { "`surreal::simplest_between`.", rm_cgt_simplest_between(has_lo: i32, lo: *const RmCgtDyadic, has_hi: i32, hi: *const RmCgtDyadic, out: *mut RmCgtDyadic), null(lo, hi, out), load((bound has_lo lo), (bound has_hi hi)), store(out), dyadic_out(surreal::simplest_between(lo, hi)?) }
export! { "`surreal::sign_expansion`.", rm_cgt_sign_expansion(x: *const RmCgtDyadic, out: *mut i8, out_len: usize, len: *mut usize), null(x, out, len), load((dyadic x), (buffer out out_len)), store(len), surreal::sign_expansion(x, out)? }
export! { "`surreal::from_sign_expansion`.", rm_cgt_from_sign_expansion(signs: *const i8, signs_len: usize, out: *mut RmCgtDyadic), null(signs, out), load((slice signs signs_len)), store(out), dyadic_out(surreal::from_sign_expansion(signs)?) }
export! { "`surreal::canonical_options`.", rm_cgt_canonical_options(x: *const RmCgtDyadic, out: *mut RmCgtOptions), null(x, out), load((dyadic x)), store(out), options_out(surreal::canonical_options(x)) }
export! { "`thermograph::thermograph_of_number`.", rm_cgt_thermograph_of_number(x: *const RmCgtDyadic, out: *mut RmCgtThermograph), null(x, out), load((dyadic x)), store(out), thermograph_out(&thermograph::thermograph_of_number(x)?) }

export! { "`hackenbush::green_graph_value`; flat endpoint pairs, `edges_len` counts endpoints.", rm_cgt_green_graph_value(edges: *const u32, edges_len: usize, out: *mut u64), null(edges, out), load((slice edges edges_len)), store(out), green_graph_from_flat(edges)? }

/// Convert a flat endpoint array into the core graph's bounded edge pairs.
fn green_graph_from_flat(edges: &[u32]) -> Result<u64, Error> {
    if edges.len() > 512 || edges.len() % 2 != 0 {
        return Err(Error::InvalidInput {
            name: "edges",
            reason: "at most 256 pairs of vertex labels at most 256",
        });
    }
    let mut pairs = [(0, 0); 256];
    for (slot, pair) in pairs.iter_mut().zip(edges.chunks_exact(2)) {
        if let [u, v] = pair {
            *slot = (*u, *v);
        }
    }
    let pairs = pairs.get(..edges.len() / 2).ok_or(Error::NoValue {
        reason: "the result or an intermediate value does not fit its type",
    })?;
    hackenbush::green_graph_value(pairs)
}

export! { "`nimfield::nim_discrete_log`.", rm_cgt_nim_discrete_log(base: u64, a: u64, out: *mut u64), null(out), load(), store(out), nimfield::nim_discrete_log(base, a)? }
export! { "`nimfield::nim_is_primitive`; 1 or 0.", rm_cgt_nim_is_primitive(a: u64, out: *mut i32), null(out), load(), store(out), i32::from(nimfield::nim_is_primitive(a)) }
export! { "`nimfield::nim_product_128`; each 128-bit value is a low and a high 64-bit half.", rm_cgt_nim_product_128(a_lo: u64, a_hi: u64, b_lo: u64, b_hi: u64, out: *mut RmCgtU128), null(out), load(), store(out), u128_out(nimfield::nim_product_128(u128_of(a_lo, a_hi), u128_of(b_lo, b_hi))) }
export! { "`nimfield::nim_square_128`.", rm_cgt_nim_square_128(a_lo: u64, a_hi: u64, out: *mut RmCgtU128), null(out), load(), store(out), u128_out(nimfield::nim_square_128(u128_of(a_lo, a_hi))) }
export! { "`nimfield::nim_power_128`.", rm_cgt_nim_power_128(a_lo: u64, a_hi: u64, e_lo: u64, e_hi: u64, out: *mut RmCgtU128), null(out), load(), store(out), u128_out(nimfield::nim_power_128(u128_of(a_lo, a_hi), u128_of(e_lo, e_hi))) }
export! { "`nimfield::nim_inverse_128`.", rm_cgt_nim_inverse_128(a_lo: u64, a_hi: u64, out: *mut RmCgtU128), null(out), load(), store(out), u128_out(nimfield::nim_inverse_128(u128_of(a_lo, a_hi))?) }
export! { "`nimpos::staircase_nim_winning_move`; size is coins moved.", rm_cgt_staircase_nim_winning_move(coins: *const u64, coins_len: usize, out: *mut RmCgtNimMove), null(coins, out), load((slice coins coins_len)), store(out), move_out(nimpos::staircase_nim_winning_move(coins)) }
export! { "`nimpos::lasker_nim_grundy`.", rm_cgt_lasker_nim_grundy(n: u64, out: *mut u64), null(out), load(), store(out), nimpos::lasker_nim_grundy(n) }
export! { "`nimpos::lasker_nim_is_p_position`.", rm_cgt_lasker_nim_is_p_position(heaps: *const u64, heaps_len: usize, out: *mut i32), null(heaps, out), load((slice heaps heaps_len)), store(out), i32::from(nimpos::lasker_nim_is_p_position(heaps)) }
export! { "`octal::hex_grundy`.", rm_cgt_hex_grundy(code: *const c_char, out: *mut u32, out_len: usize), null(code, out), load((text code), (buffer out out_len)), store(), octal::hex_grundy(code, out)? }

/// Join two 64-bit halves into a 128-bit value.
fn u128_of(lo: u64, hi: u64) -> u128 {
    (u128::from(hi) << 64) | u128::from(lo)
}

/// Split a 128-bit value into the C halves.
fn u128_out(v: u128) -> RmCgtU128 {
    let [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p] = v.to_le_bytes();
    RmCgtU128 {
        lo: u64::from_le_bytes([a, b, c, d, e, f, g, h]),
        hi: u64::from_le_bytes([i, j, k, l, m, n, o, p]),
    }
}

/// The kind of a status code (its low byte).
#[unsafe(no_mangle)]
pub extern "C" fn rm_cgt_error_kind(code: i32) -> i32 {
    code & 255
}

/// The name of the kind of a full status code, as a C string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cgt_error_kind_name(code: i32) -> *const c_char {
    match code & 255 {
        RM_CGT_OK => c"ok",
        RM_CGT_INVALID_INPUT => c"invalid_input",
        RM_CGT_NO_VALUE => c"no_value",
        RM_CGT_NULL_POINTER => c"null_pointer",
        RM_CGT_PANIC => c"panic",
        RM_CGT_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

/// The version of the library, as a C string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cgt_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;
    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};

    const M: u64 = 0xDEAD;

    fn run1(f: extern "C" fn(u64, *mut u64, *mut RmCgtErrorDetail) -> i32, a: u64) -> (i32, u64) {
        let mut o = M;
        (f(a, &raw mut o, null_mut()), o)
    }
    fn name(code: i32) -> &'static str {
        // SAFETY: the function returns a pointer to a static C string.
        unsafe { CStr::from_ptr(rm_cgt_error_kind_name(code)) }
            .to_str()
            .unwrap_or("")
    }

    #[test]
    fn nim_values_equal_core() {
        let mut o = M;
        assert_eq!(rm_cgt_nim_product(2, 3, &raw mut o, null_mut()), 0);
        assert_eq!((o, nim::nim_product(2, 3)), (1, 1));
        assert_eq!(run1(rm_cgt_nim_square, 3), (0, nim::nim_square(3)));
        let r = rm_cgt_nim_power(0, 0, &raw mut o, null_mut());
        assert_eq!((r, o), (0, 1));
        assert_eq!(run1(rm_cgt_nim_inverse, 2), (0, 3));
        assert_eq!(run1(rm_cgt_nim_sqrt, 12345), (0, nimfield::nim_sqrt(12345)));
        assert_eq!(run1(rm_cgt_nim_trace, 6), (0, nimfield::nim_trace(6)));
        assert_eq!(
            run1(rm_cgt_nim_order, 2),
            (0, nimfield::nim_order(2).unwrap_or(0))
        );
    }

    #[test]
    fn wythoff_values() {
        let mut p = RmCgtPair {
            found: 7,
            a: 7,
            b: 7,
        };
        assert_eq!(rm_cgt_wythoff_pair(1, &raw mut p, null_mut()), 0);
        assert_eq!(
            p,
            RmCgtPair {
                found: 1,
                a: 1,
                b: 2
            }
        );
        let mut o = 9;
        assert_eq!(
            rm_cgt_is_wythoff_p_position(1, 2, &raw mut o, null_mut()),
            0
        );
        assert_eq!(o, 1);
        assert_eq!(
            rm_cgt_is_wythoff_p_position(1, 3, &raw mut o, null_mut()),
            0
        );
        assert_eq!(o, 0);
        assert_eq!(rm_cgt_wythoff_winning_move(0, 0, &raw mut p, null_mut()), 0);
        assert_eq!(p.found, 0);
        assert_eq!(rm_cgt_wythoff_winning_move(0, 4, &raw mut p, null_mut()), 0);
        assert_eq!(
            p,
            RmCgtPair {
                found: 1,
                a: 0,
                b: 0
            }
        );
    }

    #[test]
    fn birthday_value() {
        let x = RmCgtDyadic { num: -39, exp: 3 };
        let mut o = M;
        assert_eq!(rm_cgt_birthday(&raw const x, &raw mut o, null_mut()), 0);
        assert_eq!(o, 8);
    }

    #[test]
    fn error_codes_keep_marker() {
        assert_eq!(run1(rm_cgt_nim_inverse, 0), (257, M));
        assert_eq!(run1(rm_cgt_nim_order, 0), (257, M));
        let mut p = RmCgtPair {
            found: 5,
            a: 5,
            b: 5,
        };
        assert_eq!(rm_cgt_wythoff_pair(u64::MAX, &raw mut p, null_mut()), 2);
        assert_eq!(
            p,
            RmCgtPair {
                found: 5,
                a: 5,
                b: 5
            }
        );
        let x = RmCgtDyadic { num: 1, exp: 63 };
        let mut o = M;
        assert_eq!(rm_cgt_birthday(&raw const x, &raw mut o, null_mut()), 257);
        assert_eq!(o, M);
    }

    #[test]
    fn null_pointers() {
        let mut o = 0;
        assert_eq!(rm_cgt_birthday(null(), &raw mut o, null_mut()), 259);
        assert_eq!(rm_cgt_nim_inverse(2, null_mut(), null_mut()), 515);
        assert_eq!(rm_cgt_nim_product(2, 3, null_mut(), null_mut()), 771);
    }

    #[test]
    fn dyadic_conversion() {
        assert_eq!(dyadic_of(RmCgtDyadic { num: 6, exp: 3 }), Dyadic::new(3, 2));
        assert_eq!(
            dyadic_of(RmCgtDyadic { num: 2, exp: 63 }),
            Dyadic::new(1, 62)
        );
        let d = dyadic_out(Dyadic::new(6, 3).unwrap_or(Dyadic::ZERO));
        assert_eq!(d, RmCgtDyadic { num: 3, exp: 2 });
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_gives_4() {
        let mut detail = dirty_detail();
        let r = finish(
            run(&[], || {
                let c = core::hint::black_box(99);
                let _ = char::from_digit(1, c);
                Ok(())
            }),
            &raw mut detail,
        );
        assert_eq!(r, RM_CGT_PANIC);
        assert_eq!(detail.code, r);
        text(&detail.field, "");
        text(&detail.reason, "the library had an internal error");
    }

    #[test]
    fn names_kind_version_layout() {
        assert_eq!(name(0), "ok");
        assert_eq!(name(1), "invalid_input");
        assert_eq!(name(2), "no_value");
        assert_eq!(name(3), "null_pointer");
        assert_eq!(name(4), "panic");
        assert_eq!(name(5), "unknown_error");
        assert_eq!(name(771), "null_pointer");
        assert_eq!(name(99), "unknown");
        assert_eq!(rm_cgt_error_kind(771), 3);
        // SAFETY: the function returns a pointer to a static C string.
        let v = unsafe { CStr::from_ptr(rm_cgt_version()) };
        assert_eq!(v.to_str().unwrap_or(""), ricemath_cgt::VERSION);
        assert_eq!(
            (size_of::<RmCgtDyadic>(), offset_of!(RmCgtDyadic, exp)),
            (16, 8)
        );
        assert_eq!(size_of::<RmCgtPair>(), 24);
        assert_eq!(
            (offset_of!(RmCgtPair, a), offset_of!(RmCgtPair, b)),
            (8, 16)
        );
    }

    fn dirty_detail() -> RmCgtErrorDetail {
        RmCgtErrorDetail {
            code: 99,
            set: 31,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }

    fn text<const N: usize>(bytes: &[c_char; N], expected: &str) {
        let bytes = bytes.map(|b| *b.to_ne_bytes().first().unwrap_or(&0));
        let end = bytes.iter().position(|b| *b == 0).unwrap_or(N);
        assert_eq!(
            core::str::from_utf8(bytes.get(..end).unwrap_or_default()),
            Ok(expected)
        );
        assert!(bytes.iter().skip(end).all(|b| *b == 0));
    }

    fn no_numbers(d: &RmCgtErrorDetail) {
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!(d.expected_value.to_bits(), 0);
        assert_eq!(d.found_value.to_bits(), 0);
    }

    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmCgtErrorDetail>(), 208);
        macro_rules! offset {
            ($field:ident, $value:literal) => {
                assert_eq!(offset_of!(RmCgtErrorDetail, $field), $value);
            };
        }
        offset!(code, 0);
        offset!(set, 4);
        offset!(expected, 8);
        offset!(found, 16);
        offset!(index, 24);
        offset!(expected_value, 32);
        offset!(found_value, 40);
        offset!(field, 48);
        offset!(reason, 80);
        assert_eq!(RM_CGT_DETAIL_EXPECTED, 1);
        assert_eq!(RM_CGT_DETAIL_FOUND, 2);
        assert_eq!(RM_CGT_DETAIL_INDEX, 4);
        assert_eq!(RM_CGT_DETAIL_EXPECTED_VALUE, 8);
        assert_eq!(RM_CGT_DETAIL_FOUND_VALUE, 16);
    }

    fn failure_case(case: u8) -> RmCgtErrorDetail {
        const PAIR: RmCgtPair = RmCgtPair {
            found: 7,
            a: M,
            b: M,
        };
        const INVERSE: &str = "the nimber 0 has no inverse";
        const OVERFLOW: &str = "the result or an intermediate value does not fit its type";
        const EXPONENT: &str = "the denominator in lowest terms is above 2^62";
        let mut detail = dirty_detail();
        for with_detail in [true, false] {
            let ptr = if with_detail {
                &raw mut detail
            } else {
                null_mut()
            };
            let mut out = M;
            let mut pair = PAIR;
            let x = RmCgtDyadic { num: 1, exp: 63 };
            let (code, field, reason) = match case {
                0 => (rm_cgt_nim_inverse(0, &raw mut out, ptr), "a", INVERSE),
                1 => (
                    rm_cgt_wythoff_pair(u64::MAX, &raw mut pair, ptr),
                    "",
                    OVERFLOW,
                ),
                2 => (
                    rm_cgt_birthday(&raw const x, &raw mut out, ptr),
                    "exp",
                    EXPONENT,
                ),
                _ => (
                    rm_cgt_nim_product(2, 3, null_mut(), ptr),
                    "out",
                    "the pointer is null",
                ),
            };
            assert_eq!(
                code,
                match case {
                    1 => 2,
                    3 => 771,
                    _ => 257,
                }
            );
            assert_eq!(out, M);
            assert_eq!(pair, PAIR);
            assert_eq!(detail.code, code);
            text(&detail.field, field);
            text(&detail.reason, reason);
            no_numbers(&detail);
        }
        detail
    }

    #[test]
    fn error_details_and_success_reset() {
        for case in 0..4 {
            let _ = failure_case(case);
        }
        let mut detail = failure_case(0);
        let mut out = M;
        assert_eq!(rm_cgt_nim_product(2, 3, &raw mut out, &raw mut detail), 0);
        assert_eq!(out, 1);
        assert_eq!(detail.code, 0);
        text(&detail.field, "");
        text(&detail.reason, "");
        no_numbers(&detail);
    }

    #[test]
    fn copy_text_zero_short_and_exact_capacity() {
        let mut empty = [];
        copy_text(&mut empty, "é");
        assert_eq!(empty, []);
        let mut one = [1; 1];
        copy_text(&mut one, "a");
        assert_eq!(one, [0]);
        let mut short = [1; 2];
        copy_text(&mut short, "é");
        assert_eq!(short, [0, 0]);
        let mut exact = [1; 3];
        copy_text(&mut exact, "éx");
        text(&exact, "é");
        assert_eq!(exact.last(), Some(&0));
    }

    #[test]
    fn core_faults_and_utf8() {
        const ASCII31: &str = "1234567890123456789012345678901";
        const ASCII32: &str = "12345678901234567890123456789012";
        const ASCII40: &str = "1234567890123456789012345678901234567890";
        const UTF32: &str = "123456789012345678901234567890é";
        const UTF30: &str = "123456789012345678901234567890";
        const UTF128: &str = concat!(
            "1234567890123456789012345678901234567890",
            "1234567890123456789012345678901234567890",
            "1234567890123456789012345678901234567890123456é"
        );
        let fault = fault_of(
            &Error::InvalidInput {
                name: "a",
                reason: "bad",
            },
            &["a", "out"],
        );
        assert_eq!(fault.code, 257);
        text(&fault.detail().field, "a");
        assert_eq!(fault.detail().set, 0);
        let detail = fault_of(&Error::NoValue { reason: "absent" }, &[]).detail();
        assert_eq!(detail.code, 2);
        assert_eq!(detail.set, 0);
        text(&detail.field, "");
        text(&detail.reason, "absent");
        for (input, expected) in [
            (ASCII31, ASCII31),
            (ASCII32, ASCII31),
            (ASCII40, ASCII31),
            (UTF32, UTF30),
        ] {
            let detail = Fault {
                code: 1,
                field: input,
                reason: input,
            }
            .detail();
            text(&detail.field, expected);
            text(&detail.reason, input);
        }
        let mut reason = [1; 128];
        let ascii128 = [b'a'; 128];
        let ascii = core::str::from_utf8(&ascii128).unwrap_or("");
        copy_text(&mut reason, ascii);
        text(&reason, ascii.get(..127).unwrap_or(""));
        reason.fill(1);
        copy_text(&mut reason, UTF128);
        text(&reason, UTF128.get(..126).unwrap_or(""));
    }

    #[cfg(feature = "std")]
    #[test]
    fn details_are_owned_by_each_thread() {
        let threads: Vec<_> = (0..4)
            .map(|case| std::thread::spawn(move || failure_case(case)))
            .collect();
        for thread in threads {
            assert!(thread.join().is_ok());
        }
    }

    fn same<T: core::fmt::Debug + PartialEq>(actual: &T, expected: &T) {
        assert_eq!(actual, expected);
    }
    macro_rules! check {
        ($actual:expr => $expected:expr) => {
            same(&$actual, &$expected);
        };
    }
    #[test]
    fn positions_games_values() {
        let heaps = [1, 2, 4];
        let mut mv = move_out(Some((9, 9)));
        check! { rm_cgt_nim_winning_move(heaps.as_ptr(), 3, &raw mut mv, null_mut()) => 0 };
        check! { mv.found => 1 };
        check! { Some((mv.heap, mv.size)) => nimpos::nim_winning_move(&heaps) };
        let mut b = 9;
        check! { rm_cgt_misere_nim_is_p_position(heaps.as_ptr(), 3, &raw mut b, null_mut()) => 0 };
        check! { b => i32::from(nimpos::misere_nim_is_p_position(&heaps)) };
        check! { rm_cgt_moore_nim_is_p_position(heaps.as_ptr(), 3, 2, &raw mut b, null_mut()) => 0 };
        check! { Ok(b != 0) => nimpos::moore_nim_is_p_position(&heaps, 2) };
        check! { rm_cgt_nim_winning_move(heaps.as_ptr(), 0, &raw mut mv, null_mut()) => 0 };
        check! { (mv.found, mv.heap, mv.size) => (0, 0, 0) };
    }

    #[test]
    fn games_values() {
        let set = [1, 3];
        let mut out = [99; 400];
        let mut expected = [0; 400];
        let mut period = period_out(Some((9, 9)));
        check! { rm_cgt_subtraction_grundy(set.as_ptr(), 2, out.as_mut_ptr(), 400, null_mut()) => 0 };
        check! { subtraction::subtraction_grundy(&set, &mut expected).is_ok() => true };
        check! { out => expected };
        check! { rm_cgt_subtraction_period(set.as_ptr(), 2, &raw mut period, null_mut()) => 0 };
        check! { Ok((period.start, period.period)) => subtraction::subtraction_period(&set) };
        check! { period.found => 1 };
        check! { rm_cgt_octal_grundy(c"0.77".as_ptr(), out.as_mut_ptr(), 400, null_mut()) => 0 };
        check! { octal::octal_grundy("0.77", &mut expected).is_ok() => true };
        check! { out => expected };
        check! { rm_cgt_octal_period(c"0.77".as_ptr(), out.as_mut_ptr(), 400, &raw mut period, null_mut()) => 0 };
        check! { Ok(Some((period.start, period.period))) => octal::octal_period("0.77", &mut expected) };
        check! { (period.found, period.start, period.period) => (1, 71, 12) };
        check! { out => expected };
        check! { rm_cgt_octal_period(c"0.77".as_ptr(), out.as_mut_ptr(), 0, &raw mut period, null_mut()) => 0 };
        check! { (period.found, period.start, period.period) => (0, 0, 0) };
        let mut d = RmCgtDyadic { num: 99, exp: 0 };
        check! { rm_cgt_blue_red_string_value([1, 0, 1].as_ptr(), 3, &raw mut d, null_mut()) => 0 };
        check! { dyadic_of(d) => hackenbush::blue_red_string_value(&[true, false, true]) };
        let mut tree = M;
        check! { rm_cgt_green_tree_value([0, 1].as_ptr(), 2, &raw mut tree, null_mut()) => 0 };
        check! { Ok(tree) => hackenbush::green_tree_value(&[0, 1]) };
    }

    #[test]
    fn surreal_values() {
        let mut d = RmCgtDyadic { num: 99, exp: 0 };
        let x = RmCgtDyadic { num: -39, exp: 3 };
        let core = dyadic_of(x).unwrap_or(Dyadic::ZERO);
        let mut signs = [0; 8];
        let mut want = [0; 8];
        let mut len = 99;
        check! { rm_cgt_sign_expansion(&raw const x, signs.as_mut_ptr(), 8, &raw mut len, null_mut()) => 0 };
        check! { Ok(len) => surreal::sign_expansion(core, &mut want) };
        check! { (len, signs) => (8, want) };
        check! { rm_cgt_from_sign_expansion(signs.as_ptr(), 8, &raw mut d, null_mut()) => 0 };
        check! { dyadic_of(d) => surreal::from_sign_expansion(&signs) };
        let mut options = options_out((None, None));
        check! { rm_cgt_canonical_options(&raw const x, &raw mut options, null_mut()) => 0 };
        check! { options => options_out(surreal::canonical_options(core)) };
        for num in [-2, 0, 2] {
            let x = RmCgtDyadic { num, exp: 0 };
            check! { rm_cgt_canonical_options(&raw const x, &raw mut options, null_mut()) => 0 };
            let expected = match num.cmp(&0) {
                core::cmp::Ordering::Less => (0, 1, 0, num + 1),
                core::cmp::Ordering::Equal => (0, 0, 0, 0),
                core::cmp::Ordering::Greater => (1, 0, num - 1, 0),
            };
            check! { (options.has_left, options.has_right, options.left.num, options.right.num) => expected };
            check! { (options.left.exp, options.right.exp) => (0, 0) };
        }
        let mut graph = RmCgtThermograph {
            mast: d,
            temperature: d,
            left_len: 99,
            right_len: 99,
            left: [[d; 2]; RM_CGT_MAX_POINTS],
            right: [[d; 2]; RM_CGT_MAX_POINTS],
        };
        check! { rm_cgt_thermograph_of_number(&raw const x, &raw mut graph, null_mut()) => 0 };
        if let Ok(expected) = thermograph::thermograph_of_number(core) {
            check! { graph.mast => dyadic_out(expected.mast()) };
            check! { graph.temperature => dyadic_out(expected.temperature()) };
            for (wall, source, len) in [
                (&graph.left, expected.left_wall(), graph.left_len),
                (&graph.right, expected.right_wall(), graph.right_len),
            ] {
                check! { len => source.len() };
                for (point, want) in wall.iter().zip(source) {
                    check! { *point => want.map(dyadic_out) };
                }
                check! { wall.iter().skip(len).all(|p| *p == [dyadic_out(Dyadic::ZERO); 2]) => true };
            }
        }
        let hi = RmCgtDyadic { num: 3, exp: 0 };
        check! { rm_cgt_simplest_between(1, &raw const x, 1, &raw const hi, &raw mut d, null_mut()) => 0 };
        check! { dyadic_of(d) => surreal::simplest_between(Some(core), Some(Dyadic::from_int(3))) };
    }

    #[test]
    fn positions_games_errors() {
        let good = RmCgtDyadic { num: 3, exp: 0 };
        let bad = RmCgtDyadic { num: 1, exp: 63 };
        let x = RmCgtDyadic { num: -39, exp: 3 };
        let marker = RmCgtDyadic { num: 99, exp: 7 };
        let mut d = marker;
        let mut out = [99; 8];
        let mut len = 99;
        let mut b = 99;
        let mut tree = M;
        let mut period = period_out(Some((9, 9)));
        let mut mv = move_out(Some((9, 9)));

        check! { rm_cgt_moore_nim_is_p_position([1, 1].as_ptr(), 2, 0, &raw mut b, null_mut()) => 769 };
        for set in [&[3, 2][..], &[][..]] {
            check! { rm_cgt_subtraction_grundy(set.as_ptr(), set.len(), out.as_mut_ptr(), 8, null_mut()) => 257 };
            check! { rm_cgt_subtraction_period(set.as_ptr(), set.len(), &raw mut period, null_mut()) => 257 };
        }
        let invalid = [c_char::from_ne_bytes([255]), 0];
        for code in [
            c"0.8".as_ptr(),
            c"1.07".as_ptr(),
            c"0.70".as_ptr(),
            invalid.as_ptr(),
        ] {
            check! { rm_cgt_octal_grundy(code, out.as_mut_ptr(), 8, null_mut()) => 257 };
            check! { rm_cgt_octal_period(code, out.as_mut_ptr(), 8, &raw mut period, null_mut()) => 257 };
        }
        check! { rm_cgt_blue_red_string_value([2].as_ptr(), 1, &raw mut d, null_mut()) => 257 };
        check! { rm_cgt_green_tree_value([0, 2].as_ptr(), 2, &raw mut tree, null_mut()) => 257 };
        check! { rm_cgt_from_sign_expansion([1, 0, 1].as_ptr(), 3, &raw mut d, null_mut()) => 257 };
        let mut signs = [99; 8];
        check! { rm_cgt_sign_expansion(&raw const bad, signs.as_mut_ptr(), 8, &raw mut len, null_mut()) => 257 };
        check! { rm_cgt_simplest_between(0, &raw const good, 1, &raw const bad, &raw mut d, null_mut()) => 1025 };
        check! { rm_cgt_simplest_between(2, &raw const good, 0, &raw const good, &raw mut d, null_mut()) => 257 };
        let max = RmCgtDyadic {
            num: i64::MAX,
            exp: 0,
        };
        check! { rm_cgt_simplest_between(1, &raw const max, 0, &raw const good, &raw mut d, null_mut()) => 2 };
        check! { rm_cgt_nim_winning_move(null(), 0, &raw mut mv, null_mut()) => 259 };
        check! { rm_cgt_subtraction_grundy([1].as_ptr(), 1, null_mut(), 0, null_mut()) => 771 };
        check! { rm_cgt_octal_grundy(null(), out.as_mut_ptr(), 8, null_mut()) => 259 };
        check! { rm_cgt_octal_period(c"0.77".as_ptr(), null_mut(), 0, &raw mut period, null_mut()) => 515 };
        check! { rm_cgt_octal_period(c"0.77".as_ptr(), out.as_mut_ptr(), 8, null_mut(), null_mut()) => 1027 };
        check! { rm_cgt_sign_expansion(&raw const x, signs.as_mut_ptr(), 8, null_mut(), null_mut()) => 1027 };
        check! { rm_cgt_simplest_between(0, null(), 0, &raw const good, &raw mut d, null_mut()) => 515 };
        check! { rm_cgt_simplest_between(0, &raw const good, 0, null(), &raw mut d, null_mut()) => 1027 };
        check! { rm_cgt_simplest_between(0, &raw const good, 0, &raw const good, null_mut(), null_mut()) => 1283 };
        check! { d => marker };
        check! { (b, tree, len, signs) => (99, M, 99, [99; 8]) };
        check! { (mv.found, mv.heap, mv.size) => (1, 9, 9) };
        check! { (period.found, period.start, period.period) => (1, 9, 9) };
        for x in [good, bad] {
            check! { rm_cgt_simplest_between(0, &raw const x, 0, &raw const x, &raw mut d, null_mut()) => 0 };
            check! { d => dyadic_out(Dyadic::ZERO) };
        }
    }

    #[test]
    fn surreal_error_details() {
        let good = RmCgtDyadic { num: 3, exp: 0 };
        let bad = RmCgtDyadic { num: 1, exp: 63 };
        let x = RmCgtDyadic { num: -39, exp: 3 };
        let mut d = good;
        let mut signs = [99; 8];
        let mut len = 99;
        for with_detail in [true, false] {
            let mut detail = dirty_detail();
            let ptr = if with_detail {
                &raw mut detail
            } else {
                null_mut()
            };
            macro_rules! detail_case {
                ($call:expr => $code:expr, $field:expr, $reason:expr) => {
                    check! { $call => $code };
                    if with_detail {
                        check! { detail.code => $code };
                        text(&detail.field, $field);
                        text(&detail.reason, $reason);
                        no_numbers(&detail);
                    }
                };
            }
            detail_case! { rm_cgt_simplest_between(1, &raw const good, 1, &raw const good, &raw mut d, ptr) => 1025, "hi", "must be above lo" };
            detail_case! { rm_cgt_simplest_between(1, &raw const bad, 0, &raw const good, &raw mut d, ptr) => 513, "exp", "the denominator in lowest terms is above 2^62" };
            detail_case! { rm_cgt_simplest_between(0, &raw const good, 2, &raw const good, &raw mut d, ptr) => 769, "has_hi", "the flag is not 0 or 1" };
            detail_case! { rm_cgt_sign_expansion(&raw const x, signs.as_mut_ptr(), 7, &raw mut len, ptr) => 513, "out", "shorter than the birthday of x" };
        }
        check! { d => good };
        check! { (len, signs) => (99, [99; 8]) };
    }

    #[test]
    fn c_input_details_and_validation_order() {
        let bad = RmCgtDyadic { num: 1, exp: 63 };
        let marker = RmCgtDyadic { num: 99, exp: 7 };
        let mut out = marker;
        let mut values = [99; 1];
        let invalid = [c_char::from_ne_bytes([255]), 0];
        for with_detail in [true, false] {
            let mut detail = dirty_detail();
            let ptr = if with_detail {
                &raw mut detail
            } else {
                null_mut()
            };
            macro_rules! failure {
                ($call:expr, $code:literal, $field:literal, $reason:literal) => {
                    check! { $call => $code };
                    if with_detail {
                        check! { detail.code => $code };
                        text(&detail.field, $field);
                        text(&detail.reason, $reason);
                        no_numbers(&detail);
                    }
                    check! { out => marker };
                    check! { values => [99] };
                };
            }
            failure!(
                rm_cgt_blue_red_string_value([2].as_ptr(), 1, &raw mut out, ptr),
                257,
                "blue",
                "each byte must be 0 or 1"
            );
            failure!(
                rm_cgt_octal_grundy(invalid.as_ptr(), values.as_mut_ptr(), 1, ptr),
                257,
                "code",
                "the text is not UTF-8"
            );
            failure!(
                rm_cgt_simplest_between(2, &raw const bad, 2, &raw const bad, &raw mut out, ptr),
                257,
                "has_lo",
                "the flag is not 0 or 1"
            );
            failure!(
                rm_cgt_simplest_between(1, &raw const bad, 2, &raw const bad, &raw mut out, ptr),
                513,
                "exp",
                "the denominator in lowest terms is above 2^62"
            );
            failure!(
                rm_cgt_simplest_between(0, &raw const bad, 1, &raw const bad, &raw mut out, ptr),
                1025,
                "exp",
                "the denominator in lowest terms is above 2^62"
            );
            failure!(
                rm_cgt_simplest_between(2, &raw const bad, 2, null(), &raw mut out, ptr),
                1027,
                "hi",
                "the pointer is null"
            );
            failure!(
                rm_cgt_octal_grundy(invalid.as_ptr(), null_mut(), 0, ptr),
                515,
                "out",
                "the pointer is null"
            );
        }
    }

    #[test]
    fn positions_games_layouts() {
        macro_rules! layout { ($t:ty, $size:literal, $($field:ident: $offset:literal),*) => {
            check! { size_of::<$t>() => $size };
            $(check! { offset_of!($t, $field) => $offset };)*
        }; }
        layout!(RmCgtNimMove, 24, found: 0, heap: 8, size: 16);
        layout!(RmCgtPeriod, 24, found: 0, start: 8, period: 16);
        layout!(RmCgtOptions, 40, has_left: 0, has_right: 4, left: 8, right: 24);
        layout!(RmCgtThermograph, 2096, mast: 0, temperature: 16, left_len: 32, right_len: 40, left: 48, right: 1072);
        check! { RM_CGT_MAX_POINTS => thermograph::MAX_POINTS };
    }
}
