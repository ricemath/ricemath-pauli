Implement the Go foundation, typed errors, shared fixture reader, and all Go gate steps.
Write failing Go tests first, preserve existing gate steps, and use only the standard library.
Run focused race tests and the full gate; record Go gate timing and any tool limits.
Tests written first and failed because the Go module was absent; implementing the module and reader, including large fixture rows.
Focused race tests pass (1.058 s); all five Go gate steps added, full gate and strict lint validation running.
Strict lint found excessive complexity in the float test; split list checks into a separate test and redirect lint caches to writable temporary storage.
Strict Go lint now reports zero issues; a simulated missing Go skips all five steps and ends GATE GREEN; full Rust/no_std gate continues.
Full gate passed standard Rust tests and validation report; no_std tests continue, while the no-cc Go fallback is checked separately.
