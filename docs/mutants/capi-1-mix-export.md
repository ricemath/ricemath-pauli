Previously uncaught: 20; killed by this row: 20; equivalent: 0.

The locations below refer to the supplied survivor list. Integration tests are in
`capi/tests/mutants_1_mix_export.rs`; `mutant_*` tests are in the existing C API test module.
No production code changed. All new tests finish in under one second.

| Location | Mutation | Observable reason and regression test |
|---|---|---|
| `tdesc:320` | `\|\|` to `&&` | `mutant_null_tableau_and_spans` checks each independently null array returns the null-pointer error before constructing slices. |
| `pr:479` | default spans | `mutant_null_tableau_and_spans` checks both pointer ranges against live arrays and the core word count. |
| `export_gate:527` | delete `Gate::S` | `inverse_exports_s_and_cz_and_reads_the_input` requires inversion of SDag to return the same S gate as core. |
| `export_gate:529` | delete `Gate::Cz` | `inverse_exports_s_and_cz_and_reads_the_input` requires inversion of CZ to return the same CZ gate as core. |
| `words_out:560` | `\|\|` to `&&` | `parse_null_word_arrays_are_reported_separately` requires each independently null output array to return code 774 and the correct field. |
| `text_out:604` | `\|\|` to `&&` | `mutant_second_text_pass_fails` requires a writer failure on the second pass to return false without storing the output length. |
| `gate_list:779` | return empty list | `inverse_exports_s_and_cz_and_reads_the_input` requires two populated inverse descriptors matching core. |
| `packed_gates:785` | return empty slice | `packed_output_matches_core_and_replays` requires a nonempty reduction circuit matching the core result. |
| `unpack_gates:790` | return `Ok(())` | `packed_output_matches_core_and_replays` compares every descriptor with core, requires zero b for single-qubit gates, and replays the exported circuit. |
| `tests::dirty:883` | delete minus | `mutant_helpers_are_observable` requires the dirty detail sentinel to have code -1. |
| `tests::four:1078` | return empty vector | `mutant_helpers_are_observable` requires four cases with qubit counts 1, 1, 2 and 65. |
| `tests::mix:1160` | first `^` to `&` | `mutant_mix_round_trip` reverses the mixer to recover the advanced state, which the AND substitution cannot preserve. |
| `tests::mix:1160` | first `^` to `\|` | `mutant_mix_round_trip` reverses the mixer to recover the advanced state, which the OR substitution cannot preserve. |
| `tests::mix:1160` | `>>` to `<<` | `mutant_mix_round_trip` independently undoes right xor shifts bit by bit, exposing the opposite shift direction. |
| `tests::mix:1161` | first `^` to `&` | `mutant_mix_round_trip` requires recovery of the advanced state after undoing both odd multiplications. |
| `tests::mix:1161` | first `^` to `\|` | `mutant_mix_round_trip` requires recovery of the advanced state after undoing both odd multiplications. |
| `tests::mix:1161` | first `>>` to `<<` | `mutant_mix_round_trip` requires the middle xor shift to be reversible by a right-shift inverse. |
| `tests::mix:1161` | final `^` to `&` | `mutant_mix_round_trip` checks the final xor shift preserves enough information to reconstruct the state. |
| `tests::mix:1161` | final `^` to `\|` | `mutant_mix_round_trip` checks the final xor shift preserves enough information to reconstruct the state. |
| `tests::mix:1161` | final `>>` to `<<` | `mutant_mix_round_trip` requires the final xor shift to be reversible by a right-shift inverse. |

All eleven mutations in test helpers were applied individually, tested with
`cargo test --offline --locked -j 2 -p ricemath-pauli-capi --lib mutant_`, and restored;
each caused a failing test. The mixer inverse computes odd modular inverses and
reconstructs xor-shift bits rather than repeating the forward mixer expression.

Timeout analysis: `copy_text:136`, `-=` to `/=`, has **no terminating bound** in the
mutated character-boundary loop. For `"aéz"` and a three-byte destination, the
initial length is 2 (inside the multibyte character); division by 1 leaves 2 forever.
The original decrement reaches the preceding character boundary in at most three
iterations for UTF-8. `mutant_copy_text_boundaries` checks truncation and the final
NUL for exact and short capacities; the mutation is stopped by the external timeout.
This timeout is separate from the twenty previously uncaught mutants.

Validation uses cargo-mutants 27.1.0, two jobs as required by AGENTS.md, and a
10-second mutation timeout. The first all-tests baseline exceeded that timeout in
the existing fixture replay. The subsequent mutation run selects `--lib` and
`--test=mutants_1_mix_export`; the full workspace tests and replay run in the gate.

The full sweep tested 295 mutations: 168 caught, 125 unviable, one timeout, and
one survivor (`unpack_gates`). Requiring the exported single-qubit `b` field to be
zero killed that survivor. A final run filtered to the table's source locations
tested 23 mutations: 21 caught and two unviable, with no survivors or timeouts;
all twenty listed survivors were explicitly reported caught. The other caught
mutation returns a one-element vector from `four`; the two unviable mutations
require `Default` for gate types. The gate uses writable caches under `target/`.

Gate outcome: checks through WebAssembly passed; `perl/t/10-replay.t:36` fails for `sparse_text:63` and `sparse_text:64` (`parse_pauli_sparse`: status 769 versus 513).
The two cases supply `n = 0` and `n = 16385`. Both APIs reject them as
`invalid_input` with field `n`. In `rm_pauli_parse_pauli_sparse`, `n` follows
`s` and `s_len`, so the documented C code is `1 + 256 * 3 = 769`.
WebAssembly omits `s_len`, so its second-argument code is `1 + 256 * 2 = 513`.
`perl/t/lib/Replay.pm::compare_call` compares these codes without translating
argument positions. The exported C result follows `docs/c-api.md`; changing it
would break the documented ABI. Resolving the replay disagreement requires a
change to the protected Perl replay helper or its result producer, outside this
row's test-only file set. No production defect was found in the C API.

On continuation, all ten mutation regression tests passed (five helper tests and
five export tests, each test binary reporting 0.00 seconds). The gate passed
workspace unit and integration tests, then stopped during Rust doctests because
the temporary filesystem was full. A retry using a checkout-local `TMPDIR`
could not start because sandbox setup also required space on that filesystem.
This run did not reach Perl replay or produce `GATE GREEN`.
