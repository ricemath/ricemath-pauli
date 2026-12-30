//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! The text of a result is exact: the crate has no floating point, so the same input gives the same bits.
//! The gate runs this test on each processor it builds for. After a wanted change run it with `WRITE_PINS=1`.

// not here: error_kind: C library only; it maps an Error to a number, tested in capi/.
// not here: error_kind_name: C library only; it gives a text, tested in capi/.
// not here: version: C library only; it gives a text, tested in capi/.
// not here: state_apply_gate: the C name of state::apply_gate, in the pins as apply_gate.
// not here: state_apply_circuit: the C name of state::apply_circuit, in the pins as apply_circuit.
// not here: tableau_identity: the C name of Tableau::identity, in the pins as identity.
// not here: tableau_row: the C name of Tableau::row, in the pins as row.

use core::fmt::Debug;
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
use ricemath_pauli::text::{
    parse_pauli_reversed, parse_pauli_sparse, write_pauli_reversed, write_pauli_sparse,
};
use ricemath_pauli::two::{
    apply_cy, apply_iswap, apply_iswap_dag, apply_sqrt_xx, apply_sqrt_xx_dag, apply_sqrt_yy,
    apply_sqrt_yy_dag, apply_sqrt_zz, apply_sqrt_zz_dag,
};
use ricemath_pauli::*;
use std::collections::BTreeMap;

/// The call as text, and its result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

/// A fixed generator of 64 bit words (splitmix64).
fn rng(seed: u64) -> impl FnMut() -> u64 {
    let mut s = seed;
    move || {
        s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// A random tableau of `n` qubits, given to `f`; the result is its text.
fn on(
    n: usize,
    seed: u64,
    f: impl FnOnce(&mut Tableau<&mut [u64]>) -> Result<(), Error>,
) -> Result<String, Error> {
    let mut bits = vec![0; tableau_bits_len(n)?];
    let mut signs = vec![0; tableau_signs_len(n)?];
    let mut t = Tableau::identity(n, &mut bits[..], &mut signs[..])?;
    random_clifford(&mut t, &mut rng(seed))?;
    f(&mut t)?;
    let mut out = String::new();
    write_tableau(&t, &mut out).map_err(|_| Error::NotSymplectic)?;
    Ok(out)
}

/// The Pauli of text `s` on `n` qubits, given to `f`.
fn with_p<R>(n: usize, s: &str, f: impl FnOnce(&mut Pauli<&mut [u64]>) -> R) -> Result<R, Error> {
    let (mut x, mut z) = (vec![0; words(n)], vec![0; words(n)]);
    let mut p = parse_pauli(s, &mut x, &mut z)?;
    Ok(f(&mut p))
}

/// The text of a Pauli after `f` changed it.
fn pauli_after(
    n: usize,
    s: &str,
    f: impl FnOnce(&mut Pauli<&mut [u64]>) -> Result<(), Error>,
) -> Result<String, Error> {
    with_p(n, s, |p| {
        f(p)?;
        let mut out = String::new();
        write_pauli(p, &mut out).map_err(|_| Error::NotSymplectic)?;
        Ok(out)
    })?
}

/// A random state of `n` qubits, given to `f` with a work buffer.
fn state<R>(
    n: usize,
    seed: u64,
    f: impl FnOnce(&mut state::State<&mut [u64]>, &mut [u64]) -> Result<R, Error>,
) -> Result<R, Error> {
    let mut bits = vec![0; tableau_bits_len(n)?];
    let mut signs = vec![0; tableau_signs_len(n)?];
    let mut s = zero_state(n, &mut bits[..], &mut signs[..])?;
    let mut work = vec![0; state_work_len(n)?];
    let g = [Gate::H(0), Gate::Cx(0, 1), Gate::S(1), Gate::H(2)];
    apply_circuit_on_state(&mut s, &g[..2 + usize::from(seed % 2 == 0) * 2])?;
    f(&mut s, &mut work)
}

fn apply_circuit_on_state(s: &mut state::State<&mut [u64]>, g: &[Gate]) -> Result<(), Error> {
    state::apply_circuit(s, g)
}

fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        words(1);
        words(64);
        words(65);
        tableau_bits_len(3);
        tableau_bits_len(0);
        tableau_signs_len(65);
        synthesis_bound(5);
        synthesis_bound(0);
        pauli_to_z_bound(7);
        state_work_len(70);
        canonical_rows_len(70);
        Phase::from_exponent(7).exponent();
        Phase::from_exponent(3).conj();
        Phase::from_exponent(2).is_real();
        Gate::Cx(1, 2).inverse();
        Gate::SDag(4).inverse();
        Gate::Cx(1, 1).check(3);
        Gate::Swap(0, 2).check(3);
        Gate::H(3).check(3);
        Letter::from_bits(true, true).bits();
        on(3, 5, |t| apply_h(t, 1));
        on(3, 5, |t| apply_s(t, 2));
        on(3, 5, |t| apply_s_dag(t, 0));
        on(3, 6, |t| apply_x(t, 1));
        on(3, 6, |t| apply_y(t, 2));
        on(3, 6, |t| apply_z(t, 0));
        on(3, 7, |t| apply_sqrt_x(t, 1));
        on(3, 7, |t| apply_sqrt_x_dag(t, 2));
        on(3, 7, |t| apply_sqrt_y(t, 0));
        on(3, 7, |t| apply_sqrt_y_dag(t, 1));
        on(3, 8, |t| apply_cx(t, 0, 2));
        on(3, 8, |t| apply_cz(t, 2, 1));
        on(3, 8, |t| apply_swap(t, 0, 1));
        on(3, 9, |t| apply_cy(t, 1, 0));
        on(3, 9, |t| apply_iswap(t, 0, 2));
        on(3, 9, |t| apply_iswap_dag(t, 2, 0));
        on(3, 10, |t| apply_sqrt_xx(t, 0, 1));
        on(3, 10, |t| apply_sqrt_xx_dag(t, 1, 0));
        on(3, 10, |t| apply_sqrt_yy(t, 1, 2));
        on(3, 11, |t| apply_sqrt_yy_dag(t, 2, 1));
        on(3, 11, |t| apply_sqrt_zz(t, 0, 2));
        on(3, 11, |t| apply_sqrt_zz_dag(t, 2, 0));
        on(70, 12, |t| apply_h(t, 69));
        on(70, 12, |t| apply_cx(t, 3, 66));
        on(3, 13, |t| apply_gate(t, Gate::Swap(1, 2)));
        on(3, 13, |t| apply_circuit(t, &[Gate::H(0), Gate::Cx(0, 1), Gate::S(2)]));
        on(3, 13, |t| apply_h(t, 3));
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    pins! {
        with_p(3, "+XYZ", |p| weight(p));
        with_p(3, "+XIZ", |p| support(p).collect::<Vec<_>>());
        with_p(70, &format!("-i{}Y", "I".repeat(69)), |p| weight(p));
        with_p(3, "+XYZ", |p| p.letter(1));
        with_p(3, "+XYZ", |p| p.letter(3));
        with_p(3, "+XYZ", |p| (p.n(), p.phase(), p.x().to_vec(), p.z().to_vec()));
        pauli_after(3, "+XYZ", |p| p.set_letter(0, Letter::Z));
        pauli_after(3, "+XYZ", |p| p.set_letter(5, Letter::Z));
        pauli_after(3, "+XYZ", |p| {
            p.set_phase(Phase::from_exponent(3));
            Ok(())
        });
        with_p(3, "+XYZ", |p| with_p(3, "+ZZX", |q| commutes(p, q)));
        with_p(3, "+XYZ", |p| with_p(3, "+ZZX", |q| symplectic_inner_product(p, q)));
        with_p(3, "+XYZ", |p| with_p(2, "+ZZ", |q| commutes(p, q)));
        pauli_after(3, "+XYZ", |p| {
            with_p(3, "+ZZX", |q| {
                let (mut x, mut z) = ([0u64; 1], [0u64; 1]);
                let mut out = Pauli::identity(3, &mut x[..], &mut z[..])?;
                product(p, q, &mut out)?;
                p.set_phase(out.phase());
                for i in 0..3 {
                    p.set_letter(i, out.letter(i)?)?;
                }
                Ok(())
            })?
        });
        pauli_after(3, "+XYZ", |p| random_pauli(p, &mut rng(3)));
        pauli_after(3, "+XYZ", |p| random_pauli_nonidentity(p, &mut rng(4)));
        pauli_after(3, "+XYZ", |p| propagate_pauli(&[Gate::H(0), Gate::Cx(0, 1)], p));
        pauli_after(3, "+XYZ", |p| propagate_pauli_back(&[Gate::H(0), Gate::Cx(0, 1)], p));
        pauli_after(3, "+XYZ", |p| propagate_pauli(&[Gate::H(3)], p));
        with_p(3, "+XYZ", |p| text_forms(p));
        parse_forms("-iXZ");
        parse_forms("+X1");
        parse_forms("");
        on(3, 14, |t| {
            let mut out = Pauli::identity(3, [0u64; 1], [0u64; 1])?;
            let p = Pauli::identity(3, [0u64; 1], [0u64; 1])?;
            conjugate(t, &p, &mut out)
        });
        with_p(3, "+XYZ", |p| tableau_calls(p));
        circuit_calls();
        state_calls(3);
        state_calls(2);
        synth_calls();
        tableau_text_calls();
        is_symplectic(1, &[1, 0, 0, 1]);
        is_symplectic(1, &[1, 1, 1, 1]);
        is_symplectic(1, &[1]);
        pauli_to_z_circuit_text("+XZY");
        pauli_to_z_circuit_text("+iXZY");
    }
    .to_vec()
}

fn text_forms(p: &Pauli<&mut [u64]>) -> [String; 4] {
    let mut a = [String::new(), String::new(), String::new(), String::new()];
    write_pauli(p, &mut a[0]).unwrap();
    write_pauli_sparse(p, &mut a[1]).unwrap();
    write_pauli_reversed(p, &mut a[2]).unwrap();
    a[3] = format!("{:?}", p.view().n());
    a
}

fn parse_forms(s: &str) -> Vec<Result<String, Error>> {
    let mut out = Vec::new();
    for form in 0..3 {
        let (mut x, mut z) = ([0u64; 1], [0u64; 1]);
        let r = match form {
            0 => parse_pauli(s, &mut x, &mut z).map(|p| p.n().to_string()),
            1 => parse_pauli_sparse(s, 3, &mut x, &mut z).map(|p| p.n().to_string()),
            _ => parse_pauli_reversed(s, &mut x, &mut z).map(|p| p.n().to_string()),
        };
        out.push(r.map(|n| format!("{n} {x:?} {z:?}")));
    }
    out
}

fn tableau_calls(p: &Pauli<&mut [u64]>) -> Vec<Result<String, Error>> {
    let mut v = Vec::new();
    let (mut bits, mut signs) = ([0u64; 12], [0u64; 1]);
    let t = Tableau::identity(3, &mut bits[..], &mut signs[..]).unwrap();
    v.push(t.row(4).map(|r| format!("{:?} {:?}", r.x(), r.z())));
    v.push(t.row(6).map(|r| format!("{:?}", r.x())));
    v.push(Ok(format!(
        "{:?} {:?} {}",
        t.bits(),
        t.signs(),
        t.view().n()
    )));
    let (mut x, mut z) = ([0u64; 1], [0u64; 1]);
    let mut out = Pauli::identity(3, &mut x[..], &mut z[..]).unwrap();
    v.push(conjugate(&t, p, &mut out).map(|()| format!("{:?}", out.x())));
    v
}

fn circuit_calls() -> Vec<Result<String, Error>> {
    let g = [
        Gate::H(0),
        Gate::Cx(0, 1),
        Gate::S(2),
        Gate::S(2),
        Gate::H(0),
    ];
    let mut out = [Gate::H(0); 5];
    let mut v = vec![invert_circuit(3, &g, &mut out).map(|()| format!("{out:?}"))];
    v.push(invert_circuit(2, &g, &mut out).map(|()| String::new()));
    let mut c = [
        Gate::H(0),
        Gate::H(0),
        Gate::S(1),
        Gate::SDag(1),
        Gate::X(2),
    ];
    v.push(cancel_inverse_pairs(3, &mut c).map(|k| format!("{k} {c:?}")));
    v
}

fn state_calls(n: usize) -> Vec<Result<String, Error>> {
    let p = format!("+{}", "Z".repeat(n));
    let mut v = Vec::new();
    for seed in [1, 2] {
        v.push(state(n, seed, |s, w| measure_z(s, 0, true, w)).map(|m| format!("{m:?}")));
        v.push(state(n, seed, |s, w| measure_z(s, 1, false, w)).map(|m| format!("{m:?}")));
        v.push(state(n, seed, |s, w| reset_z(s, 1, true, w)).map(|m| format!("{m:?}")));
        v.push(state(n, seed, |s, w| {
            with_p(n, &p, |q| {
                measure_pauli(s, q, true, w).map(|m| format!("{m:?}"))
            })?
        }));
        v.push(state(n, seed, |s, w| {
            with_p(n, &p, |q| expectation(s, q, w).map(|e| e.to_string()))?
        }));
        v.push(state(n, seed, |s, _w| {
            let mut rows = vec![0; canonical_rows_len(n)?];
            let mut signs = vec![0; tableau_signs_len(n)?];
            stabilizer_canonical_form(s, &mut rows, &mut signs)
                .map(|()| format!("{rows:?} {signs:?}"))
        }));
        v.push(state(n, seed, |s, w| {
            let (mut bits, mut signs) = (
                vec![0; tableau_bits_len(n)?],
                vec![0; tableau_signs_len(n)?],
            );
            let other = zero_state(n, &mut bits[..], &mut signs[..])?;
            states_equal(s, &other, w).map(|b| b.to_string())
        }));
    }
    v
}

fn synth_calls() -> Vec<Result<String, Error>> {
    let mut v = Vec::new();
    for (n, seed) in [(2, 21), (3, 22), (4, 23)] {
        v.push(on(n, seed, |t| {
            let mut bits = vec![0; tableau_bits_len(n)?];
            let mut signs = vec![0; tableau_signs_len(n)?];
            let mut work = Tableau::identity(n, &mut bits[..], &mut signs[..])?;
            let mut gates = vec![Gate::H(0); synthesis_bound(n)?];
            let m = synthesize(t, &mut work, &mut gates)?;
            let mut inv_bits = vec![0; tableau_bits_len(n)?];
            let mut inv_signs = vec![0; tableau_signs_len(n)?];
            let mut inv = Tableau::identity(n, &mut inv_bits[..], &mut inv_signs[..])?;
            inverse(t, &mut inv)?;
            let mut x = vec![0u64; words(n)];
            let mut z = vec![0u64; words(n)];
            let mut p = Pauli::identity(n, &mut x[..], &mut z[..])?;
            p.set_letter(0, Letter::X)?;
            let mut out_x = vec![0u64; words(n)];
            let mut out_z = vec![0u64; words(n)];
            let mut out = Pauli::identity(n, &mut out_x[..], &mut out_z[..])?;
            let mut buf = vec![0u64; 4 * words(n)];
            conjugate_inverse(t, &p, &mut out, &mut buf)?;
            let mut composed = vec![0; tableau_bits_len(n)?];
            let mut cs = vec![0; tableau_signs_len(n)?];
            let mut c = Tableau::identity(n, &mut composed[..], &mut cs[..])?;
            compose(t, &inv, &mut c)?;
            assert!(m <= gates.len());
            Ok(())
        }));
    }
    v
}

fn tableau_text_calls() -> Vec<Result<String, Error>> {
    let mut v = Vec::new();
    for s in ["+X,+Z", "+Z,+X", "+X,+X", "+XX,+ZI,+IX,+ZZ", "+X", ""] {
        let (mut bits, mut signs) = ([0u64; 32], [0u64; 2]);
        v.push(parse_tableau(s, &mut bits, &mut signs).map(|t| {
            let mut o = String::new();
            write_tableau(&t, &mut o).unwrap();
            o
        }));
    }
    v
}

fn pauli_to_z_circuit_text(s: &str) -> Result<String, Error> {
    with_p(3, s, |p| {
        let mut gates = [Gate::H(0); 9];
        pauli_to_z_circuit(p, &mut gates).map(|(a, b)| format!("{a} {b} {gates:?}"))
    })?
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), other_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(changes("f(1)\t2\n", "f(1)\t2\ng(1)\t3\n"), [""; 0]);
    for new in ["f(1)\t3\n", ""] {
        assert!(changes("f(1)\t2\n", new)[0].starts_with("f(1): was 2"));
    }
}
