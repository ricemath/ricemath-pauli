# Worker notes: demand-25859ee2fffd4e7fa1ebdf61883a6cc7

- Plan: wheels.yml builds the C library in before-script-linux (manylinux auto); host step for non-Linux only.
- Extend the PY_WHEELS_PUBLISH gate step (with self-test), add Node tests in gate-prerequisites.mjs, fix docs.
- Risk seen: the container writes as root, so build in /tmp and mkdir target before the replay redirect.
- A single scripted edit was rejected by the shell check; editing file by file.
- 2026-12-08T23:08:22Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-25859ee2fffd4e7fa1ebdf61883a6cc7.md, tools/gate.sh.
- 2026-12-08T23:09:22Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-25859ee2fffd4e7fa1ebdf61883a6cc7.md, tools/gate.sh.
- 2026-12-08T23:10:23Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-25859ee2fffd4e7fa1ebdf61883a6cc7.md, tools/gate.sh.
- 2026-12-08T23:11:23Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-25859ee2fffd4e7fa1ebdf61883a6cc7.md, tools/gate.sh.
- 2026-12-08T23:12:24Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-25859ee2fffd4e7fa1ebdf61883a6cc7.md, tools/gate.sh.
- 2026-12-08T23:13:24Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-25859ee2fffd4e7fa1ebdf61883a6cc7.md, tools/gate.sh.
- 2026-12-08T23:14:25Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-25859ee2fffd4e7fa1ebdf61883a6cc7.md, tools/gate.sh.
- 2026-12-08T23:15:25Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-25859ee2fffd4e7fa1ebdf61883a6cc7.md, tools/gate.sh.
- 2026-12-08T23:16:26Z launcher: no commit for 60 s; 634 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-25859ee2fffd4e7fa1ebdf61883a6cc7.md, tools/gate.sh.
- 2026-12-08T23:17:26Z launcher: no commit for 60 s; 694 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-25859ee2fffd4e7fa1ebdf61883a6cc7.md, tools/gate.sh.
- Edits committed; gate-prerequisites tests 57/57 pass. Full tools/gate.sh running in background; waiting.
- 2026-12-08T23:18:57Z launcher: no commit for 60 s; 785 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-25859ee2fffd4e7fa1ebdf61883a6cc7.md, tools/gate.sh.
- 2026-12-08T23:19:58Z launcher: no commit for 60 s; 846 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-25859ee2fffd4e7fa1ebdf61883a6cc7.md, tools/gate.sh.
- 2026-12-08T23:20:58Z launcher: no commit for 60 s; 906 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-25859ee2fffd4e7fa1ebdf61883a6cc7.md, tools/gate.sh.
