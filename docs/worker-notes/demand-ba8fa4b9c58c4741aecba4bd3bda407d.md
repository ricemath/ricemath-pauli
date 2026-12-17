# Worker notes: PAULI-PERL-TARBALL-TESTS-PASS-WITHOUT-LIBRARY

- Plan: make perl/t tests skip with a reason when the C library, results files or files outside perl/ are absent; add NAME and VERSION_FROM to Makefile.PL.
- Keep gate tests running against the built library (no skip there).
- Prior reviews failed on the standalone tarball step (test_dynamic) and on 02-part2/03-part3 skip logic; 00-dist.t has a skip path for repo checkout.
- Files examined: perl/t/*.t, perl/Makefile.PL, tools/gate.sh (tarball section).
