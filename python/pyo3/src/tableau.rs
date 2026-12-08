// Copyright (c) 2026 Kevin J. Rice
//! Functions of the source module `tableau`: `tableau_bits_len`, `tableau_signs_len` and
//! `is_symplectic`.

use pyo3::prelude::*;

use crate::convert::{int_usize, word_list};
use crate::core_error;

/// Number of stored bit words of an `n`-qubit tableau.
#[pyfunction]
#[pyo3(signature = (n))]
fn tableau_bits_len(py: Python<'_>, n: &Bound<'_, PyAny>) -> PyResult<usize> {
    ricemath_pauli::tableau_bits_len(int_usize(n)?).map_err(|e| core_error(py, &e, &["n", "out"]))
}

/// Number of stored sign words of an `n`-qubit tableau.
#[pyfunction]
#[pyo3(signature = (n))]
fn tableau_signs_len(py: Python<'_>, n: &Bound<'_, PyAny>) -> PyResult<usize> {
    ricemath_pauli::tableau_signs_len(int_usize(n)?).map_err(|e| core_error(py, &e, &["n", "out"]))
}

/// Whether the bit words `bits` of an `n`-qubit tableau are symplectic.
///
/// `bits` is a slice input: a buffer of u64 items, or any sequence of ints.
#[pyfunction]
#[pyo3(signature = (n, bits))]
fn is_symplectic(py: Python<'_>, n: &Bound<'_, PyAny>, bits: &Bound<'_, PyAny>) -> PyResult<bool> {
    let n = int_usize(n)?;
    let bits = word_list(bits)?;
    let r = py.detach(|| ricemath_pauli::is_symplectic(n, &bits));
    r.map_err(|e| core_error(py, &e, &["n", "bits", "bits_len", "out"]))
}

/// Add the functions of this source module to `m`.
pub(crate) fn add(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(tableau_bits_len, m)?)?;
    m.add_function(wrap_pyfunction!(tableau_signs_len, m)?)?;
    m.add_function(wrap_pyfunction!(is_symplectic, m)?)?;
    Ok(())
}
