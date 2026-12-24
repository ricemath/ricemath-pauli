# Worker notes: PAULI-SCRATCH-AND-BUILD-FILES-LEAVE-GIT

- Plan: `git rm -r .scratch-cpan/` (82 tracked files; only CHANGELOG.md mentions it, as history, and no gate step or script reads it).
- Add .gitignore patterns for the listed scratch and build paths, after checking that no tracked file outside .scratch-cpan matches them.
- Add a gate step that fails when a tracked file matches the scratch/build patterns or ends in .o/.so/.a/.dll/.exe/.class/.pyc. Without git it walks the copy and skips target/.
- Verify: gate step fails with one planted file and passes without it; then run tools/gate.sh.
