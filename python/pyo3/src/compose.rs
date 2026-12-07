// Copyright (c) 2026 Kevin J. Rice
//! Functions of the source module `compose`: `conjugate` and `compose`.

use pyo3::prelude::*;
use ricemath_pauli::{Pauli, Tableau};

use crate::convert::{
    int_usize, pauli_arg, pauli_out, pauli_value, tableau_arg, tableau_out, tableau_value,
};
use crate::core_error;

/// Conjugate `p` by `t`, into a string of `out` qubits.
#[pyfunction]
#[pyo3(signature = (t, p, out))]
fn conjugate(
    py: Python<'_>,
    t: &Bound<'_, PyAny>,
    p: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = ["t", "p", "out"];
    let tab = tableau_arg(t, "t", &inputs)?;
    let pin = pauli_arg(p, "p", &inputs)?;
    let n = int_usize(out)?;
    let mut o = pauli_out(n, "out").map_err(|e| core_error(py, &e, &inputs))?;
    let r = py.detach(|| {
        let mut q = Pauli::identity(n, o.x.as_mut_slice(), o.z.as_mut_slice())?;
        ricemath_pauli::conjugate(&tab.view()?, &pin.view()?, &mut q)?;
        Ok(u32::from(q.phase().exponent()))
    });
    o.phase = r.map_err(|e| core_error(py, &e, &inputs))?;
    pauli_value(py, o)
}

/// Compose `first` then `second`, into a tableau of `out` qubits.
#[pyfunction]
#[pyo3(signature = (first, second, out))]
fn compose(
    py: Python<'_>,
    first: &Bound<'_, PyAny>,
    second: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = ["first", "second", "out"];
    let a = tableau_arg(first, "first", &inputs)?;
    let b = tableau_arg(second, "second", &inputs)?;
    let n = int_usize(out)?;
    let mut o = tableau_out(n, "out").map_err(|e| core_error(py, &e, &inputs))?;
    let r = py.detach(|| {
        let mut t = Tableau::new(n, o.bits.as_mut_slice(), o.signs.as_mut_slice())?;
        ricemath_pauli::compose(&a.view()?, &b.view()?, &mut t)
    });
    r.map_err(|e| core_error(py, &e, &inputs))?;
    tableau_value(py, o)
}

/// Add the functions of this source module to `m`.
pub(crate) fn add(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(conjugate, m)?)?;
    m.add_function(wrap_pyfunction!(compose, m)?)?;
    Ok(())
}
