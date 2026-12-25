//! Replay `tests/data/state_measure.tsv` (dense state vectors, exact, no tolerance) through the C ABI,
//! and test invalid inputs of the state functions.
use core::ptr::null_mut;
use ricemath_pauli_capi::*;

type TestResult<T = ()> = Result<T, Box<dyn core::error::Error>>;
type Sizer = unsafe extern "C" fn(usize, *mut usize, *mut RmPauliErrorDetail) -> i32;

macro_rules! c {
    ($call:expr) => {{
        // SAFETY: Test descriptors own live, disjoint vectors; scalar outputs are exclusive and detail is null.
        unsafe { $call }
    }};
}

const DATA: &str = include_str!("../../tests/data/state_measure.tsv");
const KINDS: [&str; 9] = ["H", "S", "SDG", "X", "Y", "Z", "CX", "CZ", "SWAP"];

fn size(f: Sizer, n: usize) -> TestResult<usize> {
    let mut out = 0usize;
    assert_eq!(c!(f(n, &raw mut out, null_mut())), 0);
    Ok(out)
}

struct St {
    _bits: Vec<u64>,
    _signs: Vec<u64>,
    d: RmPauliTableau,
    work: Vec<u64>,
}

struct Out {
    outcome: i32,
    random: i32,
}

fn gates(text: &str) -> TestResult<Vec<RmPauliGate>> {
    if text == "-" {
        return Ok(Vec::new());
    }
    let mut list = Vec::new();
    for g in text.split(';') {
        let f: Vec<&str> = g.split(' ').collect();
        let name = f.first().copied().unwrap_or_default();
        let kind = KINDS.iter().position(|k| *k == name).ok_or("gate name")?;
        let a = f.get(1).ok_or("gate qubit")?.parse()?;
        let b = f.get(2).map_or(Ok(0), |v| v.parse())?;
        list.push(RmPauliGate {
            kind: i32::try_from(kind)?,
            a,
            b,
        });
    }
    Ok(list)
}

/// A Pauli string of text such as `+ZY`, on storage that the caller keeps alive.
fn pauli(n: usize, text: &str, x: &mut [u64], z: &mut [u64]) -> TestResult<RmPauliString> {
    let mut p = RmPauliString {
        n,
        x: x.as_mut_ptr(),
        z: z.as_mut_ptr(),
        phase: 0,
    };
    assert_eq!(
        c!(rm_pauli_parse_pauli(
            text.as_ptr().cast(),
            text.len(),
            &raw mut p,
            x.len(),
            null_mut()
        )),
        0,
        "{text}"
    );
    Ok(p)
}

impl St {
    fn zero(n: usize) -> TestResult<Self> {
        let mut bits = vec![9; size(rm_pauli_tableau_bits_len, n)?];
        let mut signs = vec![9; size(rm_pauli_tableau_signs_len, n)?];
        let d = RmPauliTableau {
            n,
            bits: bits.as_mut_ptr(),
            signs: signs.as_mut_ptr(),
        };
        let work = vec![0; size(rm_pauli_state_work_len, n)?];
        let mut s = Self {
            _bits: bits,
            _signs: signs,
            d,
            work,
        };
        assert_eq!(c!(rm_pauli_zero_state(&raw mut s.d, null_mut())), 0);
        Ok(s)
    }

    fn run(&mut self, text: &str) -> TestResult {
        let list = gates(text)?;
        let code = c!(rm_pauli_state_apply_circuit(
            &raw mut self.d,
            list.as_ptr(),
            list.len(),
            null_mut()
        ));
        assert_eq!(code, 0);
        Ok(())
    }

    fn stabilizer(&self, i: usize) -> TestResult<String> {
        let w = size(rm_pauli_words, self.d.n)?;
        let (mut x, mut z) = (vec![0u64; w], vec![0u64; w]);
        let mut p = RmPauliString {
            n: self.d.n,
            x: x.as_mut_ptr(),
            z: z.as_mut_ptr(),
            phase: 0,
        };
        let row = self.d.n + i;
        assert_eq!(
            c!(rm_pauli_tableau_row(
                &raw const self.d,
                row,
                &raw mut p,
                null_mut()
            )),
            0
        );
        let mut buf = vec![0u8; self.d.n + 8];
        let mut len = 0usize;
        let code = c!(rm_pauli_write_pauli(
            &raw const p,
            buf.as_mut_ptr().cast(),
            buf.len(),
            &raw mut len,
            null_mut()
        ));
        assert_eq!(code, 0);
        Ok(String::from_utf8(buf.get(..len).ok_or("length")?.to_vec())?)
    }

    fn expect(&mut self, text: &str) -> TestResult<i32> {
        let w = size(rm_pauli_words, self.d.n)?;
        let (mut x, mut z) = (vec![0u64; w], vec![0u64; w]);
        let p = pauli(self.d.n, text, &mut x, &mut z)?;
        let mut e = 99;
        let code = c!(rm_pauli_expectation(
            &raw const self.d,
            &raw const p,
            self.work.as_mut_ptr(),
            self.work.len(),
            &raw mut e,
            null_mut()
        ));
        assert_eq!(code, 0);
        Ok(e)
    }

    /// Measure with the operation of a data row; return the code and outputs.
    fn measure(&mut self, f: &[&str]) -> TestResult<Out> {
        let n = self.d.n;
        let bit = i32::from(f.get(4).copied() == Some("1"));
        let text = f.get(3).copied().ok_or("arg")?;
        let mut o = Out {
            outcome: 9,
            random: 9,
        };
        let (wp, wl) = (self.work.as_mut_ptr(), self.work.len());
        let code = match f.first().copied() {
            Some("z" | "reset") => {
                let reset = f.first().copied() == Some("reset");
                let q: usize = if reset {
                    text.parse()?
                } else {
                    text.get(1..).and_then(|t| t.find('Z')).ok_or("Z")?
                };
                let (t, a, b) = (&raw mut self.d, &raw mut o.outcome, &raw mut o.random);
                if reset {
                    c!(rm_pauli_reset_z(t, q, bit, wp, wl, a, b, null_mut()))
                } else {
                    c!(rm_pauli_measure_z(t, q, bit, wp, wl, a, b, null_mut()))
                }
            }
            _ => {
                let w = size(rm_pauli_words, n)?;
                let (mut x, mut z) = (vec![0u64; w], vec![0u64; w]);
                let p = pauli(n, text, &mut x, &mut z)?;
                let (t, a, b) = (&raw mut self.d, &raw mut o.outcome, &raw mut o.random);
                c!(rm_pauli_measure_pauli(
                    t,
                    &raw const p,
                    bit,
                    wp,
                    wl,
                    a,
                    b,
                    null_mut()
                ))
            }
        };
        assert_eq!(code, 0, "{f:?}");
        Ok(o)
    }

    /// Check the state against the group of a row, the canonical form and equality.
    fn check_group(&mut self, group: &str, line: &str) -> TestResult {
        let n = self.d.n;
        let members: Vec<&str> = group.split(',').collect();
        for i in 0..n {
            let text = self.stabilizer(i)?;
            assert!(members.contains(&text.as_str()), "{line}: {text}");
        }
        let mut rows = vec![0u64; size(rm_pauli_canonical_rows_len, n)?];
        let mut signs = vec![0u64; size(rm_pauli_words, n)?];
        let (rl, sl) = (rows.len(), signs.len());
        let code = c!(rm_pauli_stabilizer_canonical_form(
            &raw const self.d,
            rows.as_mut_ptr(),
            rl,
            signs.as_mut_ptr(),
            sl,
            null_mut()
        ));
        assert_eq!(code, 0);
        let mut eq = 9;
        let code = c!(rm_pauli_states_equal(
            &raw const self.d,
            &raw const self.d,
            self.work.as_mut_ptr(),
            self.work.len(),
            &raw mut eq,
            null_mut()
        ));
        assert_eq!((code, eq), (0, 1));
        Ok(())
    }
}

#[test]
fn rows_match_dense_vectors() -> TestResult {
    let mut count = 0;
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let n: usize = f.get(1).ok_or("n")?.parse()?;
        let mut s = St::zero(n)?;
        s.run(f.get(2).ok_or("circuit")?)?;
        let want = (
            f.get(5).copied() == Some("1"),
            f.get(6).copied() == Some("1"),
        );
        let kind = f.first().copied().unwrap_or_default();
        if kind == "expect" {
            assert_eq!(s.expect(f.get(3).ok_or("p")?)?.to_string(), f[5], "{line}");
            continue;
        }
        if kind != "group" {
            let o = s.measure(&f)?;
            assert_eq!((o.outcome == 1, o.random == 1), want, "{line}");
        }
        s.check_group(f.get(8).ok_or("group")?, line)?;
        count += 1;
    }
    assert_eq!(count, 1281);
    Ok(())
}

#[test]
fn invalid_inputs_are_reported() -> TestResult {
    let mut s = St::zero(2)?;
    let (wl, wp) = (s.work.len(), s.work.as_mut_ptr());
    let (mut o, mut r) = (0, 0);
    let t = &raw mut s.d;
    let (po, pr) = (&raw mut o, &raw mut r);
    // Qubit 2 is outside a 2-qubit state: kind 1 (invalid_input), argument "qubit" (position 1).
    assert_eq!(
        c!(rm_pauli_measure_z(t, 2, 0, wp, wl, po, pr, null_mut())),
        1 + 256 * 2
    );
    // A work buffer of one word is too small: kind 5.
    let code = c!(rm_pauli_measure_z(t, 0, 0, wp, 1, po, pr, null_mut()));
    assert_eq!(code & 255, 5);
    // A null output pointer: kind 6.
    let code = c!(rm_pauli_measure_z(
        t,
        0,
        0,
        wp,
        wl,
        null_mut(),
        pr,
        null_mut()
    ));
    assert_eq!(code & 255, 6);
    let code = c!(rm_pauli_reset_z(t, 9, 0, wp, wl, po, pr, null_mut()));
    assert_eq!(code & 255, 1);
    let bad = RmPauliGate {
        kind: 0,
        a: 5,
        b: 0,
    };
    assert_eq!(
        c!(rm_pauli_state_apply_gate(t, &raw const bad, null_mut())) & 255,
        1
    );
    assert_eq!(s.expect("+ZZ")?, 1);
    Ok(())
}
