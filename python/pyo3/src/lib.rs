// Copyright (c) 2026 Kevin J. Rice
//! The compiled module `pyrmpauli._native_pyo3`: part (a), the exception classes.
//!
//! The classes have the names, bases, class fields and instance fields of
//! `python/pyrmpauli/_errors.py`. A core [`Error`] maps to the status code that the C library
//! gives for it (kind plus 256 times the one-based position of the named input) and to the
//! class that the ctypes layer raises for that status.

#![forbid(unsafe_code)]

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use ricemath_pauli::Error;

/// The full name of this module.
const MODULE: &str = "pyrmpauli._native_pyo3";
/// The smallest status that carries a position (as `MIN_POSITIONED` of `_errors.py`).
const MIN_POSITIONED: i32 = 256;
/// The status kind of a null pointer (as the C library).
const NULL_POINTER: i32 = 6;

/// Class name, kind, base (`None`: only `PauliError`) and docstring of each subclass.
const CLASSES: [(&str, i32, Option<&str>, &str); 8] = [
    (
        "InvalidInputError",
        1,
        Some("ValueError"),
        "Kind 1: invalid input.",
    ),
    (
        "SizeMismatchError",
        2,
        Some("ValueError"),
        "Kind 2: size mismatch.",
    ),
    (
        "NotSymplecticError",
        3,
        Some("ArithmeticError"),
        "Kind 3: the tableau is not symplectic.",
    ),
    ("ParseError", 4, Some("ValueError"), "Kind 4: parse error."),
    (
        "BufferTooSmallError",
        5,
        Some("ValueError"),
        "Kind 5: buffer too small.",
    ),
    (
        "NullPointerError",
        NULL_POINTER,
        Some("ValueError"),
        "Kind 6: null pointer.",
    ),
    ("PanicError", 7, None, "Kind 7: the library caught a panic."),
    ("UnknownError", 8, None, "Kind 8: unknown error."),
];

/// The input names of the crate that the test hook `_raise_core` accepts.
const NAMES: [&str; 8] = ["n", "q", "x", "z", "bits", "signs", "gate", "rng"];

/// The kind name of a status, as `rm_pauli_error_kind_name` of the C library.
fn kind_name(status: i32) -> &'static str {
    match status & 255 {
        0 => "ok",
        1 => "invalid_input",
        2 => "size_mismatch",
        3 => "not_symplectic",
        4 => "parse",
        5 => "buffer_too_small",
        6 => "null_pointer",
        7 => "panic",
        8 => "unknown_error",
        _ => "unknown",
    }
}

/// The class name for the kind of `status`; `PauliError` for a kind without a subclass.
fn class_name(status: i32) -> &'static str {
    CLASSES
        .iter()
        .find(|c| c.1 == status & 255)
        .map_or("PauliError", |c| c.0)
}

/// The detail of one error: the C detail fields without the reserved float fields.
#[derive(Debug, Default)]
struct Detail<'a> {
    /// Name of the input at fault.
    field: &'a str,
    /// Reason text.
    reason: &'a str,
    /// The size or value that the function needs.
    expected: Option<u64>,
    /// The size or value that the caller gave.
    found: Option<u64>,
    /// A position, such as the byte position of a parse error.
    index: Option<u64>,
}

/// Make the exception of `status` and `detail`, with the fields that `_errors.py` sets.
fn make_error(py: Python<'_>, status: i32, detail: &Detail<'_>) -> PyResult<PyErr> {
    let cls = py.import(MODULE)?.getattr(class_name(status))?;
    let kind_name = kind_name(status);
    let message = format!("{kind_name}: {}: {}", detail.field, detail.reason);
    let err = cls.call1((message,))?;
    err.setattr("status", status)?;
    err.setattr("kind", status & 255)?;
    err.setattr("kind_name", kind_name)?;
    err.setattr("name", detail.field)?;
    err.setattr("reason", detail.reason)?;
    let position = (status >= MIN_POSITIONED).then_some((status >> 8) - 1);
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

/// Turn a `usize` into the `u64` of a detail field.
fn num(v: usize) -> Option<u64> {
    u64::try_from(v).ok()
}

/// The exception for a core error of a call whose named inputs are `inputs`, in order.
///
/// The status, the class and the fields are those that the C library and the ctypes layer
/// give for the same error.
fn core_error(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let mut d = Detail::default();
    let status = match e {
        Error::InvalidInput { name, reason } => {
            d.field = name;
            d.reason = reason;
            1 + position(name, inputs)
        }
        Error::SizeMismatch {
            name,
            expected,
            found,
        } => {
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
    let detail = Detail {
        field,
        reason,
        expected,
        found,
        index,
    };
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
        return Err(PyValueError::new_err(format!(
            "unknown input name {name:?}"
        )));
    };
    let e = match kind {
        1 => Error::InvalidInput {
            name,
            reason: REASON,
        },
        2 => Error::SizeMismatch {
            name,
            expected,
            found,
        },
        3 => Error::NotSymplectic,
        4 => Error::Parse {
            position: found,
            reason: REASON,
        },
        5 => Error::BufferTooSmall {
            needed: expected,
            found,
        },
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
    py.import("builtins")?
        .getattr("type")?
        .call1((name, bases, dict))
}

/// The module `pyrmpauli._native_pyo3`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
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
            Some("ValueError") => bases.push(py.get_type::<PyValueError>().into_any()),
            Some(_) => bases.push(py.get_type::<PyArithmeticError>().into_any()),
            None => {}
        }
        let cls = new_class(py, name, &bases, doc)?;
        kinds.set_item(kind, &cls)?;
        m.add(name, cls)?;
    }
    m.add("KINDS", kinds)?;
    m.add("MIN_POSITIONED", MIN_POSITIONED)?;
    m.add_function(wrap_pyfunction!(check_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core, m)?)?;
    Ok(())
}
