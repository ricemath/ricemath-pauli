I will inspect the SONAME test and CI target build order to confirm the requested platform handling.
I will update the test and only the workflow if a gap remains, then run focused lint/test checks.
The task requires platform-aware library lookup and a graceful skip only for musl or cross/emulated targets.
Inspection confirmed the workflow builds before all SONAME invocations; no workflow edit is needed.
The test has skip handling already, but misses target-triple lookup and clippy rejects its stderr macro.
Focused clippy passes after using runtime TARGET and a Write-based single-line skip message.
Release C API build and both SONAME tests pass locally; workflow already builds before each test invocation.
I will review the diff and record final evidence; whole gate is prohibited by the task run instructions.
