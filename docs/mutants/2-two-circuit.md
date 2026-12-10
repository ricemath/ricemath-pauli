Mutants not caught before this row: 30; killed by this row: 1; listed as equivalent: 29.

# Mutants of `src/two.rs`, `circuit.rs`, `tableau.rs`, `inverse.rs`, `pauli.rs` and `random.rs`

Line and column are those of `cargo mutants` 27.1.0.

## Killed

| Location | Mutation | Test |
|---|---|---|
| `src/random.rs` 294:21 `row_is_zero`, `.split_at(2 * w)` | `*` to `/` | `row_is_zero_reads_every_word_of_a_row` (in `src/random.rs`), `random_clifford_keeps_a_row_whose_first_x_word_is_zero` (in `tests/mutants_2_two_circuit.rs`) |

## Equivalent

For `apply_sqrt_xx`: the constants are `px = 1`, `pz = 0`, `dag = 0`. After the `continue`, exactly one of
`za`, `zb` is 1, so `za + zb = 1`, the value of `phase` is even, and only `phase & 2` is read.

| Location | Mutation | Why it is equal |
|---|---|---|
| `src/circuit.rs` 273:31 `propagate_one`, row `Gate::S` | `^` to `&` | For this gate `b == a`, so `set_letter(b, ...)` overwrites the letter that holds `v`. |
| `src/circuit.rs` 273:31 `propagate_one`, row `Gate::S` | `^` to `\|` | For this gate `b == a`, so `set_letter(b, ...)` overwrites the letter that holds `v`. |
| `src/circuit.rs` 274:34 `propagate_one`, row `Gate::SDag` | `^` to `&` | For this gate `b == a`, so `set_letter(b, ...)` overwrites the letter that holds `v`. |
| `src/circuit.rs` 274:34 `propagate_one`, row `Gate::SDag` | `^` to `\|` | For this gate `b == a`, so `set_letter(b, ...)` overwrites the letter that holds `v`. |
| `src/inverse.rs` 242:42 `conjugate_inverse`, `+ 4 - phase` | `-` to `+` | The image of a Hermitian string with phase +1 has exponent 0 or 2, and adding or subtracting it is the same modulo 4. |
| `src/inverse.rs` 242:73 `conjugate_inverse`, `% 4` | `%` to `+` | The sum is at most 11, so it fits `u8`, and `Phase::from_exponent` reduces modulo 4. |
| `src/pauli.rs` 465:31 `set_letter`, x word | `\|` to `^` | The left side has bit `b` cleared and the right side has no other bit, so OR and XOR agree. |
| `src/pauli.rs` 466:31 `set_letter`, z word | `\|` to `^` | The left side has bit `b` cleared and the right side has no other bit, so OR and XOR agree. |
| `src/random.rs` 318:11 `xor_row`, `d0 < s0` | `<` to `<=` | `project` passes `dst` equal to `pairs` or `n + pairs` and `src` equal to `i` or `n + i` with `i < pairs`, so `d0 == s0` never occurs. |
| `src/tableau.rs` 150:55 `is_symplectic`, `skip(r + 1)` | `+` to `*` | The only added pair is a row with itself, whose product is 0 and whose `want` is 0 because `n >= 1`. |
| `src/tableau.rs` 151:36 `is_symplectic`, `r < n` | `<` to `<=` | The added case `r == n` needs `s == 2n`, and the checked storage has only the rows below `2n`. |
| `src/tableau.rs` 455:42 `set_sign` | `\|` to `^` | The left side has the target bit cleared and the right side has no other bit, so OR and XOR agree. |
| `src/two.rs` 65:33 `set_bit` | `\|` to `^` | Every caller passes a `value` of 0 or 1 and the left side has that bit cleared. |
| `src/two.rs` 275:43 `iswap_rows`, middle `^` of `flip` | `^` to `\|` | `flip` is 0 unless `p = xa ^ xb` is 1, and then one of the two operands, `xa & ...` or `xb & ...`, is 0. |
| `src/two.rs` 376:17 `apply_sqrt_xx`, `xa ^ xb` | `^` to `&` | The result is masked by `pz = 0`. |
| `src/two.rs` 376:17 `apply_sqrt_xx`, `xa ^ xb` | `^` to `\|` | The result is masked by `pz = 0`. |
| `src/two.rs` 376:29 `apply_sqrt_xx`, `^` between the two terms | `^` to `\|` | The left term is masked by `pz = 0`, and `0 ^ v` equals `0 \| v`. |
| `src/two.rs` 379:45 `apply_sqrt_xx`, `za ^ pz` | `^` to `\|` | `pz = 0`. |
| `src/two.rs` 379:63 `apply_sqrt_xx`, `zb ^ pz` | `^` to `\|` | `pz = 0`. |
| `src/two.rs` 382:15 `apply_sqrt_xx`, `9 + 2 * dag` | `+` to `-` | `dag = 0`. |
| `src/two.rs` 382:30 `apply_sqrt_xx`, `xa * za` | `*` to `+` | For bits this adds 0 or 1 to an even `phase`, which keeps `phase & 2`. |
| `src/two.rs` 382:40 `apply_sqrt_xx`, `xb * zb` | `*` to `+` | For bits this adds 0 or 1 to an even `phase`, which keeps `phase & 2`. |
| `src/two.rs` 382:45 `apply_sqrt_xx`, `+ 2 * px * pz` | `+` to `-` | The term is 0 because `pz = 0`. |
| `src/two.rs` 382:49 `apply_sqrt_xx`, `2 * px * pz` | `*` to `/` | `2 / px * pz` is 0 because `pz = 0`. |
| `src/two.rs` 382:59 `apply_sqrt_xx`, `+ 2 * px * (za + zb)` | `+` to `-` | The term is 2, so the result changes by 4 without underflow, which keeps `phase & 2`. |
| `src/two.rs` 382:63 `apply_sqrt_xx`, first `*` of that term | `*` to `+` | The term becomes 3 instead of 2, which adds 1 to an even `phase` and keeps `phase & 2`. |
| `src/two.rs` 382:63 `apply_sqrt_xx`, first `*` of that term | `*` to `/` | `2 / px` equals `2 * px` because `px = 1`. |
| `src/two.rs` 382:68 `apply_sqrt_xx`, second `*` of that term | `*` to `+` | The term becomes 3 instead of 2, which adds 1 to an even `phase` and keeps `phase & 2`. |
| `src/two.rs` 382:68 `apply_sqrt_xx`, second `*` of that term | `*` to `/` | Dividing by `za + zb = 1` equals multiplying by it. |

## Mutants with a test run over 120 seconds

Neither loop has an iteration limit that stops the changed code.

| Location | Mutation | Why it does not stop |
|---|---|---|
| `src/pauli.rs` 557:23 `Support::next`, `self.word += 1` | `+=` to `*=` | `word` stays 0, so `while self.bits == 0` reloads word 0 without end when that word is empty, and a nonempty word 0 is returned again and again. |
| `src/pauli.rs` 565:32 `Support::next`, `self.bits - 1` | `-` to `+` | `bits &= bits + 1` does not clear a lowest set bit that has a 0 below it, so the iterator returns the same index without end. |
