Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| src/random.rs line 318 (xor_row) | `<` to `<=` | The two rows are distinct, so `d0 == s0` never happens; with equal offsets both branches slice an empty tail and panic the same way, so no result differs. |
