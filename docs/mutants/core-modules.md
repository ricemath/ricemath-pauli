Mutation run over the core modules that had no recorded score, one run per group.

Tool: cargo-mutants 27.1.0, `-j1`, tests run with `--offline --locked`.

| Scope | Mutants | Caught | Unviable (did not compile) | Missed | Timeouts |
|---|---|---|---|---|---|
| `src/gate.rs`, `src/error.rs`, `src/compose.rs` | 35 | 34 | 1 | 0 | 0 |
| `src/text.rs`, `src/tableau_text.rs`, `src/synthesis.rs`, `src/random.rs`, `src/lib.rs` | 370 | 328 | 41 | 1 | 0 |

Score of the viable mutants: 362 caught of 363 (99.7%). Together with `core-phase.md` (`src/phase.rs`, 100%)
and the per-row notes in this folder (`src/single.rs`, `src/two.rs`, `src/circuit.rs`, `src/inverse.rs`,
`src/pauli.rs`, `src/tableau.rs`), every module of the core crate has now been run.

Reproduce:

    cargo mutants -j1 -f src/gate.rs -f src/error.rs -f src/compose.rs --no-shuffle -- --offline --locked
    cargo mutants -j1 -f src/text.rs -f src/tableau_text.rs -f src/synthesis.rs -f src/random.rs -f src/lib.rs --no-shuffle -- --offline --locked

## Missed mutant

| Location | Mutation | Why it is equal |
|---|---|---|
| `src/random.rs` line 340 (`xor_row`) | `<` to `<=` | Same mutant as in `5-random.md` and `7-random.md` (the line number moved). The two rows are distinct, so `d0 == s0` never happens; with equal offsets both branches slice an empty tail and panic the same way, so no result differs. |
