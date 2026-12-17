# Worker notes demand-6e4001a1e8a7422fae1a41d9af0ffe2b
- Goal: Perl tests pass from an unpacked CPAN tarball without repo or C lib; library tests still run in gate.
- Plan: export perl/ via git archive into a scratch dir in the work tree, run Makefile.PL, distcheck, dist, make test on the unpacked tarball, then fix skips.
- Review findings cite gate.sh and t/02-part2.t, t/03-part3.t skip_all on missing lib.
