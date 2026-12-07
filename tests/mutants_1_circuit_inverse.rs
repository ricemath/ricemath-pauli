//! Tests that kill the mutants of `src/circuit.rs` and `src/inverse.rs` that other tests miss.
//! The equivalent mutants are listed in `docs/mutants/1-circuit-inverse.md`.
use ricemath_pauli::circuit::cancel_inverse_pairs;
use ricemath_pauli::inverse::conjugate_inverse;
use ricemath_pauli::{Error, Gate, Pauli, Tableau};

/// A two-qubit gate that shares only its first qubit with the previous gate still blocks a
/// cancellation: `CX(0,1) SWAP(0,2) CX(0,1)` is not `SWAP(0,2)`, so nothing cancels.
#[test]
fn shared_first_qubit_blocks_cancellation() {
    let original = [Gate::Cx(0, 1), Gate::Swap(0, 2), Gate::Cx(0, 1)];
    let mut gates = original;
    assert_eq!(cancel_inverse_pairs(3, &mut gates), Ok(3));
    assert_eq!(gates, original);
}

/// The same with the shared qubit in the second place of the new gate and the first place of
/// the blocking gate: `CX(1,0) SWAP(0,2) CX(1,0)` keeps all three gates.
#[test]
fn shared_second_qubit_blocks_cancellation() {
    let original = [Gate::Cx(1, 0), Gate::Swap(0, 2), Gate::Cx(1, 0)];
    let mut gates = original;
    assert_eq!(cancel_inverse_pairs(3, &mut gates), Ok(3));
    assert_eq!(gates, original);
}

/// A gate that touches no qubit of the gates between still cancels with its inverse.
#[test]
fn disjoint_gate_between_does_not_block() {
    let mut gates = [Gate::Cx(0, 1), Gate::H(2), Gate::Cx(0, 1)];
    assert_eq!(cancel_inverse_pairs(3, &mut gates), Ok(1));
    assert_eq!(gates[0], Gate::H(2));
}

fn identity(n: usize) -> Tableau<Vec<u64>> {
    let w = n.div_ceil(64);
    Tableau::identity(n, vec![0; 4 * n * w], vec![0; (2 * n).div_ceil(64)]).unwrap()
}

/// With n = 65 the Pauli uses two words, so `work` needs exactly four words: three is one too
/// few (the error names both counts), and four is enough.
#[test]
fn conjugate_inverse_work_size_at_two_words() {
    let n = 65;
    let t = identity(n);
    let p = Pauli::new(n, ricemath_pauli::Phase::ONE, vec![1u64, 1], vec![0u64, 1]).unwrap();
    let mut out = Pauli::identity(n, vec![0u64; 2], vec![0u64; 2]).unwrap();
    let before = out.clone();
    let mut short = [0u64; 3];
    assert_eq!(
        conjugate_inverse(&t, &p, &mut out, &mut short),
        Err(Error::BufferTooSmall {
            needed: 4,
            found: 3
        })
    );
    assert_eq!(out, before);
    let mut exact = [0u64; 4];
    assert_eq!(conjugate_inverse(&t, &p, &mut out, &mut exact), Ok(()));
    assert_eq!(out, p);
}
