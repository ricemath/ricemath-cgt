//! WebAssembly module for `ricemath-cgt`: a plain C ABI with one numbered call export.
//!
//! Argument and result lists are `f64`. An integer that can be wider than 53 bits (`u64`, `i64`,
//! each half of a `u128`) travels as its bit pattern in an `f64` slot. Small integers (counts,
//! flags, `u32`, `usize`) are plain numbers. A dyadic is two slots: the numerator bits and the
//! exponent. See `docs/wasm.md`.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_cgt::thermograph::{Thermograph, thermograph, thermograph_of_number};
use ricemath_cgt::{Dyadic, Error, hackenbush, nim, nimfield, nimpos, octal};
use ricemath_cgt::{subtraction, surreal, wythoff};
use ricemath_cgt_capi::{RM_CGT_OK, RmCgtErrorDetail, fault_of};

/// The status of a call with a wrong count, an unknown function number or a bad value.
pub const RM_CGT_WASM_BAD_CALL: i32 = 100;
/// The most values in an argument list, a result list or an output size.
pub const MAX_VALUES: usize = 16_777_216;

/// The function names; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 37] = [
    c"blue_red_string_value",
    c"green_tree_value",
    c"green_graph_value",
    c"nim_product",
    c"nim_square",
    c"nim_power",
    c"nim_inverse",
    c"nim_sqrt",
    c"nim_trace",
    c"nim_order",
    c"nim_discrete_log",
    c"nim_is_primitive",
    c"nim_product_128",
    c"nim_square_128",
    c"nim_power_128",
    c"nim_inverse_128",
    c"nim_winning_move",
    c"misere_nim_is_p_position",
    c"moore_nim_is_p_position",
    c"staircase_nim_winning_move",
    c"lasker_nim_grundy",
    c"lasker_nim_is_p_position",
    c"octal_grundy",
    c"octal_period",
    c"hex_grundy",
    c"subtraction_grundy",
    c"subtraction_period",
    c"birthday",
    c"simplest_between",
    c"sign_expansion",
    c"from_sign_expansion",
    c"canonical_options",
    c"thermograph_of_number",
    c"thermograph",
    c"wythoff_pair",
    c"is_wythoff_p_position",
    c"wythoff_winning_move",
];

/// A failed call.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call is wrong: the count, the function number or a value; the text says which.
    BadCall(&'static str),
    /// A core error, with the C library status and detail.
    Core(ricemath_cgt_capi::Fault),
}

impl Fault {
    /// The status code: 100, or the code of the C library.
    #[must_use]
    pub fn status(&self) -> i32 {
        match self {
            Self::BadCall(_) => RM_CGT_WASM_BAD_CALL,
            Self::Core(fault) => fault.detail().code,
        }
    }
}

type R<T> = Result<T, Fault>;

fn bad<T>(why: &'static str) -> R<T> {
    Err(Fault::BadCall(why))
}

/// A core result, with the C library status for the Rust parameter names `params`.
fn ck<T>(result: Result<T, Error>, params: &[&str]) -> R<T> {
    result.map_err(|e| Fault::Core(fault_of(&e, params)))
}

/// The integer in `x`, if it is one in `0..=u32::MAX`.
fn to_u32(x: f64) -> Option<u32> {
    if !(0.0..=4_294_967_295.0).contains(&x) || x.fract().abs() > 0.0 {
        return None;
    }
    let (mut lo, mut hi) = (0_u32, u32::MAX);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if f64::from(mid) < x {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    Some(lo)
}

fn num(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}
fn put_u64(out: &mut Vec<f64>, v: u64) {
    out.push(f64::from_bits(v));
}
fn put_dyadic(out: &mut Vec<f64>, d: Dyadic) {
    put_u64(out, u64::from_ne_bytes(d.numerator().to_ne_bytes()));
    out.push(f64::from(d.exponent()));
}
fn put_wall(out: &mut Vec<f64>, wall: &[[Dyadic; 2]]) {
    for d in wall.iter().flatten() {
        put_dyadic(out, *d);
    }
}
fn put_move(out: &mut Vec<f64>, m: Option<(usize, u64)>) {
    let (heap, size) = m.unwrap_or((0, 0));
    out.push(f64::from(u8::from(m.is_some())));
    out.push(num(heap));
    put_u64(out, size);
}
fn put_flag(out: &mut Vec<f64>, b: bool) {
    out.push(f64::from(u8::from(b)));
}
fn put_u128(out: &mut Vec<f64>, v: u128) {
    put_u64(out, u64::try_from(v & u128::from(u64::MAX)).unwrap_or(0));
    put_u64(out, u64::try_from(v >> 64).unwrap_or(0));
}

/// A reader of the argument list.
struct Rd<'a>(&'a [f64]);

impl Rd<'_> {
    fn raw(&mut self) -> R<f64> {
        let (first, rest) = self
            .0
            .split_first()
            .ok_or(Fault::BadCall("too few values"))?;
        self.0 = rest;
        Ok(*first)
    }
    fn u64(&mut self) -> R<u64> {
        Ok(self.raw()?.to_bits())
    }
    fn u128(&mut self) -> R<u128> {
        let lo = u128::from(self.u64()?);
        Ok(lo | (u128::from(self.u64()?) << 64))
    }
    fn u32(&mut self) -> R<u32> {
        to_u32(self.raw()?).ok_or(Fault::BadCall("not an integer in 0..=4294967295"))
    }
    fn count(&mut self) -> R<usize> {
        let n = usize::try_from(self.u32()?).unwrap_or(usize::MAX);
        if n > MAX_VALUES {
            bad("a size is above 16777216")
        } else {
            Ok(n)
        }
    }
    fn dyadic(&mut self) -> R<Dyadic> {
        let num = i64::from_ne_bytes(self.u64()?.to_ne_bytes());
        let exp = self.u32()?;
        ck(Dyadic::new(num, exp), &["exp"])
    }
    /// The rest of the list as bit patterns.
    fn bits(&mut self) -> Vec<u64> {
        core::mem::take(&mut self.0)
            .iter()
            .map(|x| x.to_bits())
            .collect()
    }
    fn end(&self) -> R<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            bad("too many values")
        }
    }
    /// The rest of the list, each value converted by `f`.
    fn rest<T>(&mut self, f: fn(f64) -> R<T>) -> R<Vec<T>> {
        let all = core::mem::take(&mut self.0);
        all.iter().map(|x| f(*x)).collect()
    }
}

fn word(x: f64) -> R<u32> {
    to_u32(x).map_or_else(|| bad("not an integer"), Ok)
}
fn flag(x: f64) -> R<bool> {
    match to_u32(x) {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => bad("a flag must be 0 or 1"),
    }
}
fn sign(x: f64) -> R<i8> {
    if x.total_cmp(&1.0).is_eq() {
        Ok(1)
    } else if x.total_cmp(&-1.0).is_eq() {
        Ok(-1)
    } else if x == 0.0 {
        // Zero is a well-formed slot: the core rejects it as `InvalidInput:signs`.
        Ok(0)
    } else {
        bad("a sign must be 1 or -1")
    }
}
fn text(r: &mut Rd<'_>) -> R<String> {
    let chars = r.rest(|x| {
        to_u32(x)
            .and_then(char::from_u32)
            .map_or_else(|| bad("bad code point"), Ok)
    })?;
    Ok(chars.into_iter().collect())
}

fn from_hackenbush(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> R<()> {
    match function {
        0 => {
            let blue = r.rest(flag)?;
            put_dyadic(
                out,
                ck(hackenbush::blue_red_string_value(&blue), &["blue"])?,
            );
        }
        1 => put_u64(
            out,
            ck(hackenbush::green_tree_value(&r.rest(word)?), &["parent"])?,
        ),
        _ => {
            let flat = r.rest(word)?;
            if flat.len() % 2 != 0 {
                return bad("edges need an even count");
            }
            let edges: Vec<(u32, u32)> = flat
                .chunks_exact(2)
                .filter_map(|p| p.first().copied().zip(p.last().copied()))
                .collect();
            put_u64(out, ck(hackenbush::green_graph_value(&edges), &["edges"])?);
        }
    }
    Ok(())
}

fn from_nim(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> R<()> {
    match function {
        3 => put_u64(out, nim::nim_product(r.u64()?, r.u64()?)),
        4 => put_u64(out, nim::nim_square(r.u64()?)),
        5 => put_u64(out, nim::nim_power(r.u64()?, r.u64()?)),
        6 => put_u64(out, ck(nim::nim_inverse(r.u64()?), &["a"])?),
        7 => put_u64(out, nimfield::nim_sqrt(r.u64()?)),
        8 => put_u64(out, nimfield::nim_trace(r.u64()?)),
        9 => put_u64(out, ck(nimfield::nim_order(r.u64()?), &["a"])?),
        10 => put_u64(
            out,
            ck(
                nimfield::nim_discrete_log(r.u64()?, r.u64()?),
                &["base", "a"],
            )?,
        ),
        11 => put_flag(out, nimfield::nim_is_primitive(r.u64()?)),
        12 => put_u128(out, nimfield::nim_product_128(r.u128()?, r.u128()?)),
        13 => put_u128(out, nimfield::nim_square_128(r.u128()?)),
        14 => put_u128(out, nimfield::nim_power_128(r.u128()?, r.u128()?)),
        _ => put_u128(out, ck(nimfield::nim_inverse_128(r.u128()?), &["a"])?),
    }
    r.end()
}

fn from_nimpos(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> R<()> {
    match function {
        16 => put_move(out, nimpos::nim_winning_move(&r.bits())),
        17 => put_flag(out, nimpos::misere_nim_is_p_position(&r.bits())),
        18 => {
            let k = r.u32()?;
            put_flag(
                out,
                ck(
                    nimpos::moore_nim_is_p_position(&r.bits(), k),
                    &["heaps", "heaps_len", "k"],
                )?,
            );
        }
        19 => put_move(out, nimpos::staircase_nim_winning_move(&r.bits())),
        20 => {
            put_u64(out, nimpos::lasker_nim_grundy(r.u64()?));
            r.end()?;
        }
        _ => put_flag(out, nimpos::lasker_nim_is_p_position(&r.bits())),
    }
    Ok(())
}

/// Grundy values: the output size, then the rest of the list is the code or the set.
fn from_games(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> R<()> {
    if function == 26 {
        let (start, period) = ck(subtraction::subtraction_period(&r.rest(word)?), &["set"])?;
        out.extend([num(start), num(period)]);
        return Ok(());
    }
    let mut values = vec![0_u32; r.count()?];
    match function {
        22 => ck(
            octal::octal_grundy(&text(r)?, &mut values),
            &["code", "out", "out_len"],
        )?,
        24 => ck(
            octal::hex_grundy(&text(r)?, &mut values),
            &["code", "out", "out_len"],
        )?,
        25 => ck(
            subtraction::subtraction_grundy(&r.rest(word)?, &mut values),
            &["set", "set_len", "out", "out_len"],
        )?,
        _ => {
            let found = ck(
                octal::octal_period(&text(r)?, &mut values),
                &["code", "out", "out_len"],
            )?;
            let (start, period) = found.unwrap_or((0, 0));
            out.extend([
                f64::from(u8::from(found.is_some())),
                num(start),
                num(period),
            ]);
        }
    }
    out.extend(values.iter().map(|v| f64::from(*v)));
    Ok(())
}

/// A game tree: 0 and a dyadic is a number; 1, the two option counts and the options is a game.
fn game(r: &mut Rd<'_>, depth: u32) -> R<Thermograph> {
    if depth > 64 {
        return bad("the game tree is too deep");
    }
    match r.u32()? {
        0 => ck(thermograph_of_number(r.dyadic()?), &["x"]),
        1 => {
            let (nl, nr) = (r.count()?, r.count()?);
            if nl + nr > r.0.len() {
                return bad("too few values");
            }
            let left = (0..nl).map(|_| game(r, depth + 1)).collect::<R<Vec<_>>>()?;
            let right = (0..nr).map(|_| game(r, depth + 1)).collect::<R<Vec<_>>>()?;
            ck(thermograph(&left, &right), &["left", "right"])
        }
        _ => bad("a game tree tag is 0 or 1"),
    }
}

fn put_thermograph(out: &mut Vec<f64>, t: &Thermograph) {
    put_dyadic(out, t.mast());
    put_dyadic(out, t.temperature());
    out.extend([num(t.left_wall().len()), num(t.right_wall().len())]);
    put_wall(out, t.left_wall());
    put_wall(out, t.right_wall());
}

fn from_surreal(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> R<()> {
    match function {
        27 => put_u64(out, surreal::birthday(r.dyadic()?)),
        28 => {
            let bound = |r: &mut Rd<'_>| -> R<Option<Dyadic>> {
                let (has, d) = (flag(r.raw()?)?, r.dyadic()?);
                Ok(has.then_some(d))
            };
            let (lo, hi) = (bound(r)?, bound(r)?);
            put_dyadic(
                out,
                ck(
                    surreal::simplest_between(lo, hi),
                    &["has_lo", "lo", "has_hi", "hi"],
                )?,
            );
        }
        29 => {
            let x = r.dyadic()?;
            let mut signs = vec![0_i8; r.count()?];
            let len = ck(surreal::sign_expansion(x, &mut signs), &["x", "out"])?;
            out.extend(signs.iter().take(len).map(|s| f64::from(*s)));
        }
        30 => put_dyadic(
            out,
            ck(surreal::from_sign_expansion(&r.rest(sign)?), &["signs"])?,
        ),
        31 => {
            let (left, right) = surreal::canonical_options(r.dyadic()?);
            out.extend([
                f64::from(u8::from(left.is_some())),
                f64::from(u8::from(right.is_some())),
            ]);
            put_dyadic(out, left.unwrap_or(Dyadic::ZERO));
            put_dyadic(out, right.unwrap_or(Dyadic::ZERO));
        }
        32 => put_thermograph(out, &ck(thermograph_of_number(r.dyadic()?), &["x"])?),
        _ => put_thermograph(out, &game(r, 0)?),
    }
    Ok(())
}

fn from_wythoff(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> R<()> {
    match function {
        34 => {
            let (a, b) = ck(wythoff::wythoff_pair(r.u64()?), &["k"])?;
            put_u64(out, a);
            put_u64(out, b);
        }
        35 => put_flag(out, wythoff::is_wythoff_p_position(r.u64()?, r.u64()?)),
        _ => {
            let found = wythoff::wythoff_winning_move(r.u64()?, r.u64()?);
            let (a, b) = found.unwrap_or((0, 0));
            put_flag(out, found.is_some());
            put_u64(out, a);
            put_u64(out, b);
        }
    }
    Ok(())
}

/// Calls the function number `function` with `args`; the result list replaces `out`.
///
/// # Errors
/// `BadCall` for an unknown number, a wrong count or a list above 16777216 values; `Core` for
/// an error of the core.
pub fn call(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return bad("the list is above 16777216 values");
    }
    let r = &mut Rd(args);
    let done = match function {
        0..=2 => from_hackenbush(function, r, out),
        3..=15 => from_nim(function, r, out),
        16..=21 => from_nimpos(function, r, out),
        22..=26 => from_games(function, r, out),
        27..=33 => from_surreal(function, r, out),
        34..=36 => from_wythoff(function, r, out),
        _ => return bad("unknown function number"),
    };
    let done = done.and_then(|()| r.end());
    if done.is_err() {
        out.clear();
    }
    done
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmCgtErrorDetail,
}

fn clean_detail(code: i32) -> RmCgtErrorDetail {
    RmCgtErrorDetail {
        code,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        args: Vec::new(),
        result: Vec::new(),
        detail: clean_detail(RM_CGT_OK),
    });
}

fn address<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

/// Sizes the argument list to `count` values and returns its address; 0 above the limit.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cgt_wasm_args(count: u32) -> u32 {
    STATE.with_borrow_mut(|s| {
        let n = usize::try_from(count).unwrap_or(usize::MAX);
        s.args.clear();
        if n > MAX_VALUES {
            return 0;
        }
        s.args.resize(n, 0.0);
        address(s.args.as_ptr())
    })
}

/// Calls the function number `function` on the argument list; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cgt_wasm_call(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        let outcome = call(function, &s.args, &mut s.result);
        let (status, detail) = match outcome {
            Ok(()) => (RM_CGT_OK, clean_detail(RM_CGT_OK)),
            Err(f @ Fault::Core(c)) => (f.status(), c.detail()),
            Err(f @ Fault::BadCall(_)) => (f.status(), clean_detail(RM_CGT_WASM_BAD_CALL)),
        };
        s.detail = detail;
        status
    })
}

/// The address of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cgt_wasm_result_ptr() -> u32 {
    STATE.with_borrow(|s| address(s.result.as_ptr()))
}

/// The number of values in the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cgt_wasm_result_len() -> u32 {
    STATE.with_borrow(|s| u32::try_from(s.result.len()).unwrap_or(u32::MAX))
}

/// The address of the error detail record of the C library (208 bytes).
#[unsafe(no_mangle)]
pub extern "C" fn rm_cgt_wasm_error_ptr() -> u32 {
    STATE.with_borrow(|s| address(&raw const s.detail))
}

/// The number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cgt_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}

/// The address of the terminated name of a function; 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cgt_wasm_function_name(function: u32) -> u32 {
    let name = usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i));
    name.map_or(0, |n| address(n.as_ptr()))
}

/// The address of the terminated name of the kind of a status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cgt_wasm_status_name(status: i32) -> u32 {
    if status == RM_CGT_WASM_BAD_CALL {
        return address(c"bad_call".as_ptr());
    }
    address(ricemath_cgt_capi::rm_cgt_error_kind_name(status))
}

/// The address of the terminated version of the library.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cgt_wasm_version() -> u32 {
    address(ricemath_cgt_capi::rm_cgt_version())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits(x: &[f64]) -> Vec<u64> {
        x.iter().map(|v| v.to_bits()).collect()
    }
    fn u(x: u64) -> f64 {
        f64::from_bits(x)
    }
    fn n(x: u32) -> f64 {
        f64::from(x)
    }
    fn dy(d: Dyadic) -> Vec<f64> {
        let mut v = Vec::new();
        put_dyadic(&mut v, d);
        v
    }
    fn lo_hi(x: u128) -> [f64; 2] {
        let mut v = Vec::new();
        put_u128(&mut v, x);
        [v[0], v[1]]
    }
    fn same(function: u32, args: &[f64], expected: &[f64]) {
        let mut out = vec![1.0];
        assert!(
            call(function, args, &mut out).is_ok(),
            "function {function}"
        );
        assert_eq!(bits(&out), bits(expected), "function {function}");
    }
    fn fails(function: u32, args: &[f64], status: i32, field: &str) {
        let mut out = vec![1.0];
        let Err(f) = call(function, args, &mut out) else {
            panic!("function {function} did not fail");
        };
        assert_eq!((f.status(), out.len()), (status, 0), "function {function}");
        if let Fault::Core(c) = f {
            let d = c.detail();
            let name: Vec<u8> = d
                .field
                .iter()
                .map(|b| b.to_ne_bytes()[0])
                .take_while(|b| *b != 0)
                .collect();
            assert_eq!(String::from_utf8_lossy(&name), field);
        }
    }

    #[test]
    fn names_count() {
        assert_eq!(FUNCTION_NAMES.len(), 37);
        assert_eq!(rm_cgt_wasm_function_count(), 37);
        assert_eq!(FUNCTION_NAMES[36].to_bytes(), b"wythoff_winning_move");
    }

    #[test]
    fn hackenbush_nim_nimfield_bits() {
        let blue = hackenbush::blue_red_string_value(&[true, false, true]).unwrap_or(Dyadic::ZERO);
        same(0, &[n(1), n(0), n(1)], &dy(blue));
        let tree = hackenbush::green_tree_value(&[0, 1]).unwrap_or(0);
        same(1, &[n(0), n(1)], &[u(tree)]);
        let graph = hackenbush::green_graph_value(&[(0, 1), (1, 2)]).unwrap_or(0);
        same(2, &[n(0), n(1), n(1), n(2)], &[u(graph)]);
        same(3, &[u(12345), u(6789)], &[u(nim::nim_product(12345, 6789))]);
        same(4, &[u(12345)], &[u(nim::nim_square(12345))]);
        same(5, &[u(77), u(1 << 60)], &[u(nim::nim_power(77, 1 << 60))]);
        same(6, &[u(77)], &[u(nim::nim_inverse(77).unwrap_or(0))]);
        same(7, &[u(12345)], &[u(nimfield::nim_sqrt(12345))]);
        same(8, &[u(12345)], &[u(nimfield::nim_trace(12345))]);
        same(9, &[u(2)], &[u(nimfield::nim_order(2).unwrap_or(0))]);
        same(
            10,
            &[u(2), u(3)],
            &[u(nimfield::nim_discrete_log(2, 3).unwrap_or(0))],
        );
        same(
            11,
            &[u(2)],
            &[f64::from(u8::from(nimfield::nim_is_primitive(2)))],
        );
        let (a, b) = (
            u128::MAX / 3,
            0x1234_5678_9abc_def0_0fed_cba9_8765_4321_u128,
        );
        let [(a0, a1), (b0, b1)] = [(lo_hi(a)[0], lo_hi(a)[1]), (lo_hi(b)[0], lo_hi(b)[1])];
        same(
            12,
            &[a0, a1, b0, b1],
            &lo_hi(nimfield::nim_product_128(a, b)),
        );
        same(13, &[a0, a1], &lo_hi(nimfield::nim_square_128(a)));
        same(
            14,
            &[a0, a1, lo_hi(5)[0], lo_hi(5)[1]],
            &lo_hi(nimfield::nim_power_128(a, 5)),
        );
        same(
            15,
            &[a0, a1],
            &lo_hi(nimfield::nim_inverse_128(a).unwrap_or(0)),
        );
    }

    #[test]
    fn positions_games_bits() {
        let heaps = [1_u64, 2, 4, 7];
        let h: Vec<f64> = heaps.iter().map(|x| u(*x)).collect();
        let mv = nimpos::nim_winning_move(&heaps);
        let mut want = vec![
            n(u32::from(mv.is_some())),
            n(u32::try_from(mv.map_or(0, |m| m.0)).unwrap_or(0)),
            u(mv.map_or(0, |m| m.1)),
        ];
        same(16, &h, &want);
        same(
            17,
            &h,
            &[f64::from(u8::from(nimpos::misere_nim_is_p_position(
                &heaps,
            )))],
        );
        let moore = nimpos::moore_nim_is_p_position(&heaps, 2).unwrap_or(false);
        same(
            18,
            &[&[n(2)][..], &h].concat(),
            &[f64::from(u8::from(moore))],
        );
        let stair = nimpos::staircase_nim_winning_move(&heaps);
        want = vec![
            n(u32::from(stair.is_some())),
            n(u32::try_from(stair.map_or(0, |m| m.0)).unwrap_or(0)),
            u(stair.map_or(0, |m| m.1)),
        ];
        same(19, &h, &want);
        same(20, &[u(10)], &[u(nimpos::lasker_nim_grundy(10))]);
        same(
            21,
            &h,
            &[f64::from(u8::from(nimpos::lasker_nim_is_p_position(
                &heaps,
            )))],
        );
        let code: Vec<f64> = "0.77".chars().map(|c| f64::from(u32::from(c))).collect();
        let mut vals = [0_u32; 20];
        assert!(octal::octal_grundy("0.77", &mut vals).is_ok());
        same(22, &[&[n(20)][..], &code].concat(), &vals.map(f64::from));
        assert!(octal::hex_grundy("0.77", &mut vals).is_ok());
        same(24, &[&[n(20)][..], &code].concat(), &vals.map(f64::from));
        let mut grundy = [0_u32; 20];
        assert!(subtraction::subtraction_grundy(&[1, 3], &mut grundy).is_ok());
        same(25, &[n(20), n(1), n(3)], &grundy.map(f64::from));
        let (s, p) = subtraction::subtraction_period(&[1, 3]).unwrap_or((0, 0));
        same(26, &[n(1), n(3)], &[num(s), num(p)]);
        let found = octal::octal_period("0.77", &mut vals).unwrap_or(None);
        let (s, p) = found.unwrap_or((0, 0));
        let mut o = Vec::new();
        assert!(call(23, &[&[n(20)][..], &code].concat(), &mut o).is_ok());
        assert_eq!(
            bits(&o[..3]),
            bits(&[n(u32::from(found.is_some())), num(s), num(p)])
        );
    }

    #[test]
    fn surreal_thermograph_wythoff_bits() {
        let x = Dyadic::new(-39, 3).unwrap_or(Dyadic::ZERO);
        let xd = dy(x);
        same(27, &xd, &[u(surreal::birthday(x))]);
        let three = Dyadic::from_int(3);
        let between = surreal::simplest_between(Some(x), Some(three)).unwrap_or(Dyadic::ZERO);
        same(
            28,
            &[&[n(1)][..], &xd, &[n(1)], &dy(three)].concat(),
            &dy(between),
        );
        let mut signs = [0_i8; 8];
        let len = surreal::sign_expansion(x, &mut signs).unwrap_or(0);
        same(
            29,
            &[&xd[..], &[n(8)]].concat(),
            &signs[..len]
                .iter()
                .map(|s| f64::from(*s))
                .collect::<Vec<_>>(),
        );
        let from = surreal::from_sign_expansion(&[1, -1, 1]).unwrap_or(Dyadic::ZERO);
        same(30, &[1.0, -1.0, 1.0], &dy(from));
        let (l, r) = surreal::canonical_options(x);
        let want = [
            &[n(1), n(1)][..],
            &dy(l.unwrap_or(Dyadic::ZERO)),
            &dy(r.unwrap_or(Dyadic::ZERO)),
        ]
        .concat();
        same(31, &xd, &want);
        let t = thermograph_of_number(x).unwrap_or_else(|_| unreachable_graph());
        let mut want = Vec::new();
        put_thermograph(&mut want, &t);
        same(32, &xd, &want);
        let (one, minus) = (Dyadic::ONE, Dyadic::from_int(-1));
        let game_args = [&[n(1), n(1), n(1), n(0)][..], &dy(one), &[n(0)], &dy(minus)].concat();
        let g = thermograph(
            &[thermograph_of_number(one).unwrap_or(t)],
            &[thermograph_of_number(minus).unwrap_or(t)],
        )
        .unwrap_or(t);
        let mut want = Vec::new();
        put_thermograph(&mut want, &g);
        same(33, &game_args, &want);
        let (a, b) = wythoff::wythoff_pair(5).unwrap_or((0, 0));
        same(34, &[u(5)], &[u(a), u(b)]);
        same(35, &[u(a), u(b)], &[1.0]);
        let found = wythoff::wythoff_winning_move(3, 9);
        let (a, b) = found.unwrap_or((0, 0));
        same(
            36,
            &[u(3), u(9)],
            &[f64::from(u8::from(found.is_some())), u(a), u(b)],
        );
    }

    fn unreachable_graph() -> Thermograph {
        thermograph_of_number(Dyadic::ZERO).unwrap_or_else(|_| unreachable_graph())
    }

    #[test]
    fn core_errors_give_c_codes() {
        fails(6, &[u(0)], 257, "a");
        fails(9, &[u(0)], 257, "a");
        fails(1, &[n(0), n(2)], 257, "parent");
        fails(18, &[n(0), u(1)], 769, "k");
        fails(34, &[u(u64::MAX)], 2, "");
        fails(27, &[u(1), n(63)], 257, "exp");
        fails(26, &[], 257, "set");
        fails(
            33,
            &[n(1), n(0), n(1), n(0), u(1), n(0), u(1), n(0)],
            257,
            "left",
        );
    }

    #[test]
    fn wrong_calls_give_100() {
        fails(3, &[u(1)], 100, "");
        fails(3, &[u(1), u(2), u(3)], 100, "");
        fails(37, &[], 100, "");
        fails(0, &[2.0], 100, "");
        fails(18, &[0.5], 100, "");
        let mut out = Vec::new();
        assert!(call(3, &vec![0.0; MAX_VALUES + 1], &mut out).is_err());
    }

    #[test]
    fn exports_keep_state() {
        let _ = rm_cgt_wasm_args(2);
        assert_eq!(rm_cgt_wasm_call(3), 0);
        assert_eq!(rm_cgt_wasm_result_len(), 1);
        assert_eq!(rm_cgt_wasm_args(1), rm_cgt_wasm_args(1));
        assert_eq!(rm_cgt_wasm_call(3), 100);
        assert_eq!(rm_cgt_wasm_result_len(), 0);
        assert_eq!(rm_cgt_wasm_call(99), 100);
        assert_eq!(rm_cgt_wasm_function_name(99), 0);
    }
}
