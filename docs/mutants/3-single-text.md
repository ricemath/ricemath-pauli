Mutants not caught before this row: 6; killed by this row: 4; listed as equivalent: 2.

Files: `src/single.rs`, `src/text.rs`, `src/synthesis.rs`, `src/tableau_text.rs`.

| Location | Mutation | Why it is equal |
|---|---|---|
| `src/single.rs` `update`, the assignment to `*x` | `\|` to `^` | The left operand `*x & !mask` has the bit of `mask` clear and the right operand `u64::from(a) * mask` has no other bit, so no bit is set in both and OR equals XOR. |
| `src/single.rs` `update`, the assignment to `*z` | `\|` to `^` | The left operand `*z & !mask` has the bit of `mask` clear and the right operand `u64::from(b) * mask` has no other bit, so no bit is set in both and OR equals XOR. |
