# Worker notes: demand-25859ee2fffd4e7fa1ebdf61883a6cc7

- Plan: wheels.yml builds the C library in before-script-linux (manylinux auto); host step for non-Linux only.
- Extend the PY_WHEELS_PUBLISH gate step (with self-test), add Node tests in gate-prerequisites.mjs, fix docs.
- Risk seen: the container writes as root, so build in /tmp and mkdir target before the replay redirect.
- A single scripted edit was rejected by the shell check; editing file by file.
