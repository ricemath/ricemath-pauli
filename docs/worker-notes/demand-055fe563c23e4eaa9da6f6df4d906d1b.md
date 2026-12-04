Implement MATLAB error forms and replay all Rust fixture result records through public wrappers.
Read the project plan, provenance rules, and binding interfaces before changing code.
Write error tests first, implement the call helper, then add replay coverage.
Validate with focused Octave tests and the configured project gate; record counts and timing.
Found a protected-interface blocker: generated wrappers accept one output, MEX discards status/detail, and most replay functions are unbound. Added focused contract tests before any implementation; next verify the failure and request an owner scope decision.
