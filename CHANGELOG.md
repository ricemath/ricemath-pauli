# Changelog

## Unreleased

- Repository seeded from the ricemath-cosmo seed (gate, rules, licences).
- Shared API: `Error`, `Phase`, `Letter`, the Pauli string type `Pauli` on caller storage, the tableau type
  `Tableau` on caller storage (always symplectic), the gate type `Gate`; no dependency, no floating point.
- `words`, `weight`, `support`, `product`, `commutes`, `symplectic_inner_product`, `tableau_bits_len`,
  `tableau_signs_len` and `is_symplectic`, with unit tests and the replay of every fixture row.
- Stub modules and specs for the other 21 functions; fixtures for all of them from numpy matrices, exact
  sympy values and a GF(2) model; fixture and spec checks in the gate.
