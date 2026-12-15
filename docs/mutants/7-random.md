Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| src/random.rs line 318 (xor_row) | `d0 < s0` to `d0 <= s0` | The two values differ only when dst equals src, which the function forbids (rows are distinct); then both branches panic in `split_at` on an empty slice (or do nothing when the row length is 0), so no caller sees a difference. |
