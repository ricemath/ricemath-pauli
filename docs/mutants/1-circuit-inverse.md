Mutants not caught before this row: 9; killed by this row: 3; listed as equivalent: 6.

# Mutants of `src/circuit.rs` and `src/inverse.rs`

Killed by `tests/mutants_1_circuit_inverse.rs`:

| Location | Mutation | Test |
|---|---|---|
| `src/circuit.rs` `cancel_inverse_pairs`, `a == c \|\| a == d \|\| ...` (first `\|\|`) | `\|\|` to `&&` | `shared_first_qubit_blocks_cancellation` |
| `src/inverse.rs` `conjugate_inverse`, `if work.len() < 2 * w` | `*` to `/` | `conjugate_inverse_work_size_at_two_words` |
| `src/inverse.rs` `conjugate_inverse`, `needed: 2 * w` | `*` to `/` | `conjugate_inverse_work_size_at_two_words` |

Equivalent mutants. The mutant list gives line numbers from an older commit, so this table names each place
by its function and its code. The S row and the SDag row of `propagate_one` were listed as lines 267 and 268.

| Location | Mutation | Why it is equal |
|---|---|---|
| `src/circuit.rs` `propagate_one`, row `Gate::S(_) => (xa, za ^ xa, ...)`, first `^` | `^` to `&` | For a one-qubit gate `b == a`, so the second `set_letter(b, from_bits(w, t))` overwrites the letter that `(u, v)` wrote, and `v` is never seen. |
| `src/circuit.rs` `propagate_one`, row `Gate::S(_)`, first `^` | `^` to `\|` | For a one-qubit gate `b == a`, so the second `set_letter(b, from_bits(w, t))` overwrites the letter that `(u, v)` wrote, and `v` is never seen. |
| `src/circuit.rs` `propagate_one`, row `Gate::SDag(_) => (xa, za ^ xa, ...)`, first `^` | `^` to `&` | For a one-qubit gate `b == a`, so the second `set_letter(b, from_bits(w, t))` overwrites the letter that `(u, v)` wrote, and `v` is never seen. |
| `src/circuit.rs` `propagate_one`, row `Gate::SDag(_)`, first `^` | `^` to `\|` | For a one-qubit gate `b == a`, so the second `set_letter(b, from_bits(w, t))` overwrites the letter that `(u, v)` wrote, and `v` is never seen. |
| `src/inverse.rs` `conjugate_inverse`, `exponent = ((u32::from(exponent) + 4 - u32::from(phase.exponent())) % 4) as u8` | `-` to `+` | `phase` is the phase of a Hermitian Pauli (phase `ONE`) conjugated by a tableau that `Tableau::new` checks to be symplectic, so its exponent is 0 or 2, and `-k` equals `+k` mod 4 for those values. |
| `src/inverse.rs` `conjugate_inverse`, same line, `% 4` | `%` to `+` | The value is at most 11 and fits in a `u8`, and `Phase::from_exponent` reduces its argument mod 4 (`src/phase.rs`), so adding 4 gives the same phase. |
