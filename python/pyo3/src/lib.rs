//! The Python module `pyrmathcgt._native_pyo3`: `ricemath-cgt` through pyo3.
//!
//! This part holds the exception classes. They have the names, bases, fields and status numbers
//! of the classes of `python/pyrmathcgt/_errors.py`, which the ctypes layer raises.

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_cgt::Error;

mod functions;
mod keep;

/// The module name, as the `__module__` of each class.
const MODULE: &str = "pyrmathcgt._native_pyo3";

/// The kind `invalid_input` of a status code.
const INVALID_INPUT: i32 = 1;
/// The kind `no_value` of a status code.
const NO_VALUE: i32 = 2;
/// The kind `null_pointer` of a status code.
const NULL_POINTER: i32 = 3;
/// The kind `panic` of a status code.
const PANIC: i32 = 4;
/// The kind `unknown_error` of a status code.
const UNKNOWN_ERROR: i32 = 5;

/// The number fields of an error. A Rust error sets none of them, so each is `None`.
const NUMBER_FIELDS: [&str; 5] = [
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
];

/// The name of the class of each kind of status code, as in `_CLASSES` of `_errors.py`.
fn class_name(kind: i32) -> &'static str {
    match kind {
        INVALID_INPUT => "InvalidInputError",
        NO_VALUE => "NoValueError",
        NULL_POINTER => "NullPointerError",
        PANIC => "PanicError",
        _ => "UnknownError",
    }
}

/// The name of the kind of a status code, as `rm_cgt_error_kind_name` of the C library.
fn kind_name(kind: i32) -> &'static str {
    match kind {
        0 => "ok",
        INVALID_INPUT => "invalid_input",
        NO_VALUE => "no_value",
        NULL_POINTER => "null_pointer",
        PANIC => "panic",
        UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// The status code, the argument name and the reason of a Rust error.
///
/// The status code is the one of the C library for a function with no named parameter list:
/// the kind only, with no position.
fn parts(e: &Error) -> (i32, &'static str, &'static str) {
    match e {
        Error::InvalidInput { name, reason } => (INVALID_INPUT, *name, *reason),
        Error::NoValue { reason } => (NO_VALUE, "", *reason),
        _ => (UNKNOWN_ERROR, "", ""),
    }
}

/// Makes a class `name` with the bases `bases`, as `type(name, bases, dict)` does.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let dict = PyDict::new(py);
    dict.set_item("__module__", MODULE)?;
    dict.set_item("__doc__", doc)?;
    py.get_type::<PyType>().call1((name, bases, dict))
}

/// The class of the kind of a status code, as `_CLASSES.get(kind, UnknownError)` in `_errors.py`.
#[pyfunction]
#[pyo3(pass_module)]
fn class_of_kind<'py>(module: &Bound<'py, PyModule>, kind: i32) -> PyResult<Bound<'py, PyAny>> {
    module.getattr(class_name(kind))
}

/// The exception of a Rust error, with the fields of `CgtError` in `_errors.py`.
fn to_exception(module: &Bound<'_, PyModule>, e: &Error) -> PyResult<PyErr> {
    from_core(module, e, &[])
}

/// The exception of a core error for a function with the C parameter names `params`.
///
/// The status code is that of the C library: an invalid input has the position of its argument.
pub(crate) fn from_core(
    module: &Bound<'_, PyModule>,
    e: &Error,
    params: &[&str],
) -> PyResult<PyErr> {
    let (kind, name, reason) = parts(e);
    exception(module, kind, name, name, reason, params)
}

/// The status code of the kind `kind` for the argument `argument` of the C parameters `params`.
///
/// A 128-bit argument is found by its first C half `<name>_lo`; without the argument, the kind.
fn status_of(kind: i32, argument: &str, params: &[&str]) -> i32 {
    params
        .iter()
        .position(|p| *p == argument || p.strip_suffix("_lo") == Some(argument))
        .and_then(|i| i32::try_from(i + 1).ok())
        .map_or(kind, |n| kind + 256 * n)
}

/// The exception of the kind `kind` for the argument `argument`, with the core `name` and `reason`.
pub(crate) fn exception(
    module: &Bound<'_, PyModule>,
    kind: i32,
    argument: &str,
    name: &str,
    reason: &str,
    params: &[&str],
) -> PyResult<PyErr> {
    let status = status_of(kind, argument, params);
    let kind_text = kind_name(kind);
    let class = class_of_kind(module, kind)?;
    let exception = class.call1((format!("{kind_text}: {name}: {reason}"),))?;
    exception.setattr("status", status)?;
    exception.setattr("kind", kind)?;
    exception.setattr("kind_name", kind_text)?;
    exception.setattr("name", name)?;
    exception.setattr("reason", reason)?;
    if status >= 256 {
        exception.setattr("position", (status >> 8) - 1)?;
    } else {
        exception.setattr("position", module.py().None())?;
    }
    for field in NUMBER_FIELDS {
        exception.setattr(field, module.py().None())?;
    }
    Ok(PyErr::from_value(exception))
}

/// Raises the exception of a fixed Rust error of the kind `kind` (1 or 2), for the tests.
///
/// The tests compare the class and the status number with those that the ctypes layer raises.
#[pyfunction]
#[pyo3(pass_module)]
fn raise_test_error(module: &Bound<'_, PyModule>, kind: i32) -> PyResult<()> {
    let e = if kind == INVALID_INPUT {
        Error::InvalidInput {
            name: "x",
            reason: "test error",
        }
    } else {
        Error::NoValue {
            reason: "test error",
        }
    };
    Err(to_exception(module, &e)?)
}

/// The module `pyrmathcgt._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let base = make_class(
        py,
        "CgtError",
        &PyTuple::new(py, [py.get_type::<PyException>()])?,
        "A failed call: the status code and the detail of that call.",
    )?;
    module.add("CgtError", &base)?;
    let classes = [
        (
            "InvalidInputError",
            Some(py.get_type::<PyValueError>()),
            "The input is not valid.",
        ),
        (
            "NoValueError",
            Some(py.get_type::<PyArithmeticError>()),
            "The result does not exist or does not fit.",
        ),
        ("NullPointerError", None, "A required pointer was null."),
        ("PanicError", None, "The library caught a panic."),
        ("UnknownError", None, "The status code has no known kind."),
    ];
    for (name, extra, doc) in classes {
        let bases = match extra {
            Some(other) => PyTuple::new(py, [base.clone(), other.into_any()])?,
            None => PyTuple::new(py, [base.clone()])?,
        };
        module.add(name, make_class(py, name, &bases, doc)?)?;
    }
    module.add_function(wrap_pyfunction!(class_of_kind, module)?)?;
    module.add_function(wrap_pyfunction!(raise_test_error, module)?)?;
    functions::register(module)
}
