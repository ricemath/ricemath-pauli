I read PLAN.md and AGENTS.md as required.
I will inspect the listed user pages and the registry-text gate check.
I will edit authorized documentation and check files, preserving package versions and build steps.
I will run focused checks only, not the full gate.
- 2026-12-31T11:01:29Z launcher: no commit for 62 s; 102 s elapsed. Files changed so far: README.md, csharp/README.md, csharp/src/RiceMath.Pauli.csproj, docs/perl.md, docs/wasm.md, docs/worker-notes/demand-41e4eaade62746e9b8058efab9b3ad1e.md, java/README.md, perl/README.md, tools/check_user_text.py, vb/README.md, wasm/Cargo.toml.
The checker was already present in the active head; I retained it and confirmed its self-test and repository scan pass.
The WebAssembly install guides now pin npm to 0.1.2 and put source build steps after the registry fallback sentence.
Focused checks passed: check_user_text.py, Ruff for that script, and git diff --check. The full gate is intentionally not run per task instructions.
