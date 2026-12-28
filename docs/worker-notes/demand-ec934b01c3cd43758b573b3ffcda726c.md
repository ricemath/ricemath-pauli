Plan: build swift/ package (Package.swift, CRiceMathPauli system target, RiceMathPauli wrapper, example, XCTest tests), swift/gate.sh, page swift/README.md.
The library has no float/uncertain calls (Pauli/Clifford, exact text fixtures), so no Float overloads; replay reads tests/fixtures like Java.
Page: derive from java/README.md function sections (check_pages needs ### per function with matching plain words).
- 2026-12-28T01:36:38Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-ec934b01c3cd43758b573b3ffcda726c.md.
Wrote Package.swift, modulemap, Types/Native/Pauli.swift, example; swift build compiled. Next: cargo lib, tests, gate.sh, page.
Tests pass (14). Next: page via generator from java/README, swift/gate.sh
Gate swift/gate.sh green locally (14 tests), check_pages ok. Final commit.
