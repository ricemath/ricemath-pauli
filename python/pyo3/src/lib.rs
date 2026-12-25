// Copyright (c) 2026 Kevin J. Rice
//! The compiled module `pyrmathpauli._native_pyo3`: the public functions, grouped by the source
//! module of the core crate (`pauli`, `tableau`, `gates` for `single` and `two`, `compose`),
//! and the exception classes of
//! `python/pyrmathpauli/_errors.py`. A core [`Error`] maps to the C status (kind plus 256 times
//! the one-based position of the named input) and to the class the ctypes layer raises.

#![forbid(unsafe_code)]

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use ricemath_pauli::Error;

mod compose;
mod convert;
mod gates;
mod keep;
mod pauli;
mod tableau;

/// The full name of this module.
const MODULE: &str = "pyrmathpauli._native_pyo3";
/// The smallest status that carries a position (as `MIN_POSITIONED` of `_errors.py`).
const MIN_POSITIONED: i32 = 256;
/// Class name, kind, extra base (`V`: value error, `A`: arithmetic error, `-`: none) and docstring.
const CLASSES: [(&str, i32, char, &str); 8] = [
    ("InvalidInputError", 1, 'V', "Kind 1: invalid input."),
    ("SizeMismatchError", 2, 'V', "Kind 2: size mismatch."),
    ("NotSymplecticError", 3, 'A', "Kind 3: the tableau is not symplectic."),
    ("ParseError", 4, 'V', "Kind 4: parse error."),
    ("BufferTooSmallError", 5, 'V', "Kind 5: buffer too small."),
    ("NullPointerError", 6, 'V', "Kind 6: null pointer."),
    ("PanicError", 7, '-', "Kind 7: the library caught a panic."),
    ("UnknownError", 8, '-', "Kind 8: unknown error."),
];

/// The input names of the crate that the test hook `_raise_core` accepts.
const NAMES: [&str; 8] = ["n", "q", "x", "z", "bits", "signs", "gate", "rng"];

/// The kind names of the C library (`rm_pauli_error_kind_name`), by kind.
const KIND_NAMES: [&str; 9] = [
    "ok",
    "invalid_input",
    "size_mismatch",
    "not_symplectic",
    "parse",
    "buffer_too_small",
    "null_pointer",
    "panic",
    "unknown_error",
];

/// The kind name of a status, as `rm_pauli_error_kind_name` of the C library.
fn kind_name(status: i32) -> &'static str {
    usize::try_from(status & 255).ok().and_then(|k| KIND_NAMES.get(k)).map_or("unknown", |s| s)
}

/// The class name for the kind of `status`; `PauliError` for a kind without a subclass.
fn class_name(status: i32) -> &'static str {
    CLASSES.iter().find(|c| c.1 == status & 255).map_or("PauliError", |c| c.0)
}

/// The detail of one error: the C detail fields without the reserved float fields.
#[derive(Debug, Default)]
struct Detail<'a> {
    field: &'a str,
    reason: &'a str,
    expected: Option<u64>,
    found: Option<u64>,
    index: Option<u64>,
}

/// Make the exception of `status` and `detail`, with the fields that `_errors.py` sets.
fn make_error(py: Python<'_>, status: i32, detail: &Detail<'_>) -> PyResult<PyErr> {
    let cls = py.import(MODULE)?.getattr(class_name(status))?;
    let kind_name = kind_name(status);
    let message = format!("{kind_name}: {}: {}", detail.field, detail.reason);
    let err = cls.call1((message,))?;
    let position = (status >= MIN_POSITIONED).then_some((status >> 8) - 1);
    err.setattr("status", status)?;
    err.setattr("kind", status & 255)?;
    err.setattr("kind_name", kind_name)?;
    err.setattr("name", detail.field)?;
    err.setattr("reason", detail.reason)?;
    err.setattr("position", position)?;
    err.setattr("expected", detail.expected)?;
    err.setattr("found", detail.found)?;
    err.setattr("index", detail.index)?;
    err.setattr("expected_value", None::<f64>)?;
    err.setattr("found_value", None::<f64>)?;
    Ok(PyErr::from_value(err))
}

/// The one-based position of `name` in `inputs` times 256, or 0 (as the C library).
fn position(name: &str, inputs: &[&str]) -> i32 {
    inputs
        .iter()
        .position(|s| *s == name)
        .and_then(|k| i32::try_from(k + 1).ok())
        .and_then(|k| k.checked_mul(256))
        .unwrap_or(0)
}

/// The `u64` of a detail field.
fn num(v: usize) -> Option<u64> {
    u64::try_from(v).ok()
}

/// The exception for a core error of a call whose named inputs are `inputs`, in order.
fn core_error(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let mut d = Detail::default();
    let status = match e {
        Error::InvalidInput { name, reason } => {
            d.field = name;
            d.reason = reason;
            1 + position(name, inputs)
        }
        Error::SizeMismatch { name, expected, found } => {
            d.field = name;
            d.expected = num(*expected);
            d.found = num(*found);
            2 + position(name, inputs)
        }
        Error::NotSymplectic => 3,
        Error::Parse { position, reason } => {
            d.index = num(*position);
            d.reason = reason;
            4
        }
        Error::BufferTooSmall { needed, found } => {
            d.expected = num(*needed);
            d.found = num(*found);
            5
        }
        _ => 8,
    };
    make_error(py, status, &d).unwrap_or_else(|err| err)
}

/// Raise the class of the kind of `status` unless it is 0 (as `check` of `_errors.py`).
#[pyfunction]
#[pyo3(signature = (status, field = "", reason = "", expected = None, found = None, index = None))]
#[pyo3(name = "_check")]
fn check_status(
    py: Python<'_>,
    status: i32,
    field: &str,
    reason: &str,
    expected: Option<u64>,
    found: Option<u64>,
    index: Option<u64>,
) -> PyResult<()> {
    if status == 0 {
        return Ok(());
    }
    let detail = Detail { field, reason, expected, found, index };
    Err(make_error(py, status, &detail)?)
}

/// Test hook: raise the exception of the core error of `kind` (1 to 5).
///
/// `name` must be one of the crate input names; the reason is fixed.
#[pyfunction]
#[pyo3(signature = (kind, name, expected, found, inputs))]
#[pyo3(name = "_raise_core")]
fn raise_core(
    py: Python<'_>,
    kind: u8,
    name: &str,
    expected: usize,
    found: usize,
    inputs: &Bound<'_, PyAny>,
) -> PyResult<()> {
    const REASON: &str = "the value is out of range";
    let Some(name) = NAMES.iter().copied().find(|n| *n == name) else {
        return Err(PyValueError::new_err(format!("unknown input name {name:?}")));
    };
    let e = match kind {
        1 => Error::InvalidInput { name, reason: REASON },
        2 => Error::SizeMismatch { name, expected, found },
        3 => Error::NotSymplectic,
        4 => Error::Parse { position: found, reason: REASON },
        5 => Error::BufferTooSmall { needed: expected, found },
        _ => return Err(PyValueError::new_err(format!("unknown kind {kind}"))),
    };
    let owned: Vec<String> = inputs.extract()?;
    let inputs: Vec<&str> = owned.iter().map(String::as_str).collect();
    Err(core_error(py, &e, &inputs))
}

/// Make the class `name` with `bases` and the class attributes `__doc__` and `__module__`.
fn new_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &[Bound<'py, PyAny>],
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let dict = PyDict::new(py);
    dict.set_item("__doc__", doc)?;
    dict.set_item("__module__", MODULE)?;
    let bases = PyTuple::new(py, bases)?;
    py.import("builtins")?.getattr("type")?.call1((name, bases, dict))
}

/// The module `pyrmathpauli._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(feature = "free-threaded", pymodule(name = "_native_pyo3", gil_used = false))]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let base = new_class(
        py,
        "PauliError",
        &[py.get_type::<PyException>().into_any()],
        "Base class: status, kind, names, position and the numbers the C detail marks.",
    )?;
    base.setattr("kind", 0)?;
    m.add("PauliError", &base)?;
    let kinds = PyDict::new(py);
    for (name, kind, extra, doc) in CLASSES {
        let mut bases = vec![base.clone()];
        match extra {
            'V' => bases.push(py.get_type::<PyValueError>().into_any()),
            'A' => bases.push(py.get_type::<PyArithmeticError>().into_any()),
            _ => {}
        }
        let cls = new_class(py, name, &bases, doc)?;
        kinds.set_item(kind, &cls)?;
        m.add(name, cls)?;
    }
    m.add("KINDS", kinds)?;
    m.add("MIN_POSITIONED", MIN_POSITIONED)?;
    m.add_function(wrap_pyfunction!(check_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core, m)?)?;
    pauli::add(m)?;
    tableau::add(m)?;
    gates::add(m)?;
    compose::add(m)?;
    Ok(())
}
