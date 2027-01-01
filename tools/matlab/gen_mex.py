"""Generate MATLAB scalar, slice, buffer and guarded callback bindings."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "matlab/generated"
FORMS = {
    "is_symplectic": "n, bits", "conjugate_inverse": "tableau, pauli",
    "apply_circuit": "tableau, gates", "invert_circuit": "n, gates",
    "cancel_inverse_pairs": "n, gates", "propagate_pauli": "gates, pauli",
    "propagate_pauli_back": "gates, pauli", "synthesize": "tableau",
    "pauli_to_z_circuit": "pauli", "random_clifford": "n, rng",
    "random_pauli": "n, rng", "random_pauli_nonidentity": "n, rng",
}
STATE_FORMS = {
    "zero_state": "n", "state_apply_gate": "tableau, gate",
    "measure_z": "tableau, qubit, random_bit", "reset_z": "tableau, qubit, random_bit",
    "measure_pauli": "tableau, pauli, random_bit", "expectation": "tableau, pauli",
    "stabilizer_canonical_form": "tableau", "states_equal": "a, b",
    **dict.fromkeys(
        ("apply_sqrt_x", "apply_sqrt_x_dag", "apply_sqrt_y", "apply_sqrt_y_dag"), "tableau, q",
    ),
    **dict.fromkeys(
        (
            "apply_cy", "apply_iswap", "apply_iswap_dag", "apply_sqrt_xx", "apply_sqrt_xx_dag",
            "apply_sqrt_yy", "apply_sqrt_yy_dag", "apply_sqrt_zz", "apply_sqrt_zz_dag",
        ),
        "tableau, a, b",
    ),
}
TEXT_FORMS = {
    "letter": "pauli, q", "set_letter": "pauli, q, letter",
    "parse_pauli_sparse": "text, n", "parse_pauli_reversed": "text",
    "write_pauli_sparse": "pauli", "write_pauli_reversed": "pauli",
}
PAULI_FORMS = {
    "support": "pauli", "tableau_row": "tableau, row",
    "weight": "pauli", "product": "a, b", "commutes": "a, b",
    "symplectic_inner_product": "a, b", "apply_cx": "tableau, control, target",
    "apply_cz": "tableau, a, b", "tableau_identity": "n", "compose": "first, second",
    "parse_tableau": "text", "write_tableau": "tableau", "conjugate": "tableau, pauli",
    "inverse": "tableau", "parse_pauli": "text",
}
PAULI_FORMS.update(dict.fromkeys(
    ("apply_h", "apply_s", "apply_s_dag", "apply_x", "apply_y", "apply_z"), "tableau, q",
))
PAULI_FORMS["apply_swap"] = "tableau, a, b"
FORMS.update(PAULI_FORMS)
FORMS.update(STATE_FORMS)
FORMS.update(TEXT_FORMS)
# Helper sizes that MATLAB does not offer: the state functions size their own memory.
STATE_ONLY = {"state_work_len", "canonical_rows_len", "state_apply_circuit"}
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


def bindings() -> tuple[list[tuple[str, str]], list[str]]:
    """Classify header exports by their complete argument signatures."""
    header = (ROOT / "capi/include/ricemath_pauli.h").read_text()
    bound, skipped = [], []
    for result, name, args in re.findall(
        r"(int32_t|const char \*)\s*rm_pauli_(\w+)\(([^;]+)\);", header
    ):
        if name in STATE_ONLY:
            continue
        if args == "size_t n, size_t *out, rm_pauli_error_detail *detail":
            bound.append((name, "SIZE"))
        elif args == "int32_t code" and name in {"error_kind", "error_kind_name"}:
            bound.append((name, "KIND" if result == "int32_t" else "NAME"))
        elif name == "version" and args == "void":
            bound.append((name, "VERSION"))
        elif name in FORMS:
            bound.append((name, "FORM"))
        else:
            skipped.append(name)
    return bound, skipped


def wrapper(name: str, kind: str) -> str:
    """Render a wrapper with units, outputs, and error documentation."""
    if kind == "FORM":
        return (
            f"function varargout = {name}({FORMS[name]}) % One output throws; two return err.\n"
            f"% {name.upper()} Call the C library {name} function.\n"
            "% Inputs: n counts qubits; tableau fields n,bits,signs; pauli fields n,x,z,phase.\n"
            "% Words are uint64 real vectors; gates are flat real (kind,a,b) triples, zero based.\n"
            "% rng is a zero-argument handle returning a uint64 scalar random word.\n"
            "% Outputs: structs with uint64 columns; gates are columns; is_symplectic is 0 or 1.\n"
            "% pauli_to_z_circuit returns fields gates,target (zero based).\n"
            "% Errors: ricemath:pauli:<kind>; callback exceptions are rethrown unchanged.\n"
            + COPYRIGHT
            + f"[varargout{{1:nargout}}] = ricemath_pauli_call('{name}', {FORMS[name]});\nend\n"
        )
    argument = "" if kind == "VERSION" else "value"
    unit = "qubit counts" if kind == "SIZE" else "encoded C status codes"
    output = "text" if kind in {"VERSION", "NAME"} else "exact integer counts or codes"
    conversion = "" if not argument else ", value"
    return (
        f"function varargout = {name}({argument}) % One output throws; two return err.\n"
        f"% {name.upper()} Call the C library {name} function.\n"
        f"% Usage: result = ricemath.pauli.{name}({argument})\n"
        f"% Inputs: {'none' if not argument else 'real arrays of ' + unit}.\n"
        f"% Outputs: {output}; input array shape is preserved.\n"
        "% Errors: ricemath:pauli:<kind name>, with C error detail text.\n"
        + COPYRIGHT
        + f"[varargout{{1:nargout}}] = ricemath_pauli_call('{name}'{conversion});\nend\n"
    )


def generated(bound: list[tuple[str, str]]) -> dict[Path, str]:
    """Render all owned generated files deterministically."""
    table = "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
    table += "static const binding bindings[] = {\n"
    for name, kind in bound:
        function = f"rm_pauli_{name}" if kind == "SIZE" else "NULL"
        table += f'    {{"{name}", B_{kind}, {function}}},\n'
    return {
        OUTPUT / "ricemath_pauli_mex_table.h": table + "};\n",
        OUTPUT / "miss_hit.cfg": "enable: false\n",
        **{OUTPUT / f"+ricemath/+pauli/{name}.m": wrapper(name, kind) for name, kind in bound},
    }


def synchronize(files: dict[Path, str], *, check: bool) -> bool:
    """Report differences, including stale files; write only outside check mode."""
    different = False
    for path in sorted(set(files) | {p for p in OUTPUT.rglob("*") if p.is_file()}):
        old = path.read_text() if path.exists() else ""
        new = files.get(path, "")
        if old != new or path not in files:
            different = True
            if check:
                print("".join(difflib.unified_diff(
                    old.splitlines(keepends=True), new.splitlines(keepends=True),
                    fromfile=str(path), tofile=f"{path} (generated)",
                )), end="")
                print(f"Generated file differs: {path.relative_to(ROOT)}")
            elif path in files:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(new)
            else:
                path.unlink()
    return different


def main() -> int:
    """Check, list, or regenerate bindings."""
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--check", action="store_true")
    modes.add_argument("--list", action="store_true")
    modes.add_argument("--list-skipped", action="store_true")
    args = parser.parse_args()
    bound, skipped = bindings()
    if args.list or args.list_skipped:
        print("\n".join(skipped if args.list_skipped else [name for name, _ in bound]))
        return 0
    different = synchronize(generated(bound), check=args.check)
    return int(args.check and different)


if __name__ == "__main__":
    raise SystemExit(main())
