Plan: make perl/ tests skip with reason when C library/results/outside files are absent; add NAME and VERSION_FROM to Makefile.PL; keep gate running the built-library tests without skips.
Why: CPAN tarball build must pass without repo or C library; gate must still run all tests.
- added native check and skip_all subtests in perl/t/20-docs.t; rerunning prove without library
