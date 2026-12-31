I will inspect the SONAME test and CI target build order to confirm the requested platform handling.
I will update the test and only the workflow if a gap remains, then run focused lint/test checks.
The task requires platform-aware library lookup and a graceful skip only for musl or cross/emulated targets.
Inspection confirmed the workflow builds before all SONAME invocations; no workflow edit is needed.
The test has skip handling already, but misses target-triple lookup and clippy rejects its stderr macro.
