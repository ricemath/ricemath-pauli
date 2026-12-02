I will implement the authorized random Pauli sampler row in its named files.
I will first confirm the Pauli API, existing random test conventions, and gate constraints.
I will write the independent fixture generator and fixture, then Rust tests and implementation.
I will run the requested focused modes and gate, recording outcomes as I go.
- 2026-12-02T04:16:36Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-f49fcc49af4c4e8cae4dfdd954657e5c.md.
Generated 50 stream rows; route O/S text agrees, and the fixture includes the 1000-rejection failure.
The configured Python lacks SciPy and SymPy, so the quantiles use a standard-library half-integer gamma calculation.
I added both sampler functions and the spec; next I am running focused tests and fixing any failures.
Focused std and no_std test runs pass; full gate found Clippy casts/manual prefix stripping, now fixed.
The gate has passed fixture, spec, docs, format, Clippy and lint checks and is running the full test suite.
The full std suite and validation-report comparison passed; the gate is now running the complete no_std test suite.
After that I will confirm rustdoc and the final GATE GREEN line, then check the changed-file set.
Final gate completed with GATE GREEN, including std/no_std suites and rustdoc; I am recording the final changed-file check.
