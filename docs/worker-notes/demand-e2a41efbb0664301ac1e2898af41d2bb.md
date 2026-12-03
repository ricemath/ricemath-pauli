# Worker notes: demand-e2a41efbb0664301ac1e2898af41d2bb

- Plan: add RmPauliErrorDetail, Fault, fault_of, finish to capi/src/lib.rs; add `detail` last arg to the 12 functions; tests; AGENTS.md section.
- Prior attempt (demand-1ed5...) left no code; starting from the base lib.rs.
- Wrote all code, tests and the AGENTS.md section.
- cargo is not on PATH here, and the calls to cargo and tools/gate.sh were refused (approval needed). Nothing was compiled or run.
- Known risk: `1 as c_char` in test `text_copy_is_cut_on_a_boundary` may trip clippy; the reason text of 513 in the test is the one from the task and may differ from the core text.
