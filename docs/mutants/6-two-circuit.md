Mutants not caught before this row: 30; killed by this row: 0 (checked by hand, not by cargo-mutants); listed as equivalent: 29; timeout: 1 (listed below).

# Mutants of `src/two.rs`, `circuit.rs`, `tableau.rs`, `inverse.rs`, `pauli.rs` and `single.rs`

Line and column are those of `cargo mutants` 27.1.0 at the base commit. Each mutant was applied by hand, one at a time, and the tests `mutants_4_two_circuit`, `mutants_6_two_circuit`, `tableau`, `two`, `single` and `pauli` were run: every one of the 30 passed. The reason in each row is a code fact that a reviewer can check.

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| `circuit.rs` 273, 274 (`propagate_one`) | `^` to `&` or `\|` in the value `v` | For a one-qubit gate `a == b`, and the second `set_letter(b, (w, t))` overwrites the letter that `(u, v)` wrote, so `v` is never seen. |
| `inverse.rs` 242 col 42 (`conjugate_inverse`) | `-` to `+` | The phase of the forward image of a Hermitian Pauli is 0 or 2 (even), and `4 + k` and `4 - k` have the same residue mod 4 for even `k`. |
| `inverse.rs` 242 col 73 (`conjugate_inverse`) | `%` to `+` | `Phase::from_exponent` takes `k % 4`, and the value (at most 11) fits in `u8`, so the missing `% 4` changes nothing. |
| `pauli.rs` 465, 466 (`set_letter`) | `\|` to `^` | The bit is cleared by `& !(1 << b)` just before, so `\|` and `^` give the same word. |
| `single.rs` 73, 74 (`update`) | `\|` to `^` | The bit is cleared by `& !mask` just before, and `a`, `b` are 0 or 1, so `\|` and `^` give the same word. |
| `tableau.rs` 150 (`is_symplectic`) | `+` to `*` in `skip(r + 1)` | `skip(r)` adds the pair `(r, r)`; a row has product 0 with itself and `want` is 0 for `s == r`, so the check passes as before. |
| `tableau.rs` 151 (`is_symplectic`) | `<` to `<=` in `r < n` | `r == n` needs `s == 2n`, which is out of range (`s < 2n`), so the case never happens. |
| `tableau.rs` 455 (`set_sign`) | `\|` to `^` | The sign bit is cleared by `& !(1 << (r % 64))` just before, so `\|` and `^` give the same word. |
| `two.rs` 65 (`set_bit`) | `\|` to `^` | The bit is cleared by `& !mask` just before, and `value` is 0 or 1, so `\|` and `^` give the same word. |
| `two.rs` 275 (`iswap_rows`) | `^` to `\|` between the two terms of `flip` | `flip` is masked by `p = xa ^ xb`; when `p` is 1 exactly one of `xa`, `xb` is 1, so one term is 0 and `^` equals `\|`. |
| `two.rs` 376 col 17 (`apply_sqrt_xx`) | `^` to `&` or `\|` in `(xa ^ xb)` | The term is `& pz` with `pz = 0`, so it is 0 whatever is inside. |
| `two.rs` 376 col 29 (`apply_sqrt_xx`) | `^` to `\|` | The left side `((xa ^ xb) & pz)` is always 0 (`pz = 0`), so `0 ^ y == 0 \| y`. |
| `two.rs` 379 col 45, 63 (`apply_sqrt_xx`) | `^` to `\|` in `za ^ pz`, `zb ^ pz` | `pz = 0`, so `z ^ 0 == z \| 0`. |
| `two.rs` 382 col 15 (`apply_sqrt_xx`) | `+` to `-` in `9 + 2 * dag` | `dag = 0`, so the term is 0 in both forms. |
| `two.rs` 382 col 45 (`apply_sqrt_xx`) | `+` to `-` before `2 * px * pz` | `pz = 0`, so the term is 0. |
| `two.rs` 382 col 49 (`apply_sqrt_xx`) | `*` to `/` in `2 * px * pz` | `2 / px * pz` is `2 / 1 * 0 = 0` as `px = 1`, `pz = 0`. |
| `two.rs` 382 col 59 (`apply_sqrt_xx`) | `+` to `-` before `2 * px * (za + zb)` | Only bit 1 of the sum is used, and `2 * k` and `-2 * k` differ by `4 * k`, which is 0 mod 4. |
| `two.rs` 382 col 63 (`apply_sqrt_xx`) | `*` to `/` in `2 * px` | `px = 1`, so `2 / px == 2 * px`. |
| `two.rs` 382 col 30, 40, 63 (`*` to `+`), 68 (`*` to `+`) | one `*` becomes `+` | The row reaches this line only with `za ^ zb = 1`, which makes the exact sum even (its parity is `1 + za + zb`). Each of these mutants changes the sum by +1 (or 0), and `phase & 2` of an even sum plus 1 is the same bit. |
| `two.rs` 382 col 68 (`apply_sqrt_xx`) | `*` to `/` in `px * (za + zb)` | `za + zb = 1` on every row that reaches the line, so `px / 1 == px * 1`. |

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `pauli.rs` 557 (`Support::next`) | `+=` to `*=` in `self.word += 1` | No. The `while self.bits == 0` loop has no iteration counter: with `word *= 1` the index never moves and the loop reloads the same zero word. The code is not changed in this row. |
