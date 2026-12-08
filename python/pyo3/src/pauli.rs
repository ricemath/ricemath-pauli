// Copyright (c) 2026 Kevin J. Rice
//! Functions of the source module `pauli`: `words`, `weight`, `support`, `product`,
//! `symplectic_inner_product` and `commutes`.

use pyo3::prelude::*;
use pyo3::types::PyTuple;

use crate::convert::{int_usize, pauli_arg, pauli_out, pauli_value};
use crate::core_error;

/// Number of u64 words for `n` bits.
#[pyfunction]
#[pyo3(signature = (n))]
fn words(n: &Bound<'_, PyAny>) -> PyResult<usize> {
    Ok(ricemath_pauli::words(int_usize(n)?))
}

/// Number of non-identity letters of `p`.
#[pyfunction]
#[pyo3(signature = (p))]
fn weight(py: Python<'_>, p: &Bound<'_, PyAny>) -> PyResult<usize> {
    let inputs = ["p", "out"];
    let p = pauli_arg(p, "p", &inputs)?;
    let r = py.detach(|| p.view().map(|v| ricemath_pauli::weight(&v)));
    r.map_err(|e| core_error(py, &e, &inputs))
}

/// Increasing qubit indices of the non-identity letters of `p`.
#[pyfunction]
#[pyo3(signature = (p))]
fn support<'py>(py: Python<'py>, p: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyTuple>> {
    let inputs = ["p", "out", "out_len", "count"];
    let p = pauli_arg(p, "p", &inputs)?;
    let r = py.detach(|| p.view().map(|v| ricemath_pauli::support(&v).collect::<Vec<usize>>()));
    PyTuple::new(py, r.map_err(|e| core_error(py, &e, &inputs))?)
}

/// Product `a * b` with the exact phase, in a string of `out` qubits.
#[pyfunction]
#[pyo3(signature = (a, b, out))]
fn product(
    py: Python<'_>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = ["a", "b", "out"];
    let n = int_usize(out)?;
    let mut o = pauli_out(n, "out").map_err(|e| core_error(py, &e, &inputs))?;
    let (a, b) = (pauli_arg(a, "a", &inputs)?, pauli_arg(b, "b", &inputs)?);
    let r = py.detach(|| {
        let (a, b) = (a.view()?, b.view()?);
        let mut p = ricemath_pauli::Pauli::identity(n, o.x.as_mut_slice(), o.z.as_mut_slice())?;
        ricemath_pauli::product(&a, &b, &mut p)?;
        Ok(u32::from(p.phase().exponent()))
    });
    o.phase = r.map_err(|e| core_error(py, &e, &inputs))?;
    pauli_value(py, o)
}

/// Symplectic inner product of `a` and `b`, 0 or 1.
#[pyfunction]
#[pyo3(signature = (a, b))]
fn symplectic_inner_product(
    py: Python<'_>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> PyResult<u8> {
    let inputs = ["a", "b", "out"];
    let (a, b) = (pauli_arg(a, "a", &inputs)?, pauli_arg(b, "b", &inputs)?);
    let r = py.detach(|| ricemath_pauli::symplectic_inner_product(&a.view()?, &b.view()?));
    r.map_err(|e| core_error(py, &e, &inputs))
}

/// Whether `a` and `b` commute.
#[pyfunction]
#[pyo3(signature = (a, b))]
fn commutes(py: Python<'_>, a: &Bound<'_, PyAny>, b: &Bound<'_, PyAny>) -> PyResult<bool> {
    let inputs = ["a", "b", "out"];
    let (a, b) = (pauli_arg(a, "a", &inputs)?, pauli_arg(b, "b", &inputs)?);
    let r = py.detach(|| ricemath_pauli::commutes(&a.view()?, &b.view()?));
    r.map_err(|e| core_error(py, &e, &inputs))
}

/// Add the functions of this source module to `m`.
pub(crate) fn add(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(words, m)?)?;
    m.add_function(wrap_pyfunction!(weight, m)?)?;
    m.add_function(wrap_pyfunction!(support, m)?)?;
    m.add_function(wrap_pyfunction!(product, m)?)?;
    m.add_function(wrap_pyfunction!(symplectic_inner_product, m)?)?;
    m.add_function(wrap_pyfunction!(commutes, m)?)?;
    Ok(())
}
