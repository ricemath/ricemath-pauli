//! Tests that kill the mutants of `src/two.rs`, `circuit.rs` and `inverse.rs` that other tests
//! miss. The equivalent mutants are listed in `docs/mutants/4-two-circuit.md`.
use ricemath_pauli::circuit::propagate_pauli;
use ricemath_pauli::inverse::conjugate_inverse;
use ricemath_pauli::single::{apply_h, apply_s};
use ricemath_pauli::two::{apply_cx, apply_cz, apply_sqrt_xx};
use ricemath_pauli::{Gate, Pauli, Phase, Tableau};

/// Letters as `(x, z)` bits: I, X, Y, Z.
const LETTERS: [(bool, bool); 4] = [(false, false), (true, false), (true, true), (false, true)];
const NAMES: [char; 4] = ['I', 'X', 'Y', 'Z'];
type Case = (&'static str, &'static str, u8);
type Prep<'a> = dyn Fn(&mut Tableau<Vec<u64>>) + 'a;

fn pauli(phase: Phase, letters: &[(bool, bool)]) -> Pauli<Vec<u64>> {
    let mut x = 0u64;
    let mut z = 0u64;
    for (q, l) in letters.iter().enumerate() {
        x |= u64::from(l.0) << q;
        z |= u64::from(l.1) << q;
    }
    Pauli::new(letters.len(), phase, vec![x], vec![z]).unwrap()
}

fn letters_of<S: AsRef<[u64]>>(p: &Pauli<S>) -> Vec<(bool, bool)> {
    (0..p.n()).map(|q| p.letter(q).unwrap().bits()).collect()
}

fn index(l: (bool, bool)) -> usize {
    LETTERS.iter().position(|m| *m == l).unwrap()
}

fn word<S: AsRef<[u64]>>(p: &Pauli<S>) -> String {
    letters_of(p).into_iter().map(|l| NAMES[index(l)]).collect()
}

fn propagate(gates: &[Gate], text: &str) -> (String, u8) {
    let letters: Vec<_> = text
        .chars()
        .map(|c| LETTERS[NAMES.iter().position(|m| *m == c).unwrap()])
        .collect();
    let mut p = pauli(Phase::ONE, &letters);
    propagate_pauli(gates, &mut p).unwrap();
    (word(&p), p.phase().exponent())
}

/// Single-qubit gates map the letters as the textbook tables say (exact: `S X S^dag = Y`).
#[test]
fn single_gate_conjugation_tables() {
    let cases: [(Gate, [Case; 3]); 6] = [
        (Gate::H(0), [("X", "Z", 0), ("Y", "Y", 2), ("Z", "X", 0)]),
        (Gate::S(0), [("X", "Y", 0), ("Y", "X", 2), ("Z", "Z", 0)]),
        (Gate::SDag(0), [("X", "Y", 2), ("Y", "X", 0), ("Z", "Z", 0)]),
        (Gate::X(0), [("X", "X", 0), ("Y", "Y", 2), ("Z", "Z", 2)]),
        (Gate::Y(0), [("X", "X", 2), ("Y", "Y", 0), ("Z", "Z", 2)]),
        (Gate::Z(0), [("X", "X", 2), ("Y", "Y", 2), ("Z", "Z", 0)]),
    ];
    for (gate, table) in cases {
        for (from, to, sign) in table {
            assert_eq!(
                propagate(&[gate], from),
                (to.to_string(), sign),
                "{gate:?} {from}"
            );
        }
    }
}

/// CX, CZ and SWAP on pairs that change a letter or a sign.
#[test]
fn two_gate_conjugation_tables() {
    let cx = [
        ("XI", "XX", 0),
        ("IZ", "ZZ", 0),
        ("YI", "YX", 0),
        ("IY", "ZY", 0),
        ("ZI", "ZI", 0),
        ("IX", "IX", 0),
        ("XZ", "YY", 2),
        ("YY", "XZ", 2),
    ];
    for (from, to, sign) in cx {
        assert_eq!(
            propagate(&[Gate::Cx(0, 1)], from),
            (to.to_string(), sign),
            "CX {from}"
        );
    }
    let cz = [
        ("XI", "XZ", 0),
        ("IX", "ZX", 0),
        ("XX", "YY", 0),
        ("XY", "YX", 2),
        ("YX", "XY", 2),
        ("YY", "XX", 0),
        ("ZY", "IY", 0),
    ];
    for (from, to, sign) in cz {
        assert_eq!(
            propagate(&[Gate::Cz(0, 1)], from),
            (to.to_string(), sign),
            "CZ {from}"
        );
    }
    assert_eq!(propagate(&[Gate::Swap(0, 1)], "XZ"), ("ZX".to_string(), 0));
}

fn identity_tableau(n: usize) -> Tableau<Vec<u64>> {
    Tableau::identity(n, vec![0u64; 4 * n], vec![0u64; 1]).unwrap()
}

/// A Pauli with any phase exponent keeps its phase through the inverse conjugation by the
/// identity tableau, and an odd phase survives the inverse of H.
#[test]
fn conjugate_inverse_keeps_every_phase() {
    for n in [1usize, 2] {
        let t = identity_tableau(n);
        for exponent in 0..4 {
            for first in LETTERS {
                for second in LETTERS {
                    let letters = if n == 1 {
                        vec![first]
                    } else {
                        vec![first, second]
                    };
                    let p = pauli(Phase::from_exponent(exponent), &letters);
                    let mut out = pauli(Phase::ONE, &vec![(false, false); n]);
                    conjugate_inverse(&t, &p, &mut out, &mut [0u64; 2]).unwrap();
                    assert_eq!(out.phase(), p.phase(), "{letters:?} i^{exponent}");
                    assert_eq!(letters_of(&out), letters);
                }
            }
        }
    }
    let mut t = identity_tableau(1);
    apply_h(&mut t, 0).unwrap();
    let p = pauli(Phase::I, &[(true, true)]);
    let mut out = pauli(Phase::ONE, &[(false, false)]);
    conjugate_inverse(&t, &p, &mut out, &mut [0u64; 2]).unwrap();
    assert_eq!(letters_of(&out), [(true, true)]);
    assert_eq!(out.phase(), Phase::from_exponent(3));
}

/// `SQRT_XX` fixes a row that commutes with `XX` and maps a row `P` that anticommutes to
/// `-i XX P` (from `U^2 = XX`), checked on rows of many letter mixes and both qubit orders.
#[test]
fn sqrt_xx_images_of_rows() {
    for (a, b) in [(0usize, 1usize), (1, 0), (2, 0), (1, 2)] {
        let preps: [&Prep<'_>; 5] = [
            &|_| {},
            &|t| apply_s(t, a).unwrap(),
            &|t| {
                apply_cx(t, a, b).unwrap();
                apply_s(t, a).unwrap();
            },
            &|t| {
                apply_cx(t, a, b).unwrap();
                apply_s(t, a).unwrap();
                apply_s(t, b).unwrap();
            },
            &|t| {
                apply_cz(t, a, b).unwrap();
                apply_s(t, b).unwrap();
                apply_h(t, a).unwrap();
            },
        ];
        for prep in preps {
            let mut t = identity_tableau(3);
            prep(&mut t);
            let before: Vec<(Vec<(bool, bool)>, u8)> = (0..6)
                .map(|r| {
                    let p = t.row(r).unwrap();
                    (letters_of(&p), p.phase().exponent())
                })
                .collect();
            apply_sqrt_xx(&mut t, a, b).unwrap();
            for (r, (letters, sign)) in before.iter().enumerate() {
                let anti = u8::from(letters[a].1 ^ letters[b].1);
                let mut want = letters.clone();
                let mut exponent = u32::from(*sign);
                if anti == 1 {
                    exponent += 3;
                    for q in [a, b] {
                        // X times the letter: I -> X, X -> I, Y -> iZ, Z -> -iY.
                        let (l, e) = match index(letters[q]) {
                            0 => (1, 0),
                            1 => (0, 0),
                            2 => (3, 1),
                            _ => (2, 3),
                        };
                        want[q] = LETTERS[l];
                        exponent += e;
                    }
                }
                let got = t.row(r).unwrap();
                assert_eq!(letters_of(&got), want, "a={a} b={b} row {r}");
                assert_eq!(
                    u32::from(got.phase().exponent()),
                    exponent % 4,
                    "a={a} b={b} row {r}"
                );
            }
        }
    }
}
