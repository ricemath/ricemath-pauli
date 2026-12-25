//! Stabilizer states and measurement: the rows of `data/state_measure.tsv` (dense state vectors,
//! route O), and the route P properties: repeated measurement, Bell and GHZ states, the
//! symplectic structure after 1000 random steps, and one invalid input for each limit.

use ricemath_pauli::state::{
    Measurement, State, apply_circuit, canonical_rows_len, expectation, measure_pauli, measure_z,
    reset_z, stabilizer_canonical_form, state_work_len, states_equal, zero_state,
};
use ricemath_pauli::{
    Error, Gate, Pauli, Phase, Tableau, is_symplectic, tableau_bits_len, tableau_signs_len,
};

const DATA: &str = include_str!("data/state_measure.tsv");

/// Test storage of a state.
struct Owned {
    n: usize,
    bits: Vec<u64>,
    signs: Vec<u64>,
    work: Vec<u64>,
}

impl Owned {
    fn zero(n: usize) -> Self {
        let mut o = Self {
            n,
            bits: vec![9; tableau_bits_len(n).unwrap()],
            signs: vec![9; tableau_signs_len(n).unwrap()],
            work: vec![0; state_work_len(n).unwrap()],
        };
        zero_state(n, &mut o.bits[..], &mut o.signs[..]).unwrap();
        o
    }

    fn state(&mut self) -> State<&mut [u64]> {
        State::from_tableau(Tableau::new(self.n, &mut self.bits[..], &mut self.signs[..]).unwrap())
    }

    fn view(&self) -> State<&[u64]> {
        State::from_tableau(Tableau::new(self.n, &self.bits[..], &self.signs[..]).unwrap())
    }

    fn run(&mut self, gates: &[Gate]) {
        apply_circuit(&mut self.state(), gates).unwrap();
    }

    fn z(&mut self, q: usize, bit: bool) -> Measurement {
        let mut work = std::mem::take(&mut self.work);
        let m = measure_z(&mut self.state(), q, bit, &mut work).unwrap();
        self.work = work;
        m
    }

    /// Text of stabilizer `i`: sign and letters.
    fn stabilizer_text(&self, i: usize) -> String {
        let t = Tableau::new(self.n, &self.bits[..], &self.signs[..]).unwrap();
        let row = t.row(self.n + i).unwrap();
        let mut s = String::from(if row.phase() == Phase::MINUS_ONE {
            "-"
        } else {
            "+"
        });
        for q in 0..self.n {
            s.push(
                match (
                    row.x()[q / 64] >> (q % 64) & 1,
                    row.z()[q / 64] >> (q % 64) & 1,
                ) {
                    (0, 0) => 'I',
                    (1, 0) => 'X',
                    (1, 1) => 'Y',
                    _ => 'Z',
                },
            );
        }
        s
    }

    fn assert_symplectic(&self) {
        assert!(is_symplectic(self.n, &self.bits).unwrap());
        // Every sign is a plain bit: the stabilizer rows are Hermitian by construction.
        let t = Tableau::new(self.n, &self.bits[..], &self.signs[..]).unwrap();
        for r in 0..2 * self.n {
            assert!(t.row(r).unwrap().phase().is_real());
        }
    }
}

fn gates(text: &str) -> Vec<Gate> {
    if text == "-" {
        return Vec::new();
    }
    text.split(';')
        .map(|g| {
            let f: Vec<&str> = g.split(' ').collect();
            let a: usize = f[1].parse().unwrap();
            let b = || f[2].parse::<usize>().unwrap();
            match f[0] {
                "H" => Gate::H(a),
                "S" => Gate::S(a),
                "SDG" => Gate::SDag(a),
                "X" => Gate::X(a),
                "Y" => Gate::Y(a),
                "Z" => Gate::Z(a),
                "CX" => Gate::Cx(a, b()),
                "CZ" => Gate::Cz(a, b()),
                "SWAP" => Gate::Swap(a, b()),
                other => panic!("gate {other}"),
            }
        })
        .collect()
}

/// A Hermitian Pauli string from its text, built here from the letters.
fn pauli_parts(text: &str) -> (usize, Phase, Vec<u64>, Vec<u64>) {
    let (sign, letters) = text.split_at(1);
    let n = letters.len();
    let w = n.div_ceil(64);
    let (mut x, mut z) = (vec![0u64; w], vec![0u64; w]);
    for (q, c) in letters.chars().enumerate() {
        x[q / 64] |= u64::from(c == 'X' || c == 'Y') << (q % 64);
        z[q / 64] |= u64::from(c == 'Z' || c == 'Y') << (q % 64);
    }
    (
        n,
        if sign == "-" {
            Phase::MINUS_ONE
        } else {
            Phase::ONE
        },
        x,
        z,
    )
}

fn text_of_canonical(n: usize, rows: &[u64], signs: &[u64], i: usize) -> String {
    let w = n.div_ceil(64);
    let mut s = String::from(if signs[i / 64] >> (i % 64) & 1 == 1 {
        "-"
    } else {
        "+"
    });
    for q in 0..n {
        let x = rows[2 * w * i + q / 64] >> (q % 64) & 1;
        let z = rows[2 * w * i + w + q / 64] >> (q % 64) & 1;
        s.push(['I', 'X', 'Z', 'Y'][(x + 2 * z) as usize]);
    }
    s
}

fn canonical(o: &Owned) -> (Vec<u64>, Vec<u64>) {
    let (mut rows, mut signs) = (
        vec![0; canonical_rows_len(o.n).unwrap()],
        vec![0; o.n.div_ceil(64)],
    );
    stabilizer_canonical_form(&o.view(), &mut rows, &mut signs).unwrap();
    (rows, signs)
}

#[test]
fn rows_match_dense_vectors() {
    let mut count = 0;
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let (kind, n) = (f[0], f[1].parse::<usize>().unwrap());
        let (arg, bit) = (f[3], f[4] == "1");
        let mut o = Owned::zero(n);
        o.run(&gates(f[2]));
        let group: Vec<&str> = if f[8] == "-" {
            Vec::new()
        } else {
            f[8].split(',').collect()
        };
        let expected = Measurement {
            outcome: f[5] == "1",
            random: f[6] == "1",
        };
        let mut work = vec![0u64; state_work_len(n).unwrap()];
        match kind {
            "z" | "reset" => {
                let q = if kind == "reset" {
                    arg.parse().unwrap()
                } else {
                    arg[1..].find('Z').unwrap()
                };
                let before = Owned {
                    n,
                    bits: o.bits.clone(),
                    signs: o.signs.clone(),
                    work: Vec::new(),
                };
                let m = if kind == "z" {
                    measure_z(&mut o.state(), q, bit, &mut work).unwrap()
                } else {
                    reset_z(&mut o.state(), q, bit, &mut work).unwrap()
                };
                assert_eq!(m, expected, "{line}");
                if kind == "z" && !m.random {
                    assert_eq!(
                        before.bits, o.bits,
                        "a fixed outcome changes nothing: {line}"
                    );
                    assert_eq!(before.signs, o.signs, "{line}");
                }
                if kind == "reset" {
                    assert_eq!(
                        expectation(&o.view(), &pauli_z(n, q), &mut work),
                        Ok(1),
                        "{line}"
                    );
                }
            }
            "pauli" => {
                let (pn, ph, x, z) = pauli_parts(arg);
                let p = Pauli::new(pn, ph, &x[..], &z[..]).unwrap();
                let before = expectation(&o.view(), &p, &mut work).unwrap();
                let m = measure_pauli(&mut o.state(), &p, bit, &mut work).unwrap();
                assert_eq!(m, expected, "{line}");
                assert_eq!(before == 0, m.random, "{line}");
                assert_eq!(
                    expectation(&o.view(), &p, &mut work),
                    Ok(if m.outcome { -1 } else { 1 })
                );
            }
            "expect" => {
                let (pn, ph, x, z) = pauli_parts(arg);
                let p = Pauli::new(pn, ph, &x[..], &z[..]).unwrap();
                let snapshot = (o.bits.clone(), o.signs.clone());
                let e = expectation(&o.view(), &p, &mut work).unwrap();
                assert_eq!(i32::from(e), f[5].parse::<i32>().unwrap(), "{line}");
                assert_eq!(snapshot, (o.bits.clone(), o.signs.clone()));
                continue;
            }
            _ => {}
        }
        o.assert_symplectic();
        for i in 0..n {
            assert!(
                group.contains(&o.stabilizer_text(i).as_str()),
                "{line}: {}",
                o.stabilizer_text(i)
            );
        }
        let (rows, signs) = canonical(&o);
        for i in 0..n {
            assert!(
                group.contains(&text_of_canonical(n, &rows, &signs, i).as_str()),
                "{line}"
            );
        }
        count += 1;
    }
    assert_eq!(count, 1281);
}

fn pauli_z(n: usize, q: usize) -> Pauli<Vec<u64>> {
    let w = n.div_ceil(64);
    let mut z = vec![0u64; w];
    z[q / 64] |= 1 << (q % 64);
    Pauli::new(n, Phase::ONE, vec![0u64; w], z).unwrap()
}

#[test]
fn repeated_measurement_is_fixed_and_equal() {
    for n in [1usize, 3, 66] {
        for bit in [false, true] {
            let mut o = Owned::zero(n);
            let mut c = vec![Gate::H(0)];
            c.extend((1..n).map(|q| Gate::Cx(q - 1, q)));
            o.run(&c);
            let first = o.z(n - 1, bit);
            assert!(first.random && first.outcome == bit);
            for q in 0..n {
                let again = o.z(q, !bit);
                assert_eq!(
                    again,
                    Measurement {
                        outcome: bit,
                        random: false
                    }
                );
            }
            o.assert_symplectic();
        }
    }
}

#[test]
fn bell_and_ghz_stabilizers() {
    let mut bell = Owned::zero(2);
    bell.run(&[Gate::H(0), Gate::Cx(0, 1)]);
    let (rows, signs) = canonical(&bell);
    assert_eq!(text_of_canonical(2, &rows, &signs, 0), "+XX");
    assert_eq!(text_of_canonical(2, &rows, &signs, 1), "+ZZ");
    let mut ghz = Owned::zero(3);
    ghz.run(&[Gate::H(0), Gate::Cx(0, 1), Gate::Cx(1, 2)]);
    let (rows, signs) = canonical(&ghz);
    let got: Vec<String> = (0..3)
        .map(|i| text_of_canonical(3, &rows, &signs, i))
        .collect();
    assert_eq!(got, ["+XXX", "+ZIZ", "+IZZ"]);
    let m = ghz.z(1, true);
    assert_eq!(
        m,
        Measurement {
            outcome: true,
            random: true
        }
    );
    assert_eq!(
        ghz.z(0, false),
        Measurement {
            outcome: true,
            random: false
        }
    );
    assert_eq!(
        ghz.z(2, false),
        Measurement {
            outcome: true,
            random: false
        }
    );
}

#[test]
fn equal_states_and_canonical_form() {
    let mut a = Owned::zero(3);
    let mut b = Owned::zero(3);
    a.run(&[Gate::H(0), Gate::Cx(0, 1)]);
    b.run(&[
        Gate::H(1),
        Gate::Cx(1, 0),
        Gate::X(2),
        Gate::X(2),
        Gate::Swap(0, 1),
    ]);
    let mut work = vec![0u64; state_work_len(3).unwrap()];
    assert_eq!(states_equal(&a.view(), &b.view(), &mut work), Ok(true));
    assert_eq!(canonical(&a), canonical(&b));
    b.run(&[Gate::Z(0)]);
    assert_eq!(states_equal(&a.view(), &b.view(), &mut work), Ok(false));
    assert_ne!(canonical(&a), canonical(&b));
    // Same random measurement with different bits gives different states.
    let (mut c, mut d) = (Owned::zero(2), Owned::zero(2));
    c.run(&[Gate::H(0)]);
    d.run(&[Gate::H(0)]);
    c.z(0, false);
    d.z(0, true);
    let mut work = vec![0u64; state_work_len(2).unwrap()];
    assert_eq!(states_equal(&c.view(), &d.view(), &mut work), Ok(false));
    assert_ne!(canonical(&c), canonical(&d));
}

/// A xorshift generator of the test.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, m: usize) -> usize {
        (self.next() % m as u64) as usize
    }
}

#[test]
fn rows_keep_commutation_after_1000_random_steps() {
    for (n, seed) in [(5usize, 1u64), (70, 2)] {
        let mut o = Owned::zero(n);
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ seed);
        for step in 0..1000 {
            match rng.below(5) {
                0 => o.run(&[Gate::H(rng.below(n))]),
                1 => o.run(&[Gate::S(rng.below(n))]),
                2 => {
                    let a = rng.below(n);
                    let b = (a + 1 + rng.below(n - 1)) % n;
                    o.run(&[Gate::Cx(a, b)]);
                }
                3 => {
                    let q = rng.below(n);
                    let bit = rng.next() & 1 == 1;
                    o.z(q, bit);
                    assert_eq!(o.z(q, !bit).random, false);
                }
                _ => {
                    let q = rng.below(n);
                    let mut work = std::mem::take(&mut o.work);
                    reset_z(&mut o.state(), q, rng.next() & 1 == 1, &mut work).unwrap();
                    o.work = work;
                }
            }
            if step % 10 == 9 || n == 5 {
                o.assert_symplectic();
            }
        }
    }
}

#[test]
fn invalid_inputs() {
    let mut o = Owned::zero(2);
    let mut work = vec![0u64; 4 * 1];
    let bad_qubit = Err(Error::InvalidInput {
        name: "qubit",
        reason: "the qubit index must be less than the number of qubits",
    });
    assert_eq!(measure_z(&mut o.state(), 2, false, &mut work), bad_qubit);
    assert_eq!(reset_z(&mut o.state(), 2, false, &mut work), bad_qubit);
    assert_eq!(
        measure_z(&mut o.state(), 0, false, &mut work[..3]),
        Err(Error::BufferTooSmall {
            needed: 4,
            found: 3
        })
    );
    let (pn, _, x, z) = pauli_parts("+XX");
    let p_i = Pauli::new(pn, Phase::I, &x[..], &z[..]).unwrap();
    assert!(matches!(
        measure_pauli(&mut o.state(), &p_i, false, &mut work),
        Err(Error::InvalidInput { name: "pauli", .. })
    ));
    assert!(matches!(
        expectation(&o.view(), &p_i, &mut work),
        Err(Error::InvalidInput { name: "pauli", .. })
    ));
    let (_, _, x3, z3) = pauli_parts("+XXX");
    let p3 = Pauli::new(3, Phase::ONE, &x3[..], &z3[..]).unwrap();
    assert!(matches!(
        measure_pauli(&mut o.state(), &p3, false, &mut work),
        Err(Error::SizeMismatch {
            name: "pauli",
            expected: 2,
            found: 3
        })
    ));
    assert!(matches!(
        zero_state(0, &mut [0u64; 4][..], &mut [0u64][..]),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        zero_state(1, &mut [0u64; 3][..], &mut [0u64][..]),
        Err(Error::SizeMismatch { name: "bits", .. })
    ));
    assert!(state_work_len(0).is_err() && canonical_rows_len(16385).is_err());
    let (mut rows, mut signs) = ([0u64; 3], [0u64; 1]);
    assert!(matches!(
        stabilizer_canonical_form(&o.view(), &mut rows, &mut signs),
        Err(Error::SizeMismatch { name: "rows", .. })
    ));
    let (mut rows, mut signs) = ([0u64; 4], [0u64; 2]);
    assert!(matches!(
        stabilizer_canonical_form(&o.view(), &mut rows, &mut signs),
        Err(Error::SizeMismatch { name: "signs", .. })
    ));
    let one = Owned::zero(1);
    assert!(matches!(
        states_equal(&o.view(), &one.view(), &mut work),
        Err(Error::SizeMismatch { name: "b", .. })
    ));
    assert!(matches!(
        apply_circuit(&mut o.state(), &[Gate::H(0), Gate::H(2)]),
        Err(Error::InvalidInput { name: "gate", .. })
    ));
}
