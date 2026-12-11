Mutants not caught before this row: 30; killed by this row: 14 (by tests, not re-run with cargo-mutants); listed as equivalent: 16.

# Mutants of `src/two.rs`, `circuit.rs`, `tableau.rs`, `inverse.rs`, `pauli.rs` and `single.rs`

Line and column are those of `cargo mutants` 27.1.0 at the base commit; lines may have moved.

## Killed (tests in `tests/mutants_4_two_circuit.rs`)

| Location | Mutation | Test |
|---|---|---|
| `circuit.rs` 273, 274 (`propagate_one`) | `^` to `&` or `\|` in the S, SDag, Y flip and letter rules | `single_gate_conjugation_tables` |
| `inverse.rs` 242 (`conjugate_inverse`) | `-` to `+` in the exponent | `conjugate_inverse_keeps_every_phase` |
| `two.rs` 382 (`apply_sqrt_xx`) | the ten `+`, `*` mutations of the phase sum | `sqrt_xx_images_of_rows` |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| `pauli.rs` 465, 466 (`set_letter`) | `\|` to `^` | The bit is cleared by `& !(1 << b)` just before, so `\|` and `^` give the same word. |
| `single.rs` 73, 74 (`update`) | `\|` to `^` | The bit is cleared by `& !mask` just before, so `\|` and `^` give the same word. |
| `tableau.rs` 455 (`set_sign`) | `\|` to `^` | The bit is cleared by `& !(1 << ..)` just before, so `\|` and `^` give the same word. |
| `two.rs` 65 (`set_bit`) | `\|` to `^` | The bit is cleared by `& !mask` just before, so `\|` and `^` give the same word. |
| `tableau.rs` 150 (`is_symplectic`) | `+` to `*` in `skip(r + 1)` | `skip(r * 1)` also compares row `r` with itself, whose product is 0 and whose wanted value is 0. |
| `tableau.rs` 151 (`is_symplectic`) | `<` to `<=` in `r < n` | The test `s == r + n` is false for `r == n`, because `s` is below `2n`. |
| `two.rs` 275 (`iswap_rows`) | `^` to `\|` between the two flip terms | With `p = 1` one of `xa`, `xb` is 0, so both terms are never 1; with `p = 0` both terms are 0 and `p &` gives 0. |
| `two.rs` 376 (`apply_sqrt_xx`) | col 17 `^` to `&` or `\|`; col 29 `^` to `\|` | `pz` is the constant 0, so `(..) & pz` is 0 for any inner operator, and `0 ^ y` equals `0 \| y`. |
| `two.rs` 379 (`apply_sqrt_xx`) | col 45 and col 63 `^` to `\|` | `pz` is the constant 0, so `za ^ 0` equals `za \| 0`. |
