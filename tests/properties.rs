//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.
//! The crate is exact (no floating point), so each law holds with no tolerance.

use ricemath_pauli::circuit::{
    cancel_inverse_pairs, invert_circuit, propagate_pauli, propagate_pauli_back,
};
use ricemath_pauli::inverse::conjugate_inverse;
use ricemath_pauli::random::{random_pauli, random_pauli_nonidentity};
use ricemath_pauli::single::{apply_sqrt_x, apply_sqrt_y, apply_sqrt_y_dag};
use ricemath_pauli::state::{expectation, measure_z, state_work_len, zero_state};
use ricemath_pauli::text::{parse_pauli_reversed, parse_pauli_sparse, write_pauli_reversed};
use ricemath_pauli::two::apply_iswap;
use ricemath_pauli::*;

const CASES: u32 = 2000;

/// The splitmix64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    fn word(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A whole number in `low..high`.
    fn below(&mut self, low: usize, high: usize) -> usize {
        low + usize::try_from(self.word() % u64::try_from(high - low).unwrap()).unwrap()
    }
}

/// Runs a check `CASES` times with the generator of the test.
fn law(seed: u64, check: impl Fn(&mut Random)) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(&mut random);
    }
}

/// A random tableau: its qubit count, bits and signs.
fn clifford(r: &mut Random, low: usize, high: usize) -> (usize, Vec<u64>, Vec<u64>) {
    let n = r.below(low, high);
    let mut bits = vec![0; tableau_bits_len(n).unwrap()];
    let mut signs = vec![0; tableau_signs_len(n).unwrap()];
    let mut t = Tableau::identity(n, &mut bits[..], &mut signs[..]).unwrap();
    random_clifford(&mut t, &mut || r.word()).unwrap();
    (n, bits, signs)
}

fn tab(n: usize, bits: &[u64], signs: &[u64]) -> Tableau<Vec<u64>> {
    Tableau::new(n, bits.to_vec(), signs.to_vec()).unwrap()
}

fn identity(n: usize) -> Tableau<Vec<u64>> {
    Tableau::identity(
        n,
        vec![0; tableau_bits_len(n).unwrap()],
        vec![0; tableau_signs_len(n).unwrap()],
    )
    .unwrap()
}

/// A random Pauli of `n` qubits.
fn pauli(r: &mut Random, n: usize) -> Pauli<Vec<u64>> {
    let mut p = Pauli::identity(n, vec![0; words(n)], vec![0; words(n)]).unwrap();
    random_pauli(&mut p, &mut || r.word()).unwrap();
    p
}

fn same<A: AsRef<[u64]>, B: AsRef<[u64]>>(a: &Pauli<A>, b: &Pauli<B>) -> bool {
    a.phase() == b.phase() && a.x() == b.x() && a.z() == b.z()
}

fn gates(r: &mut Random, n: usize, len: usize) -> Vec<Gate> {
    (0..len)
        .map(|_| {
            let (a, b) = (r.below(0, n), r.below(0, n));
            let b = if a == b { (a + 1) % n } else { b };
            match r.below(0, if n > 1 { 9 } else { 6 }) {
                0 => Gate::H(a),
                1 => Gate::S(a),
                2 => Gate::SDag(a),
                3 => Gate::X(a),
                4 => Gate::Y(a),
                5 => Gate::Z(a),
                6 => Gate::Cx(a, b),
                7 => Gate::Cz(a, b),
                _ => Gate::Swap(a, b),
            }
        })
        .collect()
}

#[test]
fn a_clifford_times_its_inverse_is_the_identity() {
    law(11, |r| {
        let (n, bits, signs) = clifford(r, 1, 7);
        let t = tab(n, &bits, &signs);
        assert!(is_symplectic(n, &bits).unwrap());
        let mut inv = identity(n);
        inverse(&t, &mut inv).unwrap();
        let mut out = identity(n);
        compose(&t, &inv, &mut out).unwrap();
        let id = identity(n);
        assert_eq!(
            (out.bits(), out.signs()),
            (id.bits(), id.signs()),
            "n = {n}"
        );
    });
}

#[test]
fn synthesis_round_trips_and_the_inverse_circuit_undoes_it() {
    law(12, |r| {
        let (n, bits, signs) = clifford(r, 1, 6);
        let t = tab(n, &bits, &signs);
        let mut work = identity(n);
        let mut g = vec![Gate::H(0); synthesis_bound(n).unwrap()];
        let m = synthesize(&t, &mut work, &mut g).unwrap();
        assert!(m <= g.len());
        let mut built = identity(n);
        apply_circuit(&mut built, &g[..m]).unwrap();
        assert_eq!(
            (built.bits(), built.signs()),
            (t.bits(), t.signs()),
            "n = {n}"
        );
        let mut back = vec![Gate::H(0); m];
        invert_circuit(n, &g[..m], &mut back).unwrap();
        apply_circuit(&mut built, &back).unwrap();
        let id = identity(n);
        assert_eq!((built.bits(), built.signs()), (id.bits(), id.signs()));
    });
}

#[test]
fn conjugation_keeps_products_and_commutation() {
    law(13, |r| {
        let (n, bits, signs) = clifford(r, 1, 8);
        let t = tab(n, &bits, &signs);
        let (p, q) = (pauli(r, n), pauli(r, n));
        let mut pq = pauli(r, n);
        product(&p, &q, &mut pq).unwrap();
        let (mut cp, mut cq, mut cpq) = (pauli(r, n), pauli(r, n), pauli(r, n));
        conjugate(&t, &p, &mut cp).unwrap();
        conjugate(&t, &q, &mut cq).unwrap();
        conjugate(&t, &pq, &mut cpq).unwrap();
        let mut product_of_images = pauli(r, n);
        product(&cp, &cq, &mut product_of_images).unwrap();
        assert!(same(&cpq, &product_of_images), "n = {n}");
        assert_eq!(commutes(&p, &q).unwrap(), commutes(&cp, &cq).unwrap());
        // The inverse tableau undoes the conjugation.
        let mut inv = identity(n);
        inverse(&t, &mut inv).unwrap();
        let mut back = pauli(r, n);
        conjugate(&inv, &cp, &mut back).unwrap();
        assert!(same(&back, &p));
        let mut work = vec![0; 4 * words(n)];
        let mut direct = pauli(r, n);
        conjugate_inverse(&t, &cp, &mut direct, &mut work).unwrap();
        assert!(same(&direct, &p));
    });
}

#[test]
fn products_commute_by_the_inner_product_and_square_to_a_phase() {
    law(14, |r| {
        let n = r.below(1, 130);
        let (p, q) = (pauli(r, n), pauli(r, n));
        let inner = symplectic_inner_product(&p, &q).unwrap();
        assert_eq!(inner, symplectic_inner_product(&q, &p).unwrap(), "symmetry");
        assert_eq!(commutes(&p, &q).unwrap(), inner == 0);
        let mut square = pauli(r, n);
        product(&p, &p, &mut square).unwrap();
        assert_eq!(weight(&square), 0);
        assert_eq!(weight(&p), support(&p).count());
        let (mut ab, mut ba) = (pauli(r, n), pauli(r, n));
        product(&p, &q, &mut ab).unwrap();
        product(&q, &p, &mut ba).unwrap();
        assert_eq!((ab.x(), ab.z()), (ba.x(), ba.z()));
        // `pq = (-1)^inner qp`: the phases differ by 2 when the strings anticommute.
        let shift = (ab.phase().exponent() + 4 - ba.phase().exponent()) % 4;
        assert_eq!(shift, 2 * inner);
    });
}

#[test]
fn text_forms_round_trip() {
    law(15, |r| {
        let n = r.below(1, 100);
        let p = pauli(r, n);
        let mut s = String::new();
        write_pauli(&p, &mut s).unwrap();
        let (mut x, mut z) = (vec![0; words(n)], vec![0; words(n)]);
        assert!(same(&parse_pauli(&s, &mut x, &mut z).unwrap(), &p), "{s}");
        let mut s = String::new();
        text::write_pauli_sparse(&p, &mut s).unwrap();
        let (mut x, mut z) = (vec![0; words(n)], vec![0; words(n)]);
        if weight(&p) > 0 {
            assert!(
                same(&parse_pauli_sparse(&s, n, &mut x, &mut z).unwrap(), &p),
                "{s}"
            );
        }
        let mut s = String::new();
        write_pauli_reversed(&p, &mut s).unwrap();
        let (mut x, mut z) = (vec![0; words(n)], vec![0; words(n)]);
        assert!(
            same(&parse_pauli_reversed(&s, &mut x, &mut z).unwrap(), &p),
            "{s}"
        );
    });
}

#[test]
fn tableau_text_round_trips() {
    law(16, |r| {
        let (n, bits, signs) = clifford(r, 1, 6);
        let t = tab(n, &bits, &signs);
        let mut s = String::new();
        write_tableau(&t, &mut s).unwrap();
        let (mut b, mut g) = (
            vec![0; tableau_bits_len(n).unwrap()],
            vec![0; tableau_signs_len(n).unwrap()],
        );
        let back = parse_tableau(&s, &mut b, &mut g).unwrap();
        assert_eq!((back.bits(), back.signs()), (t.bits(), t.signs()), "{s}");
    });
}

#[test]
fn gate_identities_hold() {
    law(17, |r| {
        let (n, bits, signs) = clifford(r, 2, 6);
        let start = tab(n, &bits, &signs);
        let (a, b) = (r.below(0, n), r.below(0, n));
        let b = if a == b { (a + 1) % n } else { b };
        let run = |f: &dyn Fn(&mut Tableau<Vec<u64>>)| {
            let mut t = start.clone();
            f(&mut t);
            (t.bits().to_vec(), t.signs().to_vec())
        };
        let base = (start.bits().to_vec(), start.signs().to_vec());
        assert_eq!(
            run(&|t| {
                apply_h(t, a).unwrap();
                apply_h(t, a).unwrap();
            }),
            base,
            "H H"
        );
        assert_eq!(
            run(&|t| {
                for _ in 0..4 {
                    apply_s(t, a).unwrap();
                }
            }),
            base,
            "S^4"
        );
        assert_eq!(
            run(&|t| {
                apply_s(t, a).unwrap();
                apply_s_dag(t, a).unwrap();
            }),
            base,
            "S Sdag"
        );
        assert_eq!(
            run(&|t| {
                apply_cx(t, a, b).unwrap();
                apply_cx(t, a, b).unwrap();
            }),
            base,
            "CX CX"
        );
        assert_eq!(
            run(&|t| {
                apply_cz(t, a, b).unwrap();
                apply_cz(t, b, a).unwrap();
            }),
            base,
            "CZ symmetric"
        );
        assert_eq!(
            run(&|t| {
                apply_swap(t, a, b).unwrap();
                apply_swap(t, b, a).unwrap();
            }),
            base,
            "SWAP SWAP"
        );
    });
}

#[test]
fn square_root_and_two_qubit_identities_hold() {
    law(22, |r| {
        let (n, bits, signs) = clifford(r, 2, 6);
        let start = tab(n, &bits, &signs);
        let (a, b) = (r.below(0, n), r.below(0, n));
        let b = if a == b { (a + 1) % n } else { b };
        let run = |f: &dyn Fn(&mut Tableau<Vec<u64>>)| {
            let mut t = start.clone();
            f(&mut t);
            (t.bits().to_vec(), t.signs().to_vec())
        };
        let base = (start.bits().to_vec(), start.signs().to_vec());
        assert_eq!(
            run(&|t| {
                apply_sqrt_x(t, a).unwrap();
                apply_sqrt_x(t, a).unwrap();
            }),
            run(&|t| apply_x(t, a).unwrap()),
            "sqrt X squared"
        );
        assert_eq!(
            run(&|t| {
                apply_sqrt_y(t, a).unwrap();
                apply_sqrt_y_dag(t, a).unwrap();
            }),
            base,
            "sqrt Y"
        );
        assert_eq!(
            run(&|t| {
                apply_x(t, a).unwrap();
                apply_z(t, a).unwrap();
            }),
            run(&|t| {
                apply_z(t, a).unwrap();
                apply_x(t, a).unwrap();
                apply_y(t, a).unwrap();
                apply_y(t, a).unwrap();
            }),
            "XZ is ZX up to the sign of both"
        );
        assert_eq!(
            run(&|t| apply_swap(t, a, b).unwrap()),
            run(&|t| {
                apply_cx(t, a, b).unwrap();
                apply_cx(t, b, a).unwrap();
                apply_cx(t, a, b).unwrap();
            }),
            "SWAP is three CX"
        );
        assert_eq!(
            run(&|t| {
                apply_iswap(t, a, b).unwrap();
                apply_iswap(t, a, b).unwrap();
                apply_iswap(t, a, b).unwrap();
                apply_iswap(t, a, b).unwrap();
            }),
            base,
            "iSWAP^4"
        );
    });
}

#[test]
fn a_circuit_and_its_back_propagation_agree() {
    law(18, |r| {
        let n = r.below(1, 6);
        let g = gates(r, n, 12);
        let mut inv = vec![Gate::H(0); g.len()];
        invert_circuit(n, &g, &mut inv).unwrap();
        for (x, y) in g.iter().zip(inv.iter().rev()) {
            assert_eq!(x.inverse(), *y);
            assert_eq!(y.inverse(), *x);
        }
        let p = pauli(r, n);
        let mut q = p.clone();
        propagate_pauli(&g, &mut q).unwrap();
        propagate_pauli_back(&g, &mut q).unwrap();
        assert!(same(&p, &q));
        let mut a = identity(n);
        let mut b = identity(n);
        apply_circuit(&mut a, &g).unwrap();
        let mut kept = g.clone();
        let k = cancel_inverse_pairs(n, &mut kept).unwrap();
        apply_circuit(&mut b, &kept[..k]).unwrap();
        assert_eq!(
            (a.bits(), a.signs()),
            (b.bits(), b.signs()),
            "cancel keeps the action"
        );
    });
}

#[test]
fn measuring_twice_gives_the_same_outcome() {
    law(19, |r| {
        let n = r.below(1, 6);
        let mut s = zero_state(
            n,
            vec![0; tableau_bits_len(n).unwrap()],
            vec![0; tableau_signs_len(n).unwrap()],
        )
        .unwrap();
        state::apply_circuit(&mut s, &gates(r, n, 10)).unwrap();
        let mut work = vec![0; state_work_len(n).unwrap()];
        let q = r.below(0, n);
        let first = measure_z(&mut s, q, r.word() & 1 == 1, &mut work).unwrap();
        let second = measure_z(&mut s, q, r.word() & 1 == 1, &mut work).unwrap();
        assert_eq!(first.outcome, second.outcome);
        assert!(!second.random);
        let mut z = Pauli::identity(n, vec![0; words(n)], vec![0; words(n)]).unwrap();
        z.set_letter(q, Letter::Z).unwrap();
        let e = expectation(&s, &z, &mut work).unwrap();
        assert_eq!(e, if first.outcome { -1 } else { 1 });
    });
}

#[test]
fn phases_form_a_cyclic_group() {
    law(20, |r| {
        let k = u32::try_from(r.word() % 1_000_000).unwrap();
        let p = Phase::from_exponent(k);
        assert_eq!(u32::from(p.exponent()), k % 4);
        assert_eq!(p.conj().conj(), p);
        assert_eq!(p * p.conj(), Phase::ONE);
        assert_eq!(p.is_real(), p.exponent() % 2 == 0);
        assert!(Letter::from_bits(r.word() & 1 == 1, r.word() & 1 == 1).bits() <= (true, true));
    });
}

#[test]
fn a_random_nonidentity_pauli_has_weight() {
    law(21, |r| {
        let n = r.below(1, 200);
        let mut p = Pauli::identity(n, vec![0; words(n)], vec![0; words(n)]).unwrap();
        random_pauli_nonidentity(&mut p, &mut || r.word()).unwrap();
        assert!(weight(&p) > 0);
        assert!(support(&p).all(|q| q < n));
    });
}
