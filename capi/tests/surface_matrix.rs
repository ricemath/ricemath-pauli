//! Replay the generated cross-surface matrix (D5.21) through the C ABI with tolerance 0.
use core::ptr::null_mut;
use ricemath_pauli::{self as r};
use ricemath_pauli_capi::*;
type TestResult<T = ()> = Result<T, Box<dyn core::error::Error>>;
macro_rules! c {
    ($call:expr) => {{
        // SAFETY: Test descriptors own live, disjoint vectors; scalar outputs are exclusive and detail is null.
        unsafe { $call }
    }};
}

const MATRIX: &str = include_str!("../../tools/sverif/generated/surface_matrix.tsv");

struct P {
    _x: Vec<u64>,
    _z: Vec<u64>,
    d: RmPauliString,
}

impl P {
    fn new(n: usize) -> Self {
        let mut x = vec![0; r::words(n).max(1)];
        let mut z = x.clone();
        let d = RmPauliString {
            n,
            x: x.as_mut_ptr(),
            z: z.as_mut_ptr(),
            phase: 0,
        };
        Self { _x: x, _z: z, d }
    }
    fn parse(s: &str) -> Self {
        let mut p = Self::new(s.len());
        let words = r::words(s.len()).max(1);
        assert_eq!(
            c!(rm_pauli_parse_pauli(
                s.as_ptr().cast(),
                s.len(),
                &raw mut p.d,
                words,
                null_mut()
            )),
            0,
            "{s}"
        );
        p
    }
    fn text(&self) -> TestResult<String> {
        let mut buf = vec![0u8; self.d.n + 3];
        let mut len = usize::MAX;
        assert_eq!(
            c!(rm_pauli_write_pauli(
                &raw const self.d,
                buf.as_mut_ptr().cast(),
                buf.len(),
                &raw mut len,
                null_mut()
            )),
            0
        );
        Ok(String::from_utf8(
            buf.get(..len).ok_or("Pauli length")?.to_vec(),
        )?)
    }
}

struct T {
    bits: Vec<u64>,
    signs: Vec<u64>,
    d: RmPauliTableau,
}

impl T {
    fn new(n: usize) -> TestResult<Self> {
        let mut bits = vec![0; r::tableau_bits_len(n)?];
        let mut signs = vec![0; r::tableau_signs_len(n)?];
        let d = RmPauliTableau {
            n,
            bits: bits.as_mut_ptr(),
            signs: signs.as_mut_ptr(),
        };
        Ok(Self { bits, signs, d })
    }
    fn identity(n: usize) -> TestResult<Self> {
        let mut t = Self::new(n)?;
        assert_eq!(c!(rm_pauli_tableau_identity(&raw mut t.d, null_mut())), 0);
        Ok(t)
    }
    fn parse(s: &str) -> TestResult<Self> {
        let n = s
            .split(',')
            .next()
            .unwrap_or_default()
            .trim_start_matches(['+', '-'])
            .len();
        let mut t = Self::new(n)?;
        let (bl, sl) = (t.bits.len(), t.signs.len());
        assert_eq!(
            c!(rm_pauli_parse_tableau(
                s.as_ptr().cast(),
                s.len(),
                &raw mut t.d,
                bl,
                sl,
                null_mut()
            )),
            0,
            "{s}"
        );
        Ok(t)
    }
    fn text(&self) -> TestResult<String> {
        let mut buf = vec![0u8; 2 * self.d.n * (self.d.n + 2) + 1];
        let mut len = usize::MAX;
        assert_eq!(
            c!(rm_pauli_write_tableau(
                &raw const self.d,
                buf.as_mut_ptr().cast(),
                buf.len(),
                &raw mut len,
                null_mut()
            )),
            0
        );
        Ok(String::from_utf8(
            buf.get(..len).ok_or("tableau length")?.to_vec(),
        )?)
    }
}

fn gate(s: &str) -> TestResult<RmPauliGate> {
    let f: Vec<&str> = s.split_whitespace().collect();
    let q = |i: usize| -> TestResult<usize> { Ok(f.get(i).map_or(Ok(0), |v| v.parse::<usize>())?) };
    let kind = match f.first().copied().unwrap_or_default() {
        "H" => 0,
        "S" => 1,
        "SDG" => 2,
        "X" => 3,
        "Y" => 4,
        "Z" => 5,
        "CX" => 6,
        "CZ" => 7,
        "SWAP" => 8,
        other => return Err(format!("unknown gate {other}").into()),
    };
    Ok(RmPauliGate {
        kind,
        a: q(1)?,
        b: q(2)?,
    })
}

/// Run one Pauli-string operation row; `None` when the operation is not a Pauli-string one.
fn run_pauli(op: &str, n: usize, a: &str, b: &str) -> TestResult<Option<String>> {
    let out = match op {
        "product" => {
            let (a, b, mut o) = (P::parse(a), P::parse(b), P::new(n));
            assert_eq!(
                c!(rm_pauli_product(
                    &raw const a.d,
                    &raw const b.d,
                    &raw mut o.d,
                    null_mut()
                )),
                0
            );
            o.text()?
        }
        "commutes" => {
            let (a, b, mut out) = (P::parse(a), P::parse(b), -1);
            assert_eq!(
                c!(rm_pauli_commutes(
                    &raw const a.d,
                    &raw const b.d,
                    &raw mut out,
                    null_mut()
                )),
                0
            );
            (out != 0).to_string()
        }
        "symplectic_inner_product" => {
            let (a, b, mut out) = (P::parse(a), P::parse(b), u8::MAX);
            assert_eq!(
                c!(rm_pauli_symplectic_inner_product(
                    &raw const a.d,
                    &raw const b.d,
                    &raw mut out,
                    null_mut()
                )),
                0
            );
            out.to_string()
        }
        "weight" => {
            let (a, mut out) = (P::parse(a), usize::MAX);
            assert_eq!(
                c!(rm_pauli_weight(&raw const a.d, &raw mut out, null_mut())),
                0
            );
            out.to_string()
        }
        "parse_pauli" => P::parse(a).text()?,
        _ => return Ok(None),
    };
    Ok(Some(out))
}

/// Run one tableau operation row.
fn run_tableau(op: &str, n: usize, a: &str, b: &str) -> TestResult<String> {
    Ok(match op {
        "conjugate" => {
            let (t, p, mut o) = (T::parse(a)?, P::parse(b), P::new(n));
            assert_eq!(
                c!(rm_pauli_conjugate(
                    &raw const t.d,
                    &raw const p.d,
                    &raw mut o.d,
                    null_mut()
                )),
                0
            );
            o.text()?
        }
        "compose" => {
            let (a, b, mut o) = (T::parse(a)?, T::parse(b)?, T::new(n)?);
            assert_eq!(
                c!(rm_pauli_compose(
                    &raw const a.d,
                    &raw const b.d,
                    &raw mut o.d,
                    null_mut()
                )),
                0
            );
            o.text()?
        }
        "inverse" => {
            let (a, mut o) = (T::parse(a)?, T::new(n)?);
            assert_eq!(
                c!(rm_pauli_inverse(&raw const a.d, &raw mut o.d, null_mut())),
                0
            );
            o.text()?
        }
        "apply_circuit" => {
            let gates = a.split(';').map(gate).collect::<TestResult<Vec<_>>>()?;
            let mut t = T::identity(n)?;
            assert_eq!(
                c!(rm_pauli_apply_circuit(
                    &raw mut t.d,
                    gates.as_ptr(),
                    gates.len(),
                    null_mut()
                )),
                0
            );
            t.text()?
        }
        "synthesis_bound" => {
            let mut out = usize::MAX;
            assert_eq!(c!(rm_pauli_synthesis_bound(n, &raw mut out, null_mut())), 0);
            out.to_string()
        }
        other => return Err(format!("unknown operation {other}").into()),
    })
}

fn run(f: &[&str]) -> TestResult<String> {
    let cell = |i: usize| f.get(i).copied().unwrap_or_default();
    let (op, a, b) = (cell(0), cell(2), cell(3));
    let n: usize = cell(1).parse()?;
    match run_pauli(op, n, a, b)? {
        Some(out) => Ok(out),
        None => run_tableau(op, n, a, b),
    }
}

/// Given `surface_matrix.tsv`, when the C API surface runs every row, then each result is the text of column o.
#[test]
fn surface_matrix_c_api_matches_exactly() -> TestResult {
    let start = std::time::Instant::now();
    assert!(MATRIX.starts_with("# generator: tools/sverif/surface_matrix.py "));
    let mut lines = MATRIX.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some("function\tn\ta\tb\to"));
    let mut count = 0;
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(run(&f)?, f.get(4).copied().unwrap_or_default(), "{line}");
        count += 1;
    }
    assert_eq!(count, 500);
    assert!(start.elapsed().as_secs() < 60);
    Ok(())
}
