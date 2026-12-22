# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| numpy | 2.3.5 | BSD-3-Clause | documentation | route O (dense complex matrices), imported by `tools/oracle/dense.py` |
| sympy | 1.14.0 | BSD-3-Clause | documentation | route S (exact matrices and the 1-qubit product table), imported by `tools/oracle/dense.py` |
| Aaronson, S. and Gottesman, D. (2004), Improved simulation of stabilizer circuits | as published | not code | text | named by the plan as the source of the tableau method; not read for the seed (`read: none`) |
| Bravyi, S. and Maslov, D. (2021), Hadamard-free circuits expose the structure of the Clifford group | as published | not code | text | named by the plan for the uniform random Clifford; not read (`read: none`); its method is not used |
| Koenig, R. and Smolin, J. A. (2014), How to efficiently select an arbitrary Clifford group element | as published | not code | text | a related method; not read (`read: none`) |

The Rust code is written new from the mathematical definitions (the Pauli group, its symplectic
representation, conjugation by Clifford operations). The elimination method of the synthesis (PLAN.md design
point D9) and the symplectic Gram-Schmidt method of the random Clifford (D10) were written for this plan from
the definitions. No upstream code is ported.

Stim (Apache-2.0, named by the plan as a reference): no Stim code was read or copied for this repository, and
Stim was not installed where the fixtures were made. No code of Qiskit, Cirq or another stabilizer package
was read or copied. There is no independent stabilizer package among the validation routes of the seed. A
later row may add a comparison with Stim values when a session with that package makes them; that row adds
Stim to the table above first.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of a stabilizer package while writing this repository. Nothing was downloaded.
