# tools/oracle

Python tools that make the fixtures. They need numpy and sympy (system Python is enough; no virtual
environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `model.py` | Route M: a GF(2) model of Pauli strings and tableaux (Python ints as bit vectors): text forms, product, symplectic product, the gate rules, conjugation, composition, inverse, and the synthesis method of design point D9 with its bound. It is not code under test. |
| `dense.py` | Route O: Pauli strings and gates as dense numpy matrices (up to 4 qubits), the tableau of a unitary, the decomposition of a matrix into a phase and a Pauli string. Route S: the same in exact sympy (1 and 2 qubits) and the exact 1-qubit product table. |
| `gen_fixtures.py` | Writes `paulis`, `sizes`, `text`, `tableaux`, `gates` and `ops` (`.tsv`) and `MANIFEST`. It enumerates all 24 and 11520 tableaux of 1 and 2 qubits, makes random circuits of 3 to 129 qubits, and stops when two routes differ on a row. |

Run from the repository root (about 2 to 3 minutes):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `model.py`, `dense.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails
until the generator is run again. Function rows do not run it and do not edit this directory.
