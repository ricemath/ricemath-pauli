# Worker notes: PAULI-RELEASE-CI-ON-TAGS

- Plan: add `.github/workflows/release-ci.yml` and `docs/platforms.md` only (task file set).
- Why: release-only CI for platforms the local gate cannot run.
- Start: read tools/gate.sh. Its C step uses ASan flags, not the task's smoke command; check base for capi next.
- capi is not on the base. Used the task's explicit cc command. Both files written; YAML loads; forbidden-key search is empty.
- Next: commit, then run tools/gate.sh.
- Last: committed (d06f611); tools/gate.sh ends GATE GREEN. Workflow not run on GitHub. Done.
