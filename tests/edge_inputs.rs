//! Edge inputs: the smallest, the largest and the limit values of each whole number argument of each plain
//! function, and wrong lengths. The crate has no floating point, so there is no NaN case. The result is an
//! error or a value, never a panic. The message names the function.
//!
// Functions that take no number and have no failure path are in the `plain_api.rs` pins only; these are named
// here so that `api_names.rs` finds them: n x z bits signs view phase exponent is_real conj from_bits
// from_exponent identity inverse tableau row support weight commutes letter product version error_kind
// error_kind_name.

// not here: error_kind: C library only; it maps an Error to a number, tested in capi/.
// not here: error_kind_name: C library only; it gives a text, tested in capi/.
// not here: version: C library only; it gives a text, tested in capi/.
// not here: state_apply_gate: the C name of state::apply_gate, in the pins as apply_gate.
// not here: state_apply_circuit: the C name of state::apply_circuit, in the pins as apply_circuit.
// not here: tableau_identity: the C name of Tableau::identity, in the pins as identity.
// not here: tableau_row: the C name of Tableau::row, in the pins as row.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_pauli::circuit::{
    cancel_inverse_pairs, invert_circuit, propagate_pauli, propagate_pauli_back,
};
use ricemath_pauli::inverse::conjugate_inverse;
use ricemath_pauli::random::{random_pauli, random_pauli_nonidentity};
use ricemath_pauli::single::{apply_sqrt_x, apply_sqrt_x_dag, apply_sqrt_y, apply_sqrt_y_dag};
use ricemath_pauli::state::{
    canonical_rows_len, expectation, measure_pauli, measure_z, reset_z, stabilizer_canonical_form,
    state_work_len, states_equal, zero_state,
};
use ricemath_pauli::synthesis::{pauli_to_z_bound, pauli_to_z_circuit};
use ricemath_pauli::text::{parse_pauli_reversed, parse_pauli_sparse};
use ricemath_pauli::two::{
    apply_cy, apply_iswap, apply_iswap_dag, apply_sqrt_xx, apply_sqrt_xx_dag, apply_sqrt_yy,
    apply_sqrt_yy_dag, apply_sqrt_zz, apply_sqrt_zz_dag,
};
use ricemath_pauli::*;
use std::panic::catch_unwind;

/// Whole numbers for a count or an index: zero, the word limits, the qubit limit and the largest value.
const SPECIAL: [usize; 10] = [
    0,
    1,
    2,
    63,
    64,
    65,
    MAX_QUBITS,
    MAX_QUBITS + 1,
    usize::MAX / 2,
    usize::MAX,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[usize], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [usize; N],
    call: impl Fn([usize; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// A tableau of 3 qubits in the identity, given to the call.
fn on3<R>(f: impl FnOnce(&mut Tableau<&mut [u64]>) -> Result<R, Error>) -> Result<R, Error> {
    let (mut bits, mut signs) = ([0u64; 12], [0u64; 1]);
    let mut t = Tableau::identity(3, &mut bits[..], &mut signs[..])?;
    f(&mut t)
}

fn on_state<R>(
    n: usize,
    f: impl FnOnce(&mut state::State<&mut [u64]>, &mut [u64]) -> Result<R, Error>,
) -> Result<R, Error> {
    let (mut bits, mut signs) = ([0u64; 12], [0u64; 1]);
    let mut s = zero_state(n, &mut bits[..], &mut signs[..])?;
    f(&mut s, &mut [0u64; 4])
}

fn on_pauli<R>(f: impl FnOnce(&mut Pauli<&mut [u64]>) -> Result<R, Error>) -> Result<R, Error> {
    let (mut x, mut z) = ([0u64; 1], [0u64; 1]);
    let mut p = Pauli::identity(3, &mut x[..], &mut z[..])?;
    f(&mut p)
}

#[test]
fn counts_and_sizes() {
    sweeps! {
        // name(argument = good value, ...) => call;
        words(n = 3) => Ok::<_, Error>(words(n));
        tableau_bits_len(n = 3) => tableau_bits_len(n);
        tableau_signs_len(n = 3) => tableau_signs_len(n);
        synthesis_bound(n = 3) => synthesis_bound(n);
        pauli_to_z_bound(n = 3) => pauli_to_z_bound(n);
        state_work_len(n = 3) => state_work_len(n);
        canonical_rows_len(n = 3) => canonical_rows_len(n);
        is_symplectic(n = 1) => is_symplectic(n, &[1, 0, 0, 1]);
        tableau_new(n = 1) => Tableau::new(n, vec![1u64, 0, 0, 1], vec![0u64; 1]).map(|_| ());
        tableau_identity(n = 3) => Tableau::identity(n, vec![0u64; 12], vec![0u64; 1]).map(|_| ());
        pauli_new(n = 3) => Pauli::new(n, Phase::from_exponent(0), [1u64], [0u64]).map(|_| ());
        pauli_identity(n = 3) => Pauli::identity(n, [0u64], [0u64]).map(|_| ());
        zero_state(n = 3) => zero_state(n, vec![0u64; 12], vec![0u64; 1]).map(|_| ());
        parse_pauli_sparse(n = 3) => {
            let (mut x, mut z) = ([0u64; 1], [0u64; 1]);
            parse_pauli_sparse("+X0*Z2", n, &mut x, &mut z).map(|_| ())
        };
        phase_from_exponent(k = 1) => Ok::<_, Error>(Phase::from_exponent(u32::try_from(k).unwrap_or(u32::MAX)).exponent());
    }
}

#[test]
fn qubit_indices_of_gates() {
    sweeps! {
        apply_h(q = 1) => on3(|t| apply_h(t, q));
        apply_s(q = 1) => on3(|t| apply_s(t, q));
        apply_s_dag(q = 1) => on3(|t| apply_s_dag(t, q));
        apply_x(q = 1) => on3(|t| apply_x(t, q));
        apply_y(q = 1) => on3(|t| apply_y(t, q));
        apply_z(q = 1) => on3(|t| apply_z(t, q));
        apply_sqrt_x(q = 1) => on3(|t| apply_sqrt_x(t, q));
        apply_sqrt_x_dag(q = 1) => on3(|t| apply_sqrt_x_dag(t, q));
        apply_sqrt_y(q = 1) => on3(|t| apply_sqrt_y(t, q));
        apply_sqrt_y_dag(q = 1) => on3(|t| apply_sqrt_y_dag(t, q));
        apply_cx(a = 0, b = 1) => on3(|t| apply_cx(t, a, b));
        apply_cz(a = 0, b = 1) => on3(|t| apply_cz(t, a, b));
        apply_swap(a = 0, b = 1) => on3(|t| apply_swap(t, a, b));
        apply_cy(a = 0, b = 1) => on3(|t| apply_cy(t, a, b));
        apply_iswap(a = 0, b = 1) => on3(|t| apply_iswap(t, a, b));
        apply_iswap_dag(a = 0, b = 1) => on3(|t| apply_iswap_dag(t, a, b));
        apply_sqrt_xx(a = 0, b = 1) => on3(|t| apply_sqrt_xx(t, a, b));
        apply_sqrt_xx_dag(a = 0, b = 1) => on3(|t| apply_sqrt_xx_dag(t, a, b));
        apply_sqrt_yy(a = 0, b = 1) => on3(|t| apply_sqrt_yy(t, a, b));
        apply_sqrt_yy_dag(a = 0, b = 1) => on3(|t| apply_sqrt_yy_dag(t, a, b));
        apply_sqrt_zz(a = 0, b = 1) => on3(|t| apply_sqrt_zz(t, a, b));
        apply_sqrt_zz_dag(a = 0, b = 1) => on3(|t| apply_sqrt_zz_dag(t, a, b));
        apply_gate(a = 0, b = 1) => on3(|t| apply_gate(t, Gate::Cx(a, b)));
        apply_circuit(a = 0, b = 1) => on3(|t| apply_circuit(t, &[Gate::H(a), Gate::Swap(a, b)]));
        gate_check(a = 0, b = 1, n = 3) => Gate::Cz(a, b).check(n);
        invert_circuit(a = 0, b = 1, n = 3) => invert_circuit(n, &[Gate::Cx(a, b)], &mut [Gate::H(0)]);
        cancel_inverse_pairs(a = 0, b = 1, n = 3) => cancel_inverse_pairs(n, &mut [Gate::Cx(a, b), Gate::Cx(a, b)]);
        propagate_pauli(a = 0, b = 1) => on_pauli(|p| propagate_pauli(&[Gate::Cx(a, b)], p));
        propagate_pauli_back(a = 0, b = 1) => on_pauli(|p| propagate_pauli_back(&[Gate::Cx(a, b)], p));
    }
}

#[test]
fn qubit_indices_of_paulis_and_states() {
    sweeps! {
        letter(q = 1) => on_pauli(|p| p.letter(q));
        set_letter(q = 1) => on_pauli(|p| p.set_letter(q, Letter::Y));
        tableau_row(r = 1) => on3(|t| t.row(r).map(|_| ()));
        measure_z(q = 1) => on_state(3, |s, w| measure_z(s, q, true, w));
        reset_z(q = 1) => on_state(3, |s, w| reset_z(s, q, true, w));
        state_n(n = 3) => on_state(n, |s, w| {
            let (mut x, mut z) = ([0u64; 1], [0u64; 1]);
            let p = Pauli::identity(3, &mut x[..], &mut z[..])?;
            measure_pauli(s, &p, true, w)?;
            expectation(s, &p, w)
        });
        pauli_to_z_circuit(n = 3) => on_pauli(|p| {
            p.set_letter(0, Letter::X)?;
            let mut g = vec![Gate::H(0); n.min(100) * 3];
            pauli_to_z_circuit(p, &mut g)
        });
    }
}

/// Lengths that are empty, too short or too long for each function that takes a list.
#[test]
fn empty_lists_and_wrong_lengths() {
    for len in [0usize, 1, 2, 3, 4, 5, 13, 100] {
        let name = format!("lengths {len}");
        let a = [len];
        run(&name, &a, || {
            let (mut x, mut z) = (vec![0u64; len], vec![0u64; len]);
            parse_pauli("+XYZ", &mut x, &mut z).map(|_| ())
        });
        run(&name, &a, || {
            let (mut x, mut z) = (vec![0u64; len], vec![0u64; len]);
            parse_pauli_reversed("+XYZ", &mut x, &mut z).map(|_| ())
        });
        run(&name, &a, || {
            let (mut bits, mut signs) = (vec![0u64; len], vec![0u64; len]);
            parse_tableau("+X,+Z", &mut bits, &mut signs).map(|_| ())
        });
        run(&name, &a, || {
            Tableau::new(1, vec![0u64; len], vec![0u64; len]).map(|_| ())
        });
        run(&name, &a, || is_symplectic(1, &vec![1u64; len]));
        run(&name, &a, || {
            on3(|t| {
                let mut out = vec![Gate::H(0); len];
                invert_circuit(3, &[Gate::H(0), Gate::S(1)], &mut out)?;
                let mut g = vec![Gate::H(0); len];
                synthesize(
                    t,
                    &mut Tableau::identity(3, vec![0u64; 12], vec![0u64; 1])?,
                    &mut g,
                )
            })
        });
        run(&name, &a, || {
            on3(|t| {
                let (mut x, mut z) = (vec![0u64; len], vec![0u64; len]);
                let mut out = Pauli::identity(3, &mut x[..], &mut z[..])?;
                let p = Pauli::identity(3, [0u64], [0u64])?;
                conjugate(t, &p, &mut out)?;
                conjugate_inverse(t, &p, &mut out, &mut vec![0u64; len])?;
                random_pauli(&mut out, &mut || 7)?;
                random_pauli_nonidentity(&mut out, &mut || 7)
            })
        });
    }
}

#[test]
fn short_lists_for_states_and_products() {
    for len in [0usize, 1, 2, 3, 4, 5, 13, 100] {
        let name = format!("lengths {len}");
        let a = [len];
        run(&name, &a, || {
            on_state(3, |s, _| {
                let p = Pauli::identity(3, [0u64], [0u64])?;
                let mut work = vec![0u64; len];
                measure_z(s, 0, false, &mut work)?;
                measure_pauli(s, &p, false, &mut work)?;
                expectation(s, &p, &mut work)?;
                reset_z(s, 0, false, &mut work)?;
                let (mut rows, mut signs) = (vec![0u64; len], vec![0u64; len]);
                stabilizer_canonical_form(s, &mut rows, &mut signs)?;
                states_equal(s, s, &mut work)
            })
        });
        run(&name, &a, || {
            on_pauli(|p| {
                let mut g = vec![Gate::H(0); len];
                pauli_to_z_circuit(p, &mut g)
            })
        });
        run(&name, &a, || {
            let (mut x, mut z) = (vec![0u64; len], vec![0u64; len]);
            let mut out = Pauli::identity(3, &mut x[..], &mut z[..])?;
            let p = Pauli::identity(3, [0u64], [0u64])?;
            product(&p, &p, &mut out)
        });
        run(&name, &a, || {
            let (mut x, mut z) = ([0u64; 1], [0u64; 1]);
            let p = Pauli::identity(len.max(1), vec![0u64; len], vec![0u64; len])?;
            let q = Pauli::identity(3, &mut x[..], &mut z[..])?;
            // The sizes differ for most `len`: the answer is an error, not a panic.
            let _ = weight(&p);
            let _ = support(&p).count();
            symplectic_inner_product(&p, &q)?;
            commutes(&p, &q)
        });
        run(&name, &a, || {
            on3(|t| {
                let mut out = Tableau::identity(len.max(1), vec![0u64; len], vec![0u64; len])?;
                inverse(t, &mut out)?;
                compose(t, t, &mut out)
            })
        });
        run(&name, &a, || {
            let mut s = String::new();
            let _ = write_pauli(&Pauli::identity(3, [0u64], [0u64])?, &mut s);
            Ok::<_, Error>(s.len())
        });
    }
}

#[test]
fn text_edges() {
    let words: [&str; 10] = [
        "",
        "+",
        "-",
        "+i",
        "-i",
        "I",
        "+X0*Y0",
        "+X99999999999999999999",
        "+\u{1F600}",
        "+XYZ+",
    ];
    for s in words {
        for n in SPECIAL {
            run("parse_pauli_sparse", &[n], || {
                let (mut x, mut z) = ([0u64; 2], [0u64; 2]);
                parse_pauli_sparse(s, n, &mut x, &mut z).map(|_| ())
            });
        }
        run("parse_pauli", &[], || {
            let (mut x, mut z) = ([0u64; 2], [0u64; 2]);
            parse_pauli(s, &mut x, &mut z).map(|_| ())
        });
        run("parse_pauli_reversed", &[], || {
            let (mut x, mut z) = ([0u64; 2], [0u64; 2]);
            parse_pauli_reversed(s, &mut x, &mut z).map(|_| ())
        });
        run("parse_tableau", &[], || {
            let (mut b, mut g) = ([0u64; 32], [0u64; 2]);
            parse_tableau(s, &mut b, &mut g).map(|_| ())
        });
    }
}

/// A writer that fails after `left` characters: a failing writer gives an error, not a panic.
struct Short(usize);

impl core::fmt::Write for Short {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.0 = self.0.checked_sub(s.len()).ok_or(core::fmt::Error)?;
        Ok(())
    }
}

#[test]
fn writers_phases_and_constant_sources() {
    for left in [0usize, 1, 2, 3, 5, 100] {
        run("write_pauli", &[left], || {
            on_pauli(|p| {
                p.set_phase(Phase::from_exponent(3));
                text::write_pauli_sparse(p, &mut Short(left)).map_err(|_| Error::NotSymplectic)?;
                text::write_pauli_reversed(p, &mut Short(left))
                    .map_err(|_| Error::NotSymplectic)?;
                write_pauli(p, &mut Short(left)).map_err(|_| Error::NotSymplectic)
            })
        });
        run("write_tableau", &[left], || {
            on3(|t| write_tableau(t, &mut Short(left)).map_err(|_| Error::NotSymplectic))
        });
    }
    // A constant source can use up the draws; the answer is an error, not a loop or a panic.
    for word in [0u64, 1, u64::MAX] {
        run("random_clifford", &[], || {
            on3(|t| random_clifford(t, &mut || word))
        });
    }
}
