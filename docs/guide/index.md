# Pauli string and Clifford tableau guides

Choose a Rust function for exact Pauli string algebra, binary symplectic Clifford tableaux, circuit synthesis or uniform random Clifford sampling.
All algebraic outputs are dimensionless; storage counts are in `u64` words and circuit lengths are in gates.

## What you can compute

These task groups follow the [README](../../README.md).

- [Multiply Pauli strings and test commutation](multiply-pauli-strings.md): compute ordered products, exact phases, symplectic inner products, weight and support.
- [Parse and write Pauli strings and Clifford tableaux](parse-pauli-strings-and-clifford-tableaux.md): convert signed IXYZ text and generator images to and from caller storage.
- [Apply Clifford gates and circuits](apply-clifford-gates-and-circuits.md): build tableaux with H, S, S adjoint, X, Y, Z, CNOT, CZ and SWAP.
- [Conjugate Pauli strings and compose Clifford tableaux](conjugate-pauli-strings-and-compose-clifford-tableaux.md): transform Paulis, combine operations in time order and compute inverses.
- [Synthesize Clifford circuits](synthesize-clifford-circuits.md): turn a tableau into a gate list with the plan's elimination method and gate bound.
- [Sample uniform random Clifford tableaux](sample-uniform-random-clifford-tableaux.md): use symplectic Gram-Schmidt with your uniform random word source.

## Which function do I need?

| Question or synonym | Public function | Guide |
|---|---|---|
| How do I multiply Pauli operators and keep their complex phase? | `product` | [Pauli products](multiply-pauli-strings.md) |
| Do two strings commute or anticommute? What is their binary symplectic inner product? | `commutes`, `symplectic_inner_product` | [Commutation](multiply-pauli-strings.md) |
| How many nonidentity letters are there? Which qubits are in the support? | `weight`, `support` | [Weight and support](multiply-pauli-strings.md) |
| How do I parse, print, serialize or round-trip IXYZ text? | `parse_pauli`, `write_pauli`, `parse_tableau`, `write_tableau` | [Text conversion](parse-pauli-strings-and-clifford-tableaux.md) |
| How do I apply Hadamard, phase, controlled-X or CNOT to a tableau? | `apply_gate`, `apply_circuit`, `apply_h`, `apply_s`, `apply_cx` | [Gates and circuits](apply-clifford-gates-and-circuits.md) |
| How do I compute C P C adjoint or transform a Pauli operator? | `conjugate` | [Clifford conjugation](conjugate-pauli-strings-and-compose-clifford-tableaux.md) |
| How do I combine Cliffords or undo a circuit with its inverse? | `compose`, `inverse` | [Composition and inverse](conjugate-pauli-strings-and-compose-clifford-tableaux.md) |
| How do I decompose a Clifford tableau into a gate list? How many gate slots do I need? | `synthesize`, `synthesis_bound` | [Clifford synthesis](synthesize-clifford-circuits.md) |
| How do I sample a random Clifford uniformly with my RNG? | `random_clifford` | [Uniform sampling](sample-uniform-random-clifford-tableaux.md) |

For storage sizes, constructors and the complete root function table, see the [README function index](../../README.md).
For exact validation counts and statistical sampling checks, see the [validation report](../validation-report.json).
