# PAULI-MUTANTS-3 worker notes
- Plan: kill the 6 listed mutants (single, synthesis, tableau_text, text) with tests only.
- Tests in tests/mutants_3_single_text.rs (or cfg(test) modules for private fns); table in docs/mutants/3-single-text.md.
- Then rerun cargo mutants on the four files and tools/gate.sh.
