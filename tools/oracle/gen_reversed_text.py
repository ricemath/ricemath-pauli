"""Generate reversed Pauli label rows from the independent GF(2) model."""

import argparse
import datetime as dt
import importlib.util
import pathlib
import platform

ROOT = pathlib.Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("model", ROOT / "tools/oracle/model.py")
model = importlib.util.module_from_spec(spec)
spec.loader.exec_module(model)


def main() -> None:
    """Write deterministic reference rows to standard output."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(dt.UTC).date().isoformat())
    args = parser.parse_args()
    rows = []
    for n in (1, 2, 63, 64, 65, 128):
        x = ((1 << n) - 1) ^ (1 << (n // 2))
        z = (1 << (n - 1)) | 1
        letters = "".join(model.LETTERS[((x >> q) & 1) + 2 * ((z >> q) & 1)] for q in range(n))
        body = letters[::-1]
        for prefix, phase in (("", 0), ("+", 0), ("-", 2), ("i", 1), ("+i", 1), ("-i", 3)):
            rows.append(("parse_pauli_reversed", n, prefix + body, model.SIGNS[phase] + body, "M"))
        for q in range(n):
            assert model.LETTERS[((x >> q) & 1) + 2 * ((z >> q) & 1)] == letters[q]
    rows.extend(("parse_pauli_reversed", 0, bad, "ERROR", "S")
                for bad in ("", "+", "A", "x", "X ", "IX?", "-i"))
    header = (f"# generator=gen_reversed_text.py version=1 python={platform.python_version()} "
              f"model=tools/oracle/model.py date={args.date} exact=true")
    print(header)
    print("function\tn\tinput\to\troute")
    for row in rows:
        print("\t".join(map(str, row)))


if __name__ == "__main__":
    main()
