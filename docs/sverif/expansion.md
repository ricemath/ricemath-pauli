# Post-0.1 expansion scope

This is a proposal, not a change to PLAN.md or the release contract. Inputs read:
AGENTS.md, PLAN.md (scope, adjustments, D1–D11 and later list), PROVENANCE.md,
docs/sverif/dod.md, all 22 spec headers, and the public Rust API. The four draft
specs below define work from the existing mathematical representation; no code is ported.

SKIPPED: upstream documentation, papers and adjacent upstream module docstrings.
The session forbids research network access, so no download was attempted. There is
no verified upstream function inventory here. Names below are proposed APIs, not
claims about an upstream API. Paper methods remain research candidates, not ready rows.
Existing sparse/reversed text, inverse conjugation, random Paulis, Pauli-to-Z synthesis,
extra gates and circuit simplification are already covered by spec/ and are not new candidates.

Source keys and licence checks are limited to PROVENANCE.md's recorded facts:

| Key | Source and terms | Use and limits |
|---|---|---|
| R | Repository PLAN.md and spec/; project MIT OR Apache-2.0 | Definitions and user-workflow deductions; no external text needed for the four drafts. |
| O/S | numpy 2.3.5 / sympy 1.14.0 documentation; both BSD-3-Clause | Proposed independent matrix oracles; versions and terms recorded in PROVENANCE.md, not independently rechecked online. |
| AG | Aaronson and Gottesman (2004), as published; provenance says “not code” | Paper text not read; locator missing. This is not a licence to redistribute paper text or data. |
| BM | Bravyi and Maslov (2021), as published; provenance says “not code” | Paper text not read; locator missing; method and reuse terms need research. |
| KS | Koenig and Smolin (2014), as published; provenance says “not code” | Related random-Clifford topic only; text not read, locator missing. |

No external dataset is proposed. New fixture values must be generated independently
by an owner-authorized oracle row, with generator/version/route headers and manifest
checks; never typed or obtained from the Rust implementation. Any later upstream
comparison needs a provenance entry and an owner check of code and data terms first.
Stim's Apache-2.0 label in PLAN.md does not authorize reading its code here.

O means dense numpy matrices (small qubit counts), S exact sympy, M the independent
GF(2) model, and P algebraic properties. X would mean independently sourced upstream
values; X is unavailable. Every proposed core function needs O, S and P, retaining
the spec convention rather than replacing S with X. Comparisons are exact; no floats
or tolerances enter Rust. Large cases use M/P, not exponentially large matrices.

Sizes count medium rows, each at most 40 minutes of implementation writing plus
separate testing time. A core estimate includes Rust, spec, generator work and fixture
replay, split into authorized rows: ordinary function rows cannot edit tools/ or fixtures.
For each candidate, **B** adds five binding rows: C 1, wasm/JS 1, Go pure 1,
Go cgo 1, ctypes 1. Add pyo3 1 only if approved: it is absent on this base and would
need a dependency decision. Thus “1–2 + B” means 6–7 rows, or 7–8 with pyo3.
Perl, MATLAB, Office.js and XLL, if added to the expansion done bar, each add at least
one more row. These are lower bounds, not promises for new representations.

Signatures are sketches; A/B are readable word storage, S is readable/writable word
storage unless a row defines a new type. All outputs and scratch belong to the caller.
Each candidate is a separate later task; nothing below authorizes dependencies,
allocation, a simulator, or changing qubit types.

| ID | Kind; name and Rust signature sketch | User reason with source | Source/licence | Oracle | Size in m rows | Needs and ownership |
|---|---|---|---|---|---|---|
| C1 | Convenience; `pauli_adjoint(p: &Pauli<A>, out: &mut Pauli<S>) -> Result<(), Error>` | Obtain the inverse operator without deriving its phase; frequent inverse workflow inferred from R D2/D4 and spec/pauli_product.yaml. | R; O/S | O/S: matrix adjoint; P: involution and inverse | 1–2 + B | QUANTUM-1; no new tools, lint or research; dedicated module and oracle authorization. |
| C2 | Convenience; `pauli_power(p: &Pauli<A>, exponent: i32, out: &mut Pauli<S>) -> Result<(), Error>` | Evaluate repeated and inverse products directly from the exponent users have; frequent group workflow inferred from R D4. | R; O/S | O/S: matrix powers; P: exponent addition | 1–2 + B | QUANTUM-1; no new tools or dependency; fix signed exponent semantics as drafted. |
| C3 | Convenience; `tensor_pauli(a: &Pauli<A>, b: &Pauli<B>, out: &mut Pauli<S>) -> Result<(), Error>` | Join operators on disjoint registers without manual word shifts; tensor topic in R D2's per-qubit definition. | R; O/S | O/S: Kronecker product; P: associativity | 1–2 + B | QUANTUM-1; no new tools; settle register order, size checks and generator row. |
| C4 | Convenience; `conjugate_batch(t: &Tableau<A>, inputs: &[Pauli<B>], outputs: &mut [Pauli<S>]) -> Result<(), Error>` | Transform a collection of observables with one call and preflight all outputs; repeated use of spec/compose.yaml's conjugate. | R; O/S | O/S: independent conjugation per matrix; P: homomorphism | 1–2 + B | QUANTUM-1; no new tools; binding slice layouts and atomic error contract. No speed claim. |
| S1 | Sibling; `synthesize_shorter(t: &Tableau<A>, work: &mut Tableau<S>, gates: &mut [Gate]) -> Result<usize, Error>` | Reduce entangling gates in emitted circuits; R later list and AG's named canonical-form topic. | R; AG paper, reuse unverified; O/S | O/S: circuit reconstruction; P: bound and equivalence | research 1–2, core 2–4 + B | QUANTUM-1; no selected algorithm yet. Deferral still holds: D9 proves a bound, not optimality. Establish metric and proof before a row. |
| S2 | Sibling; `random_clifford_bm(out: &mut Tableau<S>, rng: &mut Rng, work: &mut [u64]) -> Result<(), Error>` | Offer the catalog's named sampling method when its cost is justified; R adjustment 4 and BM topic, with KS related. | R; BM/KS papers, reuse unverified; O/S | O/S: small-group validity; P: counting proof and sampling checks | research 1–2, core 2–4 + B | QUANTUM-1; paper reading and scratch bound. Deferral still holds: D10 already supplies uniform samples without this method. |
| S3 | Sibling; `qudit_product(a: &QuditPauli<A>, b: &QuditPauli<B>, out: &mut QuditPauli<S>) -> Result<(), Error>` | Represent nonbinary local systems promised by the catalog; R adjustment 3. | R mathematical topic; new sources require owner review; O/S | O/S: exact generalized shift/clock matrices; P: group laws | research 2, representation/product 4–6 + B; full qudit Clifford scope additional | QUANTUM-1; separate types, modulus/phase arithmetic and overflow proofs. Deferral still holds: qubit bits and phase group cannot encode general d. |
| S4 | Sibling; `owned_pauli(n: usize, phase: Phase) -> Result<Pauli<Vec<u64>>, Error>` | Save storage setup for applications using std; R later list on allocation. | R; O/S | O/S: represented operator; P: parity with caller storage | core 1–2 + B if exported | QUANTUM-1; explicit owner exception to D1 required. Deferral still holds: Vec already works as generic caller storage; core allocation remains prohibited. |
| S5 | Sibling; `write_pauli_matrix(p: &Pauli<A>, out: &mut [ComplexInt]) -> Result<(), Error>` | Export exact matrices to small-system consumers; R later list on dense conversion. | R; O/S | O: dense construction; S: exact entries; P: action on basis | representation/core 2–4 + B | QUANTUM-1 for exact integer pairs only; define ComplexInt and exponential output bounds. Deferral still holds: no complex type, and dense output is large. No floating-point dependency approved. |
| S6 | Sibling; `parse_external_pauli(text: &str, n: usize, x: &mut [u64], z: &mut [u64]) -> Result<Pauli<_>, Error>` | Interchange with another package without repairing signs/order by hand; R later list on foreign text. | R only; foreign format and data terms unverified | O/S: decoded operator; P: grammar round trips; X unavailable | format research 1, core 1–2 + B per format | QUANTUM-1; pick format/version and provenance first. Deferral partly holds: sparse/reversed text already exist, but are not verified foreign-format compatibility. |
| A1 | Adjacent; `stabilizer_expectation(state: &StabilizerState<A>, p: &Pauli<B>, scratch: &mut [u64]) -> Result<i8, Error>` | Obtain exact -1/0/+1 expectations of Hermitian observables; stabilizer-state topic named in R later list and AG title. | R; AG paper unread, reuse unverified; O/S | O/S: state projector traces; P: generator invariance | research/state model 2–3, function 2–3 + B | Proposed separate stabilizer-state catalog crate; shelf ID unavailable, owner assigns it. Defer: simulator is outside QUANTUM-1's stated goal; restrict observable to Hermitian. |
| A2 | Adjacent; `measure_pauli(state: &mut StabilizerState<S>, p: &Pauli<A>, outcome_bit: bool, scratch: &mut [u64]) -> Result<Measurement, Error>` | Update a stabilizer state after an observable measurement; measurement topic in R later list. | R; AG paper unread, reuse unverified; O/S | O/S: exact projectors; P: repeatability and commuting order | after A1, semantics/core 3–5 + B | Same proposed state/simulator catalog crate, owner assigns ID; define impossible outcomes and exact probabilities. Defer for the same simulator scope reason. |

The 0.1 later list also mentions Python, calculator pages, other languages, a platform
matrix and upstream comparisons. These are delivery/verification work rather than
additional mathematical functions. ctypes is now present (dod.md D5); the platform
matrix and package comparison remain separate verification rows, not silently new APIs.

Drafts: [pauli_adjoint](proposed/pauli_adjoint.yaml),
[pauli_power](proposed/pauli_power.yaml), [tensor_pauli](proposed/tensor_pauli.yaml),
and [conjugate_batch](proposed/conjugate_batch.yaml). They use the existing spec keys,
`status: proposed`, and future fixture/test names; none claims those artifacts exist.
Module names are new so later rows can keep one module/test/spec file set. Root
registration/re-exports, oracle generation and bindings require separately scoped rows.
Existing Rust/Node/C test runners and gate checks suffice; no new lint checker is needed
for these four. Each new test must finish in under one minute, with bounded small
matrix enumeration and selected word-boundary cases. No task or Petri changes are proposed.

## Ranked next decisions (best use relative to size first)

1. **C1 pauli_adjoint** — approve the new module/export and generator rows; use the draft's Hermitian-letter phase convention.
2. **C2 pauli_power** — approve i32 exponents and the draft's constant-time modulo-four semantics.
3. **C3 tensor_pauli** — approve a's qubits before b's in text order and the MAX_QUBITS sum limit.
4. **C4 conjugate_batch** — approve whole-batch atomic validation and binding buffer layouts.
5. **S1 synthesize_shorter** — select a gate-cost target, read the paper and approve a proved algorithm/bound before implementation.
6. **S3 qudit_product** — choose prime-only or composite d, phase convention and a separate type before splitting the larger scope.
7. **S6 parse_external_pauli** — choose one package/version and approve provenance and format/data terms; avoid duplicating reversed/sparse text.
8. **S5 write_pauli_matrix** — choose an exact complex representation and maximum dense dimension with no new dependency.
9. **S2 random_clifford_bm** — justify a second sampler, read BM/KS and fix scratch, RNG order and uniformity proof.
10. **A1 stabilizer_expectation** — assign a catalog owner outside this crate and settle state representation and membership algorithms.
11. **A2 measure_pauli** — assign the same catalog owner, depend on the state model, and define postselection/probability semantics.
12. **S4 owned_pauli** — decide whether generic Vec storage already suffices; any allocator convenience requires an explicit D1 decision.
