# Worker notes: PAULI-RELEASE-CI-ON-TAGS

- Plan: add `.github/workflows/release-ci.yml` and `docs/platforms.md` only (task file set).
- Why: release-only CI for platforms the local gate cannot run.
- Start: read tools/gate.sh. Its C step uses ASan flags, not the task's smoke command; check base for capi next.
