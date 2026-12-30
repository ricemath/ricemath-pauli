# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| numpy | 2.3.5 | BSD-3-Clause | documentation | route O (dense complex matrices), imported by `tools/oracle/dense.py` |
| sympy | 1.14.0 | BSD-3-Clause | documentation | route S (exact matrices and the 1-qubit product table), imported by `tools/oracle/dense.py` |
| Aaronson, S. and Gottesman, D. (2004), Improved simulation of stabilizer circuits | as published | not code | text | named by the plan as the source of the tableau method; not read for the seed (`read: none`) |
| Bravyi, S. and Maslov, D. (2021), Hadamard-free circuits expose the structure of the Clifford group | as published | not code | text | named by the plan for the uniform random Clifford; not read (`read: none`); its method is not used |
| Koenig, R. and Smolin, J. A. (2014), How to efficiently select an arbitrary Clifford group element | as published | not code | text | a related method; not read (`read: none`) |
| Stim Python API reference (`doc/python_api_reference_vDev.md`), https://github.com/quantumlib/Stim | commit `ffe0d043598ed5df0851a3e6b4920359a23fafbd`, file sha256 `923ce481cb90227171abd870a3fb4295b2cf06840b968405fab7d25bf2405546`, read 2026-12-08 | Apache-2.0 | documentation only (no code) | owner decision 2026-12-07 (row PAULI-SVERIF-FIX-R3-3-UPSTREAM-CLASSIFICATION): a session read the reference and wrote `docs/sources/stim-pauli-tableau-api.md`, the list of the public members of stim.PauliString, stim.Tableau and their iterators (names, kinds, signatures, anchor locators; no text and no code). D1.9 classifies against that list. Factory runs read the list; they do not fetch the reference |
<!-- parts -->

| Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. | public reference | interoperability facts only, owner-approved | no network or SDK reads | own declarations |

The Rust code is written new from the mathematical definitions (the Pauli group, its symplectic
representation, conjugation by Clifford operations). The elimination method of the synthesis (PLAN.md design
point D9) and the symplectic Gram-Schmidt method of the random Clifford (D10) were written for this plan from
the definitions. No upstream code is ported.

Stim (Apache-2.0, named by the plan as a reference): no Stim code was read or copied for this repository, and
Stim was not installed where the fixtures were made. Read for D1.9 (documentation only): the Stim Python API reference
`doc/python_api_reference_vDev.md` at commit `ffe0d043598ed5df0851a3e6b4920359a23fafbd`, as the member listing
`docs/sources/stim-pauli-tableau-api.md`; locator of each member: its anchor `#<member>` (for example
`#stim.Tableau.inverse`), cited per member in `docs/sverif/report.md` section "Upstream classification (D1.9)".
Only member names, kinds and signatures were read from it; no code was read. No code of Qiskit, Cirq or another stabilizer package
was read or copied. There is no independent stabilizer package among the validation routes of the seed. A
later row may add a comparison with Stim values when a session with that package makes them; that row adds
Stim to the table above first.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

## Citations and read values

Each citation has a source, a locator and a `read` value (`direct`, `via` or `none`; see `AGENTS.md`).
The Rust page `README.md` links here and does not repeat this table.

| Source | Used for | Locator | Read |
|---|---|---|---|
| Aaronson, S. and Gottesman, D. (2004), *Improved simulation of stabilizer circuits* | named for the tableau method; the state and measurement rules of `src/state.rs` come from the equations of task PAULI-STABILIZER-STATES-AND-MEASUREMENT-RS (no copy kept; the link is in the row below) | `missing` | via (that task) |
| Bravyi, S. and Maslov, D. (2021), *Hadamard-free circuits expose the structure of the Clifford group* | related reference; its method is not used | `missing` | none |
| Koenig, R. and Smolin, J. A. (2014), *How to efficiently select an arbitrary Clifford group element* | related reference | `missing` | none |
| numpy 2.3.5 (BSD-3-Clause) and sympy 1.14.0 (BSD-3-Clause) | oracle values only | route values only; source not read | none |
| Stim (Apache-2.0), Python API reference | named in the plan as a reference; no code read, copied or compared | anchor `#<member>` of each member, see `docs/sources/stim-pauli-tableau-api.md` | direct (member names, kinds and signatures only; no code) |

Synthesis uses the elimination method of design point D9 of `PLAN.md`. Sampling uses the symplectic Gram-Schmidt method of D10.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of a stabilizer package while writing this repository. Nothing was downloaded.
| https://arxiv.org/pdf/quant-ph/0406196 | 2026-12-24 | ef9e472536b380b60c365ca6a03b92680a43d725cfe5f8189a8325fc16bc11ef | not kept: docs/sources/aaronson-gottesman-2004-quant-ph-0406196.pdf |
