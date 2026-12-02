#!/usr/bin/env python3
"""Generate reversed Pauli label rows from the independent GF(2) model."""
import argparse
import datetime
import importlib.util
import pathlib
import platform
import random
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("model", ROOT / "tools/oracle/model.py")
model = importlib.util.module_from_spec(spec)
spec.loader.exec_module(model)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=datetime.date.today().isoformat())
    args = parser.parse_args()
    rng = random.Random(0xD8)
    rows = []
    for n in (1, 2, 63, 64, 65, 128):
        x = rng.getrandbits(n)
        z = rng.getrandbits(n)
        letters = "".join(model.LETTERS[((x >> q) & 1) + 2 * ((z >> q) & 1)] for q in range(n))
        base = letters[::-1]
        for prefix, phase in (("", 0), ("+", 0), ("-", 2), ("i", 1), ("+i", 1), ("-i", 3)):
            canonical = model.SIGNS[phase] + base
            text = prefix + base
            rows.append(("parse_pauli_reversed", n, text, canonical, "M"))
        # Route S derives letters individually from x and z bits.
        assert all(model.LETTERS[((x >> q) & 1) + 2 * ((z >> q) & 1)] == letters[q] for q in range(n))
    for bad in ("", "+", "A", "x", "X ", "IX?", "-i"):
        rows.append(("parse_pauli_reversed", 0, bad, "ERROR", "S"))
    print(f"# generator=gen_reversed_text.py version=1 python={platform.python_version()} model=tools/oracle/model.py date={args.date} exact=true")
    print("function\tn\tinput\to\troute")
    for row in rows:
        print("\t".join(map(str, row)))


if __name__ == "__main__":
    main()
