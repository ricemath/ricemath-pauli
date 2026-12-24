# Worker notes: PAULI-SCRATCH-AND-BUILD-FILES-LEAVE-GIT

- Plan: `git rm -r .scratch-cpan/` (82 tracked files; only CHANGELOG.md mentions it, as history, and no gate step or script reads it).
- Add .gitignore patterns for the listed scratch and build paths, after checking that no tracked file outside .scratch-cpan matches them.
- Add a gate step that fails when a tracked file matches the scratch/build patterns or ends in .o/.so/.a/.dll/.exe/.class/.pyc. Without git it walks the copy and skips target/.
- Verify: gate step fails with one planted file and passes without it; then run tools/gate.sh.
- 2026-12-24T20:10:50Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .gitignore, .scratch-cpan/commit-msg.txt, .scratch-cpan/cpan/perl/.perlcriticrc, .scratch-cpan/cpan/perl/.perltidyrc, .scratch-cpan/cpan/perl/Changes, .scratch-cpan/cpan/perl/LICENSE, .scratch-cpan/cpan/perl/MANIFEST, .scratch-cpan/cpan/perl/Makefile.PL, .scratch-cpan/cpan/perl/README.md, .scratch-cpan/cpan/perl/examples/example.pl, .scratch-cpan/cpan/perl/lib/Math/RiceMath/Pauli.pm, .scratch-cpan/cpan/perl/lib/Math/RiceMath/Pauli/Error.pm.
