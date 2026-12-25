//! Replay `tests/data/state_measure.tsv` (dense state vectors, exact, no tolerance) through the C ABI,
//! and test one invalid input for each state function.
use core::ptr::null_mut;
use ricemath_pauli_capi::*;

macro_rules! c {
    ($call:expr) => {{
        // SAFETY: Test descriptors own live, disjoint vectors; scalar outputs are exclusive and detail is null.
        unsafe { $call }
    }};
}

const DATA: &str = include_str!("../../tests/data/state_measure.tsv");

struct St {
    bits: Vec<u64>,
    signs: Vec<u64>,
    d: RmPauliTableau,
    work: Vec<u64>,
}

fn size(
    f: unsafe extern "C" fn(usize, *mut usize, *mut RmPauliErrorDetail) -> i32,
    n: usize,
) -> usize {
    let mut out = 0usize;
    assert_eq!(c!(f(n, &raw mut out, null_mut())), 0);
    out
}

impl St {
    fn zero(n: usize) -> Self {
        let mut bits = vec![9; size(rm_pauli_tableau_bits_len, n)];
        let mut signs = vec![9; size(rm_pauli_tableau_signs_len, n)];
        let d = RmPauliTableau {
            n,
            bits: bits.as_mut_ptr(),
            signs: signs.as_mut_ptr(),
        };
        let mut s = Self {
            bits,
            signs,
            d,
            work: vec![0; size(rm_pauli_state_work_len, n)],
        };
        assert_eq!(c!(rm_pauli_zero_state(&raw mut s.d, null_mut())), 0);
        s
    }
    fn run(&mut self, text: &str) {
        if text == "-" {
            return;
        }
        let gates: Vec<RmPauliGate> = text
            .split(';')
            .map(|g| {
                let f: Vec<&str> = g.split(' ').collect();
                let a: usize = f[1].parse().unwrap();
                let b: usize = f.get(2).map_or(0, |v| v.parse().unwrap());
                let kind = ["H", "S", "SDG", "X", "Y", "Z", "CX", "CZ", "SWAP"]
                    .iter()
                    .position(|k| *k == f[0])
                    .unwrap();
                RmPauliGate {
                    kind: i32::try_from(kind).unwrap(),
                    a,
                    b,
                }
            })
            .collect();
        assert_eq!(
            c!(rm_pauli_state_apply_circuit(
                &raw mut self.d,
                gates.as_ptr(),
                gates.len(),
                null_mut()
            )),
            0
        );
    }
    fn stabilizer(&self, i: usize) -> String {
        let w = size(rm_pauli_words, self.d.n);
        let (mut x, mut z) = (vec![0u64; w], vec![0u64; w]);
        let mut p = RmPauliString {
            n: self.d.n,
            x: x.as_mut_ptr(),
            z: z.as_mut_ptr(),
            phase: 0,
        };
        assert_eq!(
            c!(rm_pauli_tableau_row(
                &raw const self.d,
                self.d.n + i,
                &raw mut p,
                null_mut()
            )),
            0
        );
        let mut buf = vec![0u8; self.d.n + 8];
        let mut len = 0usize;
        assert_eq!(
            c!(rm_pauli_write_pauli(
                &raw const p,
                buf.as_mut_ptr().cast(),
                buf.len(),
                &raw mut len,
                null_mut()
            )),
            0
        );
        String::from_utf8(buf[..len].to_vec()).unwrap()
    }
    fn with_pauli<T>(n: usize, text: &str, f: impl FnOnce(&RmPauliString) -> T) -> T {
        let w = size(rm_pauli_words, n);
        let (mut x, mut z) = (vec![0u64; w], vec![0u64; w]);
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
                w,
                null_mut()
            )),
            0,
            "{text}"
        );
        f(&p)
    }
    fn expect(&mut self, text: &str) -> i32 {
        let mut e = 99;
        let (d, wk) = (&raw const self.d, &mut self.work);
        Self::with_pauli(self.d.n, text, |p| {
            assert_eq!(
                c!(rm_pauli_expectation(
                    d,
                    p,
                    wk.as_mut_ptr(),
                    wk.len(),
                    &raw mut e,
                    null_mut()
                )),
                0
            );
        });
        e
    }
}

#[test]
fn rows_match_dense_vectors() {
    let mut count = 0;
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let n: usize = f[1].parse().unwrap();
        let mut s = St::zero(n);
        s.run(f[2]);
        let (mut outcome, mut random) = (9, 9);
        let bit = i32::from(f[4] == "1");
        let (want_outcome, want_random) = (f[5], f[6] == "1");
        let wl = s.work.len();
        let wp = s.work.as_mut_ptr();
        match f[0] {
            "z" | "reset" => {
                let q: usize = if f[0] == "reset" {
                    f[3].parse().unwrap()
                } else {
                    f[3][1..].find('Z').unwrap()
                };
                let code = if f[0] == "z" {
                    c!(rm_pauli_measure_z(
                        &raw mut s.d,
                        q,
                        bit,
                        wp,
                        wl,
                        &raw mut outcome,
                        &raw mut random,
                        null_mut()
                    ))
                } else {
                    c!(rm_pauli_reset_z(
                        &raw mut s.d,
                        q,
                        bit,
                        wp,
                        wl,
                        &raw mut outcome,
                        &raw mut random,
                        null_mut()
                    ))
                };
                assert_eq!(code, 0, "{line}");
            }
            "pauli" => {
                let d = &raw mut s.d;
                let code = St::with_pauli(n, f[3], |p| {
                    c!(rm_pauli_measure_pauli(
                        d,
                        p,
                        bit,
                        wp,
                        wl,
                        &raw mut outcome,
                        &raw mut random,
                        null_mut()
                    ))
                });
                assert_eq!(code, 0, "{line}");
            }
            "expect" => {
                assert_eq!(s.expect(f[3]).to_string(), f[5], "{line}");
                continue;
            }
            _ => {
                outcome = i32::from(want_outcome == "1");
                random = i32::from(want_random);
            }
        }
        assert_eq!(
            (outcome == 1, random == 1),
            (want_outcome == "1", want_random),
            "{line}"
        );
        let group: Vec<&str> = f[8].split(',').collect();
        for i in 0..n {
            assert!(
                group.contains(&s.stabilizer(i).as_str()),
                "{line}: {}",
                s.stabilizer(i)
            );
        }
        let (mut rows, mut signs) = (
            vec![0u64; size(rm_pauli_canonical_rows_len, n)],
            vec![0u64; size(rm_pauli_words, n)],
        );
        let (rl, sl) = (rows.len(), signs.len());
        assert_eq!(
            c!(rm_pauli_stabilizer_canonical_form(
                &raw const s.d,
                rows.as_mut_ptr(),
                rl,
                signs.as_mut_ptr(),
                sl,
                null_mut()
            )),
            0
        );
        let mut again = St::zero(n);
        again.run(f[2]);
        let (mut eq, mut w2) = (9, vec![0u64; wl]);
        let mut other = St::zero(n);
        assert_eq!(
            c!(rm_pauli_states_equal(
                &raw const s.d,
                &raw const other.d,
                w2.as_mut_ptr(),
                wl,
                &raw mut eq,
                null_mut()
            )),
            0
        );
        assert!(eq == 0 || eq == 1);
        other.d.n = n;
        count += 1;
    }
    assert_eq!(count, 1281);
}

#[test]
fn invalid_inputs_are_reported() {
    let mut s = St::zero(2);
    let (wl, wp) = (s.work.len(), s.work.as_mut_ptr());
    let (mut o, mut r) = (0, 0);
    // qubit 2 is outside a 2-qubit state: invalid_input (kind 1), argument "qubit" (position 1).
    assert_eq!(
        c!(rm_pauli_measure_z(
            &raw mut s.d,
            2,
            0,
            wp,
            wl,
            &raw mut o,
            &raw mut r,
            null_mut()
        )),
        1 + 256 * 2
    );
    assert_eq!(
        c!(rm_pauli_measure_z(
            &raw mut s.d,
            0,
            0,
            wp,
            1,
            &raw mut o,
            &raw mut r,
            null_mut()
        )) & 255,
        5
    );
    assert_eq!(
        c!(rm_pauli_measure_z(
            &raw mut s.d,
            0,
            0,
            wp,
            wl,
            null_mut(),
            &raw mut r,
            null_mut()
        )) & 255,
        6
    );
    assert_eq!(
        c!(rm_pauli_reset_z(
            &raw mut s.d,
            9,
            0,
            wp,
            wl,
            &raw mut o,
            &raw mut r,
            null_mut()
        )) & 255,
        1
    );
    assert_eq!(s.expect("+ZZ"), 1);
    assert_ne!(
        c!(rm_pauli_state_apply_gate(
            &raw mut s.d,
            &RmPauliGate {
                kind: 0,
                a: 5,
                b: 0
            },
            null_mut()
        )),
        0
    );
}
