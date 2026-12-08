//! The public functions of `pyrmathcgt`, grouped by the source module of `ricemath-cgt`.
//!
//! Each function has the name and the parameter names of the function of the ctypes layer
//! (`python/pyrmathcgt/_functions.py`). The input checks give the same error classes and messages
//! as that layer. A core error gives the status code that the C library gives: the parameter
//! list `PARAMS` of each function is the C parameter list, for the position of the argument.
//! Slice inputs go through the buffer protocol when the item type fits, else through iteration.
//! The pure computation runs with the GIL released (`Python::detach`).

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyInt, PyList, PySlice, PyString, PyTuple};
use ricemath_cgt::{
    Dyadic, Error, hackenbush, nim, nimfield, nimpos, octal, subtraction, surreal, thermograph,
    wythoff,
};

use crate::{INVALID_INPUT, exception, from_core};

/// The C parameter names of a function, in C order.
type Params = &'static [&'static str];

/// The text of the error of a bad `Dyadic` input, as in the ctypes layer.
const DYADIC_MESSAGE: &str = "expected a Dyadic with a signed 64-bit numerator";

/// The result of a core call, or its exception with the status code of the C library.
fn finish<T>(
    module: &Bound<'_, PyModule>,
    result: Result<T, Error>,
    params: Params,
) -> PyResult<T> {
    result.map_err(|e| from_core(module, &e, params).unwrap_or_else(|err| err))
}

/// An unsigned integer of the width of `T`, with the check and message of `_scalar`.
fn scalar<T: TryFrom<u128>>(value: &Bound<'_, PyAny>) -> PyResult<T> {
    let bits = 8 * size_of::<T>();
    let checked = value
        .cast::<PyInt>()
        .ok()
        .and_then(|int| int.extract::<u128>().ok())
        .and_then(|v| T::try_from(v).ok());
    checked.ok_or_else(|| match value.repr() {
        Ok(text) => PyValueError::new_err(format!(
            "expected an integer of {bits} bits without sign, got {text}"
        )),
        Err(err) => err,
    })
}

/// The items of a slice input: the buffer when its item type is `T`, else each item by `item`.
fn items<T: Element + Copy>(
    value: &Bound<'_, PyAny>,
    item: impl Fn(&Bound<'_, PyAny>) -> PyResult<T>,
) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(value) {
        return buffer.to_vec(value.py());
    }
    value.try_iter()?.map(|v| item(&v?)).collect()
}

/// The low bits of an integer item, as ctypes keeps them in an array of a small item type.
fn low_bits(item: &Bound<'_, PyAny>, mask: u32) -> PyResult<u32> {
    if item.cast::<PyInt>().is_err() {
        let name = item.get_type().name()?;
        return Err(PyTypeError::new_err(format!(
            "int expected instead of {name}"
        )));
    }
    item.call_method1("__and__", (mask,))?.extract()
}

/// An array of 64-bit heaps (`heaps` kind of the ctypes layer).
fn read_heaps(value: &Bound<'_, PyAny>) -> PyResult<Vec<u64>> {
    items(value, scalar::<u64>)
}

/// An array of 32-bit numbers (`u32s` kind of the ctypes layer).
fn read_u32s(value: &Bound<'_, PyAny>) -> PyResult<Vec<u32>> {
    items(value, scalar::<u32>)
}

/// An array of signed bytes (`signs` kind of the ctypes layer).
fn read_signs(value: &Bound<'_, PyAny>) -> PyResult<Vec<i8>> {
    let message = || PyValueError::new_err("expected signed bytes");
    items(value, |v| {
        v.cast::<PyInt>()
            .map_err(|_| message())?
            .extract::<i8>()
            .map_err(|_| message())
    })
}

/// An array of bytes (`bits` kind of the ctypes layer): each item keeps its low 8 bits.
fn bits(value: &Bound<'_, PyAny>) -> PyResult<Vec<u8>> {
    items(value, |v| {
        let byte = low_bits(v, 0xFF)?;
        Ok(u8::try_from(byte).unwrap_or(u8::MAX))
    })
}

/// The first values of an output list of 32-bit numbers (`out32` kind).
fn out32(value: &Bound<'_, PyAny>) -> PyResult<Vec<u32>> {
    value
        .try_iter()?
        .map(|v| low_bits(&v?, 0xFFFF_FFFF))
        .collect()
}

/// The first values of an output list of signed bytes (`out8` kind).
fn out8(value: &Bound<'_, PyAny>) -> PyResult<Vec<i8>> {
    value
        .try_iter()?
        .map(|v| {
            let byte = u8::try_from(low_bits(&v?, 0xFF)?).unwrap_or(u8::MAX);
            Ok(i8::from_ne_bytes([byte]))
        })
        .collect()
}

/// Writes `values` back into the output list, as `target[:] = values`.
fn write_back<T: for<'py> IntoPyObject<'py> + Copy>(
    target: &Bound<'_, PyAny>,
    values: &[T],
) -> PyResult<()> {
    let py = target.py();
    target.set_item(PySlice::full(py), PyList::new(py, values.iter().copied())?)
}

/// Text without a NUL character (`text` kind).
fn text(value: &Bound<'_, PyAny>) -> PyResult<String> {
    let message = || PyValueError::new_err("expected text without a NUL character");
    let text = value
        .cast::<PyString>()
        .map_err(|_| message())?
        .to_str()?
        .to_owned();
    if text.contains('\0') {
        return Err(message());
    }
    Ok(text)
}

/// The class `pyrmathcgt._dyadic.Dyadic`.
fn dyadic_class(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
    py.import("pyrmathcgt._dyadic")?.getattr("Dyadic")
}

/// The numerator and exponent of a `Dyadic` input, with the checks of the ctypes layer.
fn dyadic_parts(value: &Bound<'_, PyAny>) -> PyResult<(i64, u32)> {
    let message = || PyValueError::new_err(DYADIC_MESSAGE);
    if !value.is_instance(&dyadic_class(value.py())?)? {
        return Err(message());
    }
    let num = value
        .getattr("num")?
        .extract::<i64>()
        .map_err(|_| message())?;
    let exp = scalar::<u32>(&value.getattr("exp")?)?;
    Ok((num, exp))
}

/// The core dyadic of checked parts; an error has the position of the argument `argument`.
fn dyadic_of(
    module: &Bound<'_, PyModule>,
    (num, exp): (i64, u32),
    argument: &str,
    params: Params,
) -> PyResult<Dyadic> {
    Dyadic::new(num, exp).map_err(|e| {
        let (name, reason) = match e {
            Error::InvalidInput { name, reason } => (name, reason),
            Error::NoValue { reason } => ("", reason),
            _ => ("", ""),
        };
        exception(module, INVALID_INPUT, argument, name, reason, params).unwrap_or_else(|err| err)
    })
}

/// A Python `Dyadic` of a core dyadic.
fn dyadic_out(py: Python<'_>, x: Dyadic) -> PyResult<Bound<'_, PyAny>> {
    dyadic_class(py)?.call1((x.numerator(), x.exponent()))
}

/// A function of scalar inputs; each input is checked as an unsigned integer of its type.
macro_rules! scalar_fn {
    ($doc:literal, $name:ident($($p:ident: $t:ty),*) -> $out:ty, $params:expr, $body:expr) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(module: &Bound<'_, PyModule>, $($p: &Bound<'_, PyAny>),*) -> PyResult<$out> {
            $( let $p: $t = scalar(&$p)?; )*
            let result = module.py().detach(move || -> Result<$out, Error> { $body });
            finish(module, result, $params)
        }
    };
}

/// A function of one slice input of the kind `$kind` (a converter above).
macro_rules! slice_fn {
    ($doc:literal, $name:ident($p:ident: $kind:ident $(, $q:ident: $t:ty)*) -> $out:ty, $params:expr, $body:expr) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(module: &Bound<'_, PyModule>, $p: &Bound<'_, PyAny> $(, $q: &Bound<'_, PyAny>)*) -> PyResult<$out> {
            let $p = $kind(&$p)?;
            $( let $q: $t = scalar(&$q)?; )*
            let result = module.py().detach(|| -> Result<$out, Error> { let $p = $p.as_slice(); $body });
            finish(module, result, $params)
        }
    };
}

// Source module `nim`.
scalar_fn!(
    "The nim product of two nimbers.",
    nim_product(a: u64, b: u64) -> u64,
    &["a", "b", "out"],
    Ok(nim::nim_product(a, b))
);
scalar_fn!(
    "The nim square of a nimber.",
    nim_square(a: u64) -> u64,
    &["a", "out"],
    Ok(nim::nim_square(a))
);
scalar_fn!(
    "The nimber `a` to the power `e`.",
    nim_power(a: u64, e: u64) -> u64,
    &["a", "e", "out"],
    Ok(nim::nim_power(a, e))
);
scalar_fn!(
    "The nim inverse of a nonzero nimber.",
    nim_inverse(a: u64) -> u64,
    &["a", "out"],
    nim::nim_inverse(a)
);

// Source module `nimfield`.
scalar_fn!(
    "The nim square root.",
    nim_sqrt(a: u64) -> u64,
    &["a", "out"],
    Ok(nimfield::nim_sqrt(a))
);
scalar_fn!(
    "The trace of a nimber over the field of 2.",
    nim_trace(a: u64) -> u64,
    &["a", "out"],
    Ok(nimfield::nim_trace(a))
);
scalar_fn!(
    "The multiplicative order of a nonzero nimber.",
    nim_order(a: u64) -> u64,
    &["a", "out"],
    nimfield::nim_order(a)
);
scalar_fn!(
    "The discrete logarithm.",
    nim_discrete_log(base: u64, a: u64) -> u64,
    &["base", "a", "out"],
    nimfield::nim_discrete_log(base, a)
);
scalar_fn!(
    "Whether the nimber generates the group.",
    nim_is_primitive(a: u64) -> bool,
    &["a", "out"],
    Ok(nimfield::nim_is_primitive(a))
);
scalar_fn!(
    "The 128-bit nim product.",
    nim_product_128(a: u128, b: u128) -> u128,
    &["a_lo", "a_hi", "b_lo", "b_hi", "out"],
    Ok(nimfield::nim_product_128(a, b))
);
scalar_fn!(
    "The 128-bit nim square.",
    nim_square_128(a: u128) -> u128,
    &["a_lo", "a_hi", "out"],
    Ok(nimfield::nim_square_128(a))
);
scalar_fn!(
    "The 128-bit nim power.",
    nim_power_128(a: u128, e: u128) -> u128,
    &["a_lo", "a_hi", "e_lo", "e_hi", "out"],
    Ok(nimfield::nim_power_128(a, e))
);
scalar_fn!(
    "The 128-bit nim inverse.",
    nim_inverse_128(a: u128) -> u128,
    &["a_lo", "a_hi", "out"],
    nimfield::nim_inverse_128(a)
);

// Source module `wythoff`.
scalar_fn!(
    "Wythoff P-position at index k.",
    wythoff_pair(k: u64) -> Option<(u64, u64)>,
    &["k", "out"],
    Ok(Some(wythoff::wythoff_pair(k)?))
);
scalar_fn!(
    "Wythoff P-position.",
    is_wythoff_p_position(a: u64, b: u64) -> bool,
    &["a", "b", "out"],
    Ok(wythoff::is_wythoff_p_position(a, b))
);
scalar_fn!(
    "Winning destination.",
    wythoff_winning_move(a: u64, b: u64) -> Option<(u64, u64)>,
    &["a", "b", "out"],
    Ok(wythoff::wythoff_winning_move(a, b))
);

// Source module `nimpos`.
slice_fn!(
    "Winning heap and size.",
    nim_winning_move(heaps: read_heaps) -> Option<(usize, u64)>,
    &["heaps", "heaps_len", "out"],
    Ok(nimpos::nim_winning_move(heaps))
);
slice_fn!(
    "Misere P-position.",
    misere_nim_is_p_position(heaps: read_heaps) -> bool,
    &["heaps", "heaps_len", "out"],
    Ok(nimpos::misere_nim_is_p_position(heaps))
);
slice_fn!(
    "Moore P-position.",
    moore_nim_is_p_position(heaps: read_heaps, k: u32) -> bool,
    &["heaps", "heaps_len", "k", "out"],
    nimpos::moore_nim_is_p_position(heaps, k)
);
slice_fn!(
    "Step and coins moved.",
    staircase_nim_winning_move(coins: read_heaps) -> Option<(usize, u64)>,
    &["coins", "coins_len", "out"],
    Ok(nimpos::staircase_nim_winning_move(coins))
);
scalar_fn!(
    "Saturating heap Grundy value.",
    lasker_nim_grundy(n: u64) -> u64,
    &["n", "out"],
    Ok(nimpos::lasker_nim_grundy(n))
);
slice_fn!(
    "Lasker P-position.",
    lasker_nim_is_p_position(heaps: read_heaps) -> bool,
    &["heaps", "heaps_len", "out"],
    Ok(nimpos::lasker_nim_is_p_position(heaps))
);

// Source module `hackenbush`.
slice_fn!(
    "The nimber of a Green Hackenbush tree.",
    green_tree_value(parent: read_u32s) -> u64,
    &["parent", "parent_len", "out"],
    hackenbush::green_tree_value(parent)
);
slice_fn!(
    "The nimber of a Green graph (flat pairs).",
    green_graph_value(edges: read_u32s) -> u64,
    &["edges", "edges_len", "out"],
    green_graph_from_flat(edges)
);

/// The C parameter names of `blue_red_string_value`.
const BLUE_PARAMS: Params = &["blue", "blue_len", "out"];

/// The value of a Blue-Red string.
#[pyfunction]
#[pyo3(pass_module)]
fn blue_red_string_value<'py>(
    module: &Bound<'py, PyModule>,
    blue: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let bytes = bits(blue)?;
    if bytes.iter().any(|b| *b > 1) {
        return Err(exception(
            module,
            INVALID_INPUT,
            "blue",
            "blue",
            "each byte must be 0 or 1",
            BLUE_PARAMS,
        )?);
    }
    let flags: Vec<bool> = bytes.iter().map(|b| *b == 1).collect();
    let result = module
        .py()
        .detach(|| hackenbush::blue_red_string_value(&flags));
    dyadic_out(module.py(), finish(module, result, BLUE_PARAMS)?)
}

/// The graph value of flat endpoint pairs, with the checks of the C library.
fn green_graph_from_flat(edges: &[u32]) -> Result<u64, Error> {
    if edges.len() > 512 || edges.len() % 2 != 0 {
        return Err(Error::InvalidInput {
            name: "edges",
            reason: "at most 256 pairs of vertex labels at most 256",
        });
    }
    let pairs: Vec<(u32, u32)> = edges
        .chunks_exact(2)
        .filter_map(|pair| match pair {
            [u, v] => Some((*u, *v)),
            _ => None,
        })
        .collect();
    hackenbush::green_graph_value(&pairs)
}

// Source module `octal`.

/// The Grundy values of an octal game, written into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn octal_grundy(
    module: &Bound<'_, PyModule>,
    code: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let code = text(code)?;
    let mut values = out32(out)?;
    let result = module
        .py()
        .detach(|| octal::octal_grundy(&code, &mut values));
    finish(module, result, &["code", "out", "out_len"])?;
    write_back(out, &values)
}

/// The Grundy values of an octal game in `out`, and its period when one is found.
#[pyfunction]
#[pyo3(pass_module)]
fn octal_period(
    module: &Bound<'_, PyModule>,
    code: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Option<(usize, usize)>> {
    let code = text(code)?;
    let mut values = out32(out)?;
    let result = module
        .py()
        .detach(|| octal::octal_period(&code, &mut values));
    let period = finish(module, result, &["code", "out", "out_len", "period"])?;
    write_back(out, &values)?;
    Ok(period)
}

/// The Grundy values of a hexadecimal game, written into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn hex_grundy(
    module: &Bound<'_, PyModule>,
    code: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let code = text(code)?;
    let mut values = out32(out)?;
    let result = module.py().detach(|| octal::hex_grundy(&code, &mut values));
    finish(module, result, &["code", "out", "out_len"])?;
    write_back(out, &values)
}

// Source module `subtraction`.

/// The Grundy values of a subtraction game, written into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn subtraction_grundy(
    module: &Bound<'_, PyModule>,
    set_: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let set = read_u32s(set_)?;
    let mut values = out32(out)?;
    let result = module
        .py()
        .detach(|| subtraction::subtraction_grundy(&set, &mut values));
    finish(module, result, &["set", "set_len", "out", "out_len"])?;
    write_back(out, &values)
}

slice_fn!(
    "Preperiod and period.",
    subtraction_period(set_: read_u32s) -> Option<(usize, usize)>,
    &["set", "set_len", "out"],
    Ok(Some(subtraction::subtraction_period(set_)?))
);

// Source module `surreal`.

/// The birthday of a finite surreal.
#[pyfunction]
#[pyo3(pass_module)]
fn birthday(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<u64> {
    const PARAMS: Params = &["x", "out"];
    let x = dyadic_of(module, dyadic_parts(x)?, "x", PARAMS)?;
    finish(module, Ok(surreal::birthday(x)), PARAMS)
}

/// The simplest number between two bounds; `None` is no bound.
#[pyfunction]
#[pyo3(pass_module)]
fn simplest_between<'py>(
    module: &Bound<'py, PyModule>,
    lo: &Bound<'py, PyAny>,
    hi: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    const PARAMS: Params = &["has_lo", "lo", "has_hi", "hi", "out"];
    let parts = |v: &Bound<'py, PyAny>| -> PyResult<Option<(i64, u32)>> {
        if v.is_none() {
            Ok(None)
        } else {
            dyadic_parts(v).map(Some)
        }
    };
    let (lo, hi) = (parts(lo)?, parts(hi)?);
    let lo = lo.map(|p| dyadic_of(module, p, "lo", PARAMS)).transpose()?;
    let hi = hi.map(|p| dyadic_of(module, p, "hi", PARAMS)).transpose()?;
    let result = module.py().detach(|| surreal::simplest_between(lo, hi));
    dyadic_out(module.py(), finish(module, result, PARAMS)?)
}

/// The sign expansion of `x`, written into `out`; returns its length.
#[pyfunction]
#[pyo3(pass_module)]
fn sign_expansion(
    module: &Bound<'_, PyModule>,
    x: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    const PARAMS: Params = &["x", "out", "out_len", "len"];
    let parts = dyadic_parts(x)?;
    let mut values = out8(out)?;
    let x = dyadic_of(module, parts, "x", PARAMS)?;
    let result = module
        .py()
        .detach(|| surreal::sign_expansion(x, &mut values));
    let length = finish(module, result, PARAMS)?;
    write_back(out, &values)?;
    Ok(length)
}

/// The value of a sign expansion.
#[pyfunction]
#[pyo3(pass_module)]
fn from_sign_expansion<'py>(
    module: &Bound<'py, PyModule>,
    signs: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let values = read_signs(signs)?;
    let result = module.py().detach(|| surreal::from_sign_expansion(&values));
    dyadic_out(
        module.py(),
        finish(module, result, &["signs", "signs_len", "out"])?,
    )
}

/// The canonical left and right options; `None` for no option.
#[pyfunction]
#[pyo3(pass_module)]
fn canonical_options<'py>(
    module: &Bound<'py, PyModule>,
    x: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let py = module.py();
    let x = dyadic_of(module, dyadic_parts(x)?, "x", &["x", "out"])?;
    let (left, right) = surreal::canonical_options(x);
    let side = |d: Option<Dyadic>| -> PyResult<Bound<'py, PyAny>> {
        d.map_or_else(|| Ok(py.None().into_bound(py)), |d| dyadic_out(py, d))
    };
    PyTuple::new(py, [side(left)?, side(right)?])
}

// Source module `thermograph`.

/// Mast, temperature, walls.
#[pyfunction]
#[pyo3(pass_module)]
fn thermograph_of_number<'py>(
    module: &Bound<'py, PyModule>,
    x: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    const PARAMS: Params = &["x", "out"];
    let py = module.py();
    let x = dyadic_of(module, dyadic_parts(x)?, "x", PARAMS)?;
    let graph = finish(module, thermograph::thermograph_of_number(x), PARAMS)?;
    let wall = |points: &[[Dyadic; 2]]| -> PyResult<Bound<'py, PyTuple>> {
        let mut out = Vec::new();
        for [t, v] in points {
            out.push(PyTuple::new(
                py,
                [dyadic_out(py, *t)?, dyadic_out(py, *v)?],
            )?);
        }
        PyTuple::new(py, out)
    };
    PyTuple::new(
        py,
        [
            dyadic_out(py, graph.mast())?,
            dyadic_out(py, graph.temperature())?,
            wall(graph.left_wall())?.into_any(),
            wall(graph.right_wall())?.into_any(),
        ],
    )
}

/// Adds every public function to the module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(nim_product, module)?)?;
    module.add_function(wrap_pyfunction!(nim_square, module)?)?;
    module.add_function(wrap_pyfunction!(nim_power, module)?)?;
    module.add_function(wrap_pyfunction!(nim_inverse, module)?)?;
    module.add_function(wrap_pyfunction!(nim_sqrt, module)?)?;
    module.add_function(wrap_pyfunction!(nim_trace, module)?)?;
    module.add_function(wrap_pyfunction!(nim_order, module)?)?;
    module.add_function(wrap_pyfunction!(nim_discrete_log, module)?)?;
    module.add_function(wrap_pyfunction!(nim_is_primitive, module)?)?;
    module.add_function(wrap_pyfunction!(nim_product_128, module)?)?;
    module.add_function(wrap_pyfunction!(nim_square_128, module)?)?;
    module.add_function(wrap_pyfunction!(nim_power_128, module)?)?;
    module.add_function(wrap_pyfunction!(nim_inverse_128, module)?)?;
    module.add_function(wrap_pyfunction!(blue_red_string_value, module)?)?;
    module.add_function(wrap_pyfunction!(green_tree_value, module)?)?;
    module.add_function(wrap_pyfunction!(green_graph_value, module)?)?;
    module.add_function(wrap_pyfunction!(nim_winning_move, module)?)?;
    module.add_function(wrap_pyfunction!(misere_nim_is_p_position, module)?)?;
    module.add_function(wrap_pyfunction!(moore_nim_is_p_position, module)?)?;
    module.add_function(wrap_pyfunction!(staircase_nim_winning_move, module)?)?;
    module.add_function(wrap_pyfunction!(lasker_nim_grundy, module)?)?;
    module.add_function(wrap_pyfunction!(lasker_nim_is_p_position, module)?)?;
    module.add_function(wrap_pyfunction!(octal_grundy, module)?)?;
    module.add_function(wrap_pyfunction!(octal_period, module)?)?;
    module.add_function(wrap_pyfunction!(hex_grundy, module)?)?;
    module.add_function(wrap_pyfunction!(subtraction_grundy, module)?)?;
    module.add_function(wrap_pyfunction!(subtraction_period, module)?)?;
    module.add_function(wrap_pyfunction!(birthday, module)?)?;
    module.add_function(wrap_pyfunction!(simplest_between, module)?)?;
    module.add_function(wrap_pyfunction!(sign_expansion, module)?)?;
    module.add_function(wrap_pyfunction!(from_sign_expansion, module)?)?;
    module.add_function(wrap_pyfunction!(canonical_options, module)?)?;
    module.add_function(wrap_pyfunction!(thermograph_of_number, module)?)?;
    module.add_function(wrap_pyfunction!(wythoff_pair, module)?)?;
    module.add_function(wrap_pyfunction!(is_wythoff_p_position, module)?)?;
    module.add_function(wrap_pyfunction!(wythoff_winning_move, module)?)?;
    Ok(())
}
