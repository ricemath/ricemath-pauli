// Copyright (c) 2026 Kevin J. Rice
//! Conversion of Python values to owned word storage and back, as the ctypes layer reads them.
//!
//! A string or tableau argument is read by attribute (`n`, `x`, `z`, `phase` or `n`, `bits`,
//! `signs`), with the checks of the C descriptor: `n` is 1 to `MAX_QUBITS`, the phase is 0 to 3
//! and each word list holds at least the words the C library reads.

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyInt, PyTuple};
use ricemath_pauli::{
    Error, MAX_QUBITS, Pauli, Phase, Tableau, tableau_bits_len, tableau_signs_len, words,
};

use crate::core_error;
use pyo3::buffer::PyBuffer;

/// The mask that ctypes applies when it stores a Python int in a 64-bit field.
const MASK: u64 = u64::MAX;

/// An owned string: number of qubits, phase exponent and the x and z words.
#[derive(Debug, Clone)]
pub(crate) struct OwnedPauli {
    /// Number of qubits.
    pub(crate) n: usize,
    /// Phase exponent of i, 0 to 3.
    pub(crate) phase: u32,
    /// The x words.
    pub(crate) x: Vec<u64>,
    /// The z words.
    pub(crate) z: Vec<u64>,
}

impl OwnedPauli {
    /// The core view of the string (the first `words(n)` words).
    pub(crate) fn view(&self) -> Result<Pauli<&[u64]>, Error> {
        let w = words(self.n);
        let x = self.x.get(..w).unwrap_or(&self.x);
        let z = self.z.get(..w).unwrap_or(&self.z);
        Pauli::new(self.n, Phase::from_exponent(self.phase), x, z)
    }
}

/// An owned tableau: number of qubits, bit words and sign words.
#[derive(Debug, Clone)]
pub(crate) struct OwnedTableau {
    /// Number of qubits.
    pub(crate) n: usize,
    /// The bit words.
    pub(crate) bits: Vec<u64>,
    /// The sign words.
    pub(crate) signs: Vec<u64>,
}

impl OwnedTableau {
    /// The core view of the tableau (the words the C library reads).
    pub(crate) fn view(&self) -> Result<Tableau<&[u64]>, Error> {
        let (bl, sl) = (tableau_bits_len(self.n)?, tableau_signs_len(self.n)?);
        let bits = self.bits.get(..bl).unwrap_or(&self.bits);
        let signs = self.signs.get(..sl).unwrap_or(&self.signs);
        Tableau::new(self.n, bits, signs)
    }

    /// The mutable core view of the tableau; the words after the C lengths stay as given.
    pub(crate) fn view_mut(&mut self) -> Result<Tableau<&mut [u64]>, Error> {
        let (bl, sl) = (tableau_bits_len(self.n)?, tableau_signs_len(self.n)?);
        let bits = self.bits.get_mut(..bl).ok_or(Error::SizeMismatch {
            name: "t",
            expected: bl,
            found: 0,
        })?;
        let signs = self.signs.get_mut(..sl).ok_or(Error::SizeMismatch {
            name: "t",
            expected: sl,
            found: 0,
        })?;
        Tableau::new(self.n, bits, signs)
    }
}

/// A Python int stored as ctypes stores it in a 64-bit field (modulo 2**64); `TypeError` otherwise.
pub(crate) fn int_u64(obj: &Bound<'_, PyAny>) -> PyResult<u64> {
    if !obj.is_instance_of::<PyInt>() {
        let name = obj.get_type().name()?;
        return Err(PyTypeError::new_err(format!("int expected instead of {name}")));
    }
    obj.bitand(MASK)?.extract()
}

/// A Python int as a `usize`, modulo 2**64 (as `int_u64`).
pub(crate) fn int_usize(obj: &Bound<'_, PyAny>) -> PyResult<usize> {
    Ok(usize::try_from(int_u64(obj)?).unwrap_or(usize::MAX))
}

/// Words from a slice input. A buffer of `u64` items is read through the buffer protocol;
/// any other object (for example `bytes`, a byte `memoryview` or a list) is read item by item,
/// each item an int, as the ctypes layer reads it.
pub(crate) fn word_list(obj: &Bound<'_, PyAny>) -> PyResult<Vec<u64>> {
    if let Ok(buf) = PyBuffer::<u64>::get(obj) {
        return buf.to_vec(obj.py());
    }
    let mut out = Vec::new();
    for item in obj.try_iter()? {
        out.push(int_u64(&item?)?);
    }
    Ok(out)
}

/// The invalid input error of the C descriptor check for `n` qubits.
fn check_n(n: usize, arg: &'static str) -> Result<(), Error> {
    if (1..=MAX_QUBITS).contains(&n) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: arg,
            reason: "the number of qubits must be 1 to MAX_QUBITS",
        })
    }
}

/// A word list that must hold at least `need` words for input `arg`.
fn enough(v: &[u64], need: usize, arg: &'static str) -> Result<(), Error> {
    if v.len() < need {
        return Err(Error::SizeMismatch { name: arg, expected: need, found: v.len() });
    }
    Ok(())
}

/// Read the string argument `arg`; `inputs` are the C input names, for the error status.
pub(crate) fn pauli_arg(
    obj: &Bound<'_, PyAny>,
    arg: &'static str,
    inputs: &[&str],
) -> PyResult<OwnedPauli> {
    let py = obj.py();
    let n = int_usize(&obj.getattr("n")?)?;
    let phase =
        u32::try_from(int_u64(&obj.getattr("phase")?)? & u64::from(u32::MAX)).unwrap_or(u32::MAX);
    let x = word_list(&obj.getattr("x")?)?;
    let z = word_list(&obj.getattr("z")?)?;
    let checked = check_n(n, arg).and_then(|()| {
        if phase > 3 {
            return Err(Error::InvalidInput { name: arg, reason: "the phase must be 0 to 3" });
        }
        enough(&x, words(n), arg)?;
        enough(&z, words(n), arg)
    });
    checked.map_err(|e| core_error(py, &e, inputs))?;
    Ok(OwnedPauli { n, phase, x, z })
}

/// Read the tableau argument `arg`; `inputs` are the C input names, for the error status.
pub(crate) fn tableau_arg(
    obj: &Bound<'_, PyAny>,
    arg: &'static str,
    inputs: &[&str],
) -> PyResult<OwnedTableau> {
    let py = obj.py();
    let n = int_usize(&obj.getattr("n")?)?;
    let bits = word_list(&obj.getattr("bits")?)?;
    let signs = word_list(&obj.getattr("signs")?)?;
    let checked = check_n(n, arg).and_then(|()| {
        enough(&bits, tableau_bits_len(n)?, arg)?;
        enough(&signs, tableau_signs_len(n)?, arg)
    });
    checked.map_err(|e| core_error(py, &e, inputs))?;
    Ok(OwnedTableau { n, bits, signs })
}

/// Identity storage for an output string of `n` qubits (named `arg`).
pub(crate) fn pauli_out(n: usize, arg: &'static str) -> Result<OwnedPauli, Error> {
    check_n(n, arg)?;
    let w = words(n);
    Ok(OwnedPauli { n, phase: 0, x: vec![0; w], z: vec![0; w] })
}

/// Identity storage for an output tableau of `n` qubits (named `arg`).
pub(crate) fn tableau_out(n: usize, arg: &'static str) -> Result<OwnedTableau, Error> {
    check_n(n, arg)?;
    let mut t = OwnedTableau {
        n,
        bits: vec![0; tableau_bits_len(n)?],
        signs: vec![0; tableau_signs_len(n)?],
    };
    Tableau::identity(n, t.bits.as_mut_slice(), t.signs.as_mut_slice())?;
    Ok(t)
}

/// The `pyrmathpauli` dataclass `PauliString` for `p`.
pub(crate) fn pauli_value(py: Python<'_>, p: OwnedPauli) -> PyResult<Py<PyAny>> {
    let cls = py.import("pyrmathpauli._functions")?.getattr("PauliString")?;
    let x = PyTuple::new(py, p.x)?;
    let z = PyTuple::new(py, p.z)?;
    Ok(cls.call1((p.n, x, z, p.phase))?.unbind())
}

/// The `pyrmathpauli` dataclass `Tableau` for `t`.
pub(crate) fn tableau_value(py: Python<'_>, t: OwnedTableau) -> PyResult<Py<PyAny>> {
    let cls = py.import("pyrmathpauli._functions")?.getattr("Tableau")?;
    let bits = PyTuple::new(py, t.bits)?;
    let signs = PyTuple::new(py, t.signs)?;
    Ok(cls.call1((t.n, bits, signs))?.unbind())
}
