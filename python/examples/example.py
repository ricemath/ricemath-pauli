# Copyright (c) 2026 Kevin J. Rice
"""Example of docs/python.md: the Bell circuit on 2 qubits, as in capi/examples/example.c."""

import sys

import ricemath_pauli as rp

SIGNS = ("+", "+i", "-", "-i")


def text(p: rp.PauliString) -> str:
    """Write a Pauli string as a sign and one letter for each qubit, qubit 0 first."""
    letters = ""
    for q in range(p.n):
        x = p.x[q // 64] >> (q % 64) & 1
        z = p.z[q // 64] >> (q % 64) & 1
        letters += "IXZY"[x + 2 * z]
    return SIGNS[p.phase] + letters


def show(label: str, p: rp.PauliString) -> None:
    """Print a label, the code 0 and the string."""
    sys.stdout.write(f"{label} 0 {text(p)}\n")


def main() -> None:
    """Print the same lines as the C example."""
    sys.stdout.write(f"lengths {rp.tableau_bits_len(2)} {rp.tableau_signs_len(2)}\n")
    # The Bell tableau: H on qubit 0, then CX(0, 1), as rows `+ZI,+IX,+XX,+ZZ`.
    t = rp.parse_tableau("+ZI,+IX,+XX,+ZZ", rp.tableau_bits_len(2), rp.tableau_signs_len(2))
    sys.stdout.write(f"tableau\n{rp.write_tableau(t, 64)}\n")
    p = rp.parse_pauli_sparse("+X0*X1", 2, 1, 1)
    show("conjugate", rp.conjugate(t, p, 2))
    p = rp.parse_pauli_sparse("+X0*Y1", 2, 1, 1)
    q = rp.parse_pauli_sparse("-iZ0*Z1", 2, 1, 1)
    show("product", rp.product(p, q, 2))
    sys.stdout.write(f"commutes {int(rp.commutes(p, q))}\n")
    # The package has no synthesis function: this is the gate list of the C example.
    gates = ((rp.Gate.H, 1, 0), (rp.Gate.CX, 1, 0), (rp.Gate.H, 1, 0), (rp.Gate.H, 0, 0))
    sys.stdout.write(f"gates {len(gates)}\n")
    for kind, a, b in gates:
        sys.stdout.write(f"{int(kind)} {a} {b}\n")
    try:
        rp.apply_h(t, 2)
    except rp.PauliError as error:
        sys.stdout.write(
            f"code {error.status} kind {error.kind} position {error.status >> 8} "
            f"name {error.kind_name} field {error.name}\n",
        )


main()
