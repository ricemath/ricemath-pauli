Implement Java jar native packaging and Maven workflow within the assigned scope.
Read the repository plan and existing Java binding before changing code.
Add focused loader, metadata and workflow checks, then run the offline project gate.
The baseline loader test fails because its error omits the platform; implement platform resources and cleanup next.
Implemented native extraction with an unload-before-delete shutdown hook; added Maven metadata and offline jar replay scripts.
- 2026-12-22T20:58:05Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-ebe4109f87dd4cf281c540bf19a8a6a6.md, java/check-pom.py, java/check.sh, java/pom.xml, java/replay-jar.sh, java/src/main/java/com/ricemath/pauli/Native.java, java/src/test/java/com/ricemath/pauli/LoaderTest.java, tools/gate.sh.
Focused Java tests pass, including jar replay and unsupported-platform diagnostics. Added five-platform assembly/replay and tag-only Maven Central publication guards.
Workflow guard tests pass (95 tests); full offline gate is running. Added process-exit cleanup, private-folder permissions and platform-alias checks.
The loader cleanup and alias tests pass. Offline Maven cannot use the default read-only repository; retrying with a workspace-local cache, without downloads.
Offline Maven reaches the POM but cannot resolve uncached maven-source-plugin 3.3.1; no downloads attempted. The JDK-only gate packaging route and jar replay pass.
Added tests for Central existing/missing/error responses and missing-secret diagnostics; publication now compares the rebuilt deterministic jar with the jar replayed on all runners.
All 97 workflow tests pass. Deferred linker creation until after library lookup so unsupported-platform diagnostics also work in a fresh JVM.
Fresh-JVM unsupported-platform coverage is in the focused run. Full gate has passed Rust, C and Go tests and is continuing through the binding checks.
Waiting for the full gate; focused Java, POM and workflow checks are green, with no network access or publication.
The full gate is now running the existing language binding suites; no new failures have appeared.
The gate passed Python and wheel checks and has reached Perl distribution checks; focused Java coverage remains green.
The full gate has passed MATLAB/Octave and Excel checks and reached the Windows XLL harness; R and the final Java checks remain.
Completed: tools/gate.sh exited 0 with final line GATE GREEN; 97 workflow tests and all Java jar checks pass. Offline Maven packaging could not resolve uncached plugins; no publish, tag or push was performed.
