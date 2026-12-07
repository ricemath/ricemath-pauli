// Copyright (c) 2026 Kevin J. Rice
//! Functions of the source modules `single` (one-qubit gates) and `two` (two-qubit gates).
//! Each one returns a changed copy of the tableau `t`.

use pyo3::prelude::*;
use ricemath_pauli::{Error, Tableau};

use crate::convert::{int_usize, tableau_arg, tableau_value};
use crate::core_error;

/// Apply `f` to a copy of `t` at qubit `q`, without the GIL.
fn one(
    py: Python<'_>,
    t: &Bound<'_, PyAny>,
    q: &Bound<'_, PyAny>,
    f: impl FnOnce(&mut Tableau<&mut [u64]>, usize) -> Result<(), Error> + Send,
) -> PyResult<Py<PyAny>> {
    let inputs = ["t", "q"];
    let mut tab = tableau_arg(t, "t", &inputs)?;
    let q = int_usize(q)?;
    let r = py.detach(|| f(&mut tab.view_mut()?, q));
    r.map_err(|e| core_error(py, &e, &inputs))?;
    tableau_value(py, tab)
}

/// The two-qubit gates of the source module `two`.
#[derive(Debug, Clone, Copy)]
enum Two {
    /// CX (control, target).
    Cx,
    /// CZ.
    Cz,
    /// SWAP.
    Swap,
}

/// Apply the gate `kind` to a copy of `t` at qubits `a` and `b`, without the GIL.
fn two(
    py: Python<'_>,
    t: &Bound<'_, PyAny>,
    ab: (&Bound<'_, PyAny>, &Bound<'_, PyAny>),
    names: [&str; 3],
    kind: Two,
) -> PyResult<Py<PyAny>> {
    let mut tab = tableau_arg(t, "t", &names)?;
    let (a, b) = (int_usize(ab.0)?, int_usize(ab.1)?);
    let r = py.detach(|| {
        let mut v = tab.view_mut()?;
        match kind {
            Two::Cx => ricemath_pauli::apply_cx(&mut v, a, b),
            Two::Cz => ricemath_pauli::apply_cz(&mut v, a, b),
            Two::Swap => ricemath_pauli::apply_swap(&mut v, a, b),
        }
    });
    r.map_err(|e| core_error(py, &e, &names))?;
    tableau_value(py, tab)
}

/// Define a one-qubit gate function `$name(t, q)` over the core function of the same name.
macro_rules! gate1 {
    ($($name:ident),+) => {$(
        #[doc = concat!("Return `t` after `", stringify!($name), "` at qubit `q`.")]
        #[pyfunction]
        #[pyo3(signature = (t, q))]
        fn $name(py: Python<'_>, t: &Bound<'_, PyAny>, q: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
            one(py, t, q, |t, q| ricemath_pauli::single::$name(t, q))
        }
    )+};
}

gate1!(apply_h, apply_s, apply_s_dag, apply_x, apply_y, apply_z);
gate1!(apply_sqrt_x, apply_sqrt_x_dag, apply_sqrt_y, apply_sqrt_y_dag);

/// Return `t` after CX with `control` and `target`.
#[pyfunction]
#[pyo3(signature = (t, control, target))]
fn apply_cx(
    py: Python<'_>,
    t: &Bound<'_, PyAny>,
    control: &Bound<'_, PyAny>,
    target: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    two(py, t, (control, target), ["t", "control", "target"], Two::Cx)
}

/// Return `t` after CZ on qubits `a` and `b`.
#[pyfunction]
#[pyo3(signature = (t, a, b))]
fn apply_cz(
    py: Python<'_>,
    t: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    two(py, t, (a, b), ["t", "a", "b"], Two::Cz)
}

/// Return `t` after SWAP of qubits `a` and `b`.
#[pyfunction]
#[pyo3(signature = (t, a, b))]
fn apply_swap(
    py: Python<'_>,
    t: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    two(py, t, (a, b), ["t", "a", "b"], Two::Swap)
}

/// Add the functions of these source modules to `m`.
pub(crate) fn add(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(apply_h, m)?)?;
    m.add_function(wrap_pyfunction!(apply_s, m)?)?;
    m.add_function(wrap_pyfunction!(apply_s_dag, m)?)?;
    m.add_function(wrap_pyfunction!(apply_x, m)?)?;
    m.add_function(wrap_pyfunction!(apply_y, m)?)?;
    m.add_function(wrap_pyfunction!(apply_z, m)?)?;
    m.add_function(wrap_pyfunction!(apply_sqrt_x, m)?)?;
    m.add_function(wrap_pyfunction!(apply_sqrt_x_dag, m)?)?;
    m.add_function(wrap_pyfunction!(apply_sqrt_y, m)?)?;
    m.add_function(wrap_pyfunction!(apply_sqrt_y_dag, m)?)?;
    m.add_function(wrap_pyfunction!(apply_cx, m)?)?;
    m.add_function(wrap_pyfunction!(apply_cz, m)?)?;
    m.add_function(wrap_pyfunction!(apply_swap, m)?)?;
    Ok(())
}
