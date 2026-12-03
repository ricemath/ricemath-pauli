Implement the authorized Perl fixture replay tests and helper, plus the MANIFEST entry.
Read the repository plan and existing replay formats before writing the tests.
Validate missing-environment failure, replay parity, and the full declared gate.
Keep all implementation changes in the named Perl paths; this required worker note records progress.
Read the native, JavaScript and Python replay formats and Perl signatures; the new replay test fails because its helper does not exist yet, as intended.
Implemented the replay decoder, public-call adapters and exact-bit comparison; next run the generated Rust stream through all Perl rows and check lint.
The Rust result generator and release C library built offline; fixed initial Perl lint findings and started the focused replay test.
Perl lint passes. The first replay run exposed an END parser whitespace error; corrected it and reran the full stream without skipping native random or oversized-index rows.
The focused run counted 30,345 lines in 27 seconds; corrected serialization of parser output capacity and the function-name coverage assertion. Full gate is running.
After trimming unused parse storage, 30,343 of 30,345 rows match. Two invalid sparse-size cases differ only in packed argument position (C includes a text-length argument); inspect ABI mapping before choosing the correct test adapter.
Only sparse_text:63 and sparse_text:64 still differ: C reports 769 (n is C argument 3), while the native replay exporter reports 513 (n is logical argument 2). Both ABI files are outside scope; retain exact comparison rather than hide the mismatch. Missing-variable invocation fails naming RICEMATH_PAULI_RESULTS.
Added comparison mutation checks for status, detail field and bits; replay helper and test pass Perl lint and POD checks within 400 lines. Full gate has passed the default Rust checks and reached no_std checks.
