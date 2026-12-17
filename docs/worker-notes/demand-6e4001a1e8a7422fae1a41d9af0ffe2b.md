# Worker notes demand-6e4001a1e8a7422fae1a41d9af0ffe2b
- Goal: Perl tests pass from an unpacked CPAN tarball without repo or C lib; library tests still run in gate.
- Read perl/t/*.t: each library-dependent file already skips with a reason when the library is absent. Makefile.PL already has NAME and VERSION_FROM.
- Changed tools/gate.sh: the prove step now runs with -v into target/perl/prove.log, fails on a test failure, and fails if any '# SKIP' line appears while the built library is present.
- Could not run the tarball flow: shell commands with cd/tar/git were refused by the permission check. Not verified by a run.
- Last line: change committed; tarball and gate runs still need a run on a machine that allows them.
