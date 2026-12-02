#!/usr/bin/env python3
"""Generate deterministic random-Pauli word streams and independent reference text."""

import argparse
import datetime
import math
import platform
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "data" / "random_pauli.tsv"
MASK64 = (1 << 64) - 1
GAMMA_1_2 = math.sqrt(math.pi)


def splitmix(seed):
    state = seed
    while True:
        state = (state + 0x9E3779B97F4A7C15) & MASK64
        value = state
        value = ((value ^ (value >> 30)) * 0xBF58476D1CE4E5B9) & MASK64
        value = ((value ^ (value >> 27)) * 0x94D049BB133111EB) & MASK64
        yield (value ^ (value >> 31)) & MASK64


def q_gamma_half(shape, x):
    """Regularized upper incomplete gamma for positive half-integer shape."""
    steps = int(shape - 0.5)
    q = math.erfc(math.sqrt(x))
    term = 2 * math.sqrt(x) * math.exp(-x) / GAMMA_1_2
    for index in range(steps):
        q += term
        term *= x / (index + 1.5)
    return q


def chi_square_quantile(df):
    shape = df / 2
    low, high = 0.0, float(df + 20 * math.sqrt(2 * df))
    for _ in range(100):
        mid = (low + high) / 2
        if q_gamma_half(shape, mid) > 0.001:
            low = mid
        else:
            high = mid
    return low + high


def decode_integer(n, x, z, sign):
    letters = "IXZY"
    body = "".join(letters[((x >> q) & 1) | (((z >> q) & 1) << 1)] for q in range(n))
    return ("-" if sign & 1 else "+") + body


def decode_letters(n, x, z, sign):
    result = []
    for q in range(n):
        xb, zb = (x >> q) & 1, (z >> q) & 1
        if xb == 0 and zb == 0:
            result.append("I")
        elif xb == 1 and zb == 0:
            result.append("X")
        elif xb == 1 and zb == 1:
            result.append("Y")
        else:
            result.append("Z")
    return ("-" if sign & 1 else "+") + "".join(result)


def mask_words(values, n):
    width = (n + 63) // 64
    values = values[:width]
    if n % 64:
        values[-1] &= (1 << (n % 64)) - 1
    return values


def integer(values):
    return sum(value << (64 * index) for index, value in enumerate(values))


def stream_text(values):
    return ",".join(f"{value:016x}" for value in values) if values else "-"


def checked_row(function, n, stream, x, z, sign):
    x_words, z_words = mask_words(x, n), mask_words(z, n)
    o = decode_integer(n, integer(x_words), integer(z_words), sign)
    s = decode_letters(n, integer(x_words), integer(z_words), sign)
    if o != s:
        raise RuntimeError(f"route O/S disagreement: n={n}, {o!r} != {s!r}")
    return (function, n, stream_text(stream), o)


def make_rows():
    rows = []
    for n in (1, 2, 3, 63, 64, 65, 129):
        width = (n + 63) // 64
        for index in range(3):
            rng = splitmix(0xA7000000 + 101 * n + index)
            x = [next(rng) for _ in range(width)]
            z = [next(rng) for _ in range(width)]
            sign = next(rng)
            rows.append(checked_row("random_pauli", n, x + z + [sign], x, z, sign))
        for index in range(4):
            rng = splitmix(0xB9000000 + 103 * n + index)
            rejected = index % 3
            stream = [0] * (2 * width * rejected)
            x = [next(rng) for _ in range(width)]
            z = [next(rng) for _ in range(width)]
            if not any(mask_words(x.copy(), n)) and not any(mask_words(z.copy(), n)):
                x[0] |= 1
            sign = next(rng)
            stream.extend(x + z + [sign])
            rows.append(checked_row("random_pauli_nonidentity", n, stream, x, z, sign))
    rows.append(("random_pauli_nonidentity", 3, stream_text([0] * 1000 * 2), "ERR|+III"))
    return rows


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=datetime.date.today().isoformat())
    args = parser.parse_args()
    try:
        from scipy.stats import chi2
    except ImportError:
        chi2 = None
    quantiles = {
        df: chi2.ppf(0.999, df) if chi2 else chi_square_quantile(df)
        for df in (5, 7, 29, 31)
    }
    lines = [
        "# gen_random_pauli.py version 1; Python " + platform.python_version() +
        "; scipy.stats.chi2.ppf(0.999) (half-integer gamma fallback if scipy is unavailable); date " + args.date,
    ]
    lines.extend(f"# quantile\t{df}\t{quantiles[df]:.12f}" for df in (5, 7, 29, 31))
    lines.append("function\tn\twords_hex\ttext")
    rows = make_rows()
    if len(rows) != 50:
        raise RuntimeError(f"expected 50 fixture rows, got {len(rows)}")
    lines.extend("\t".join(map(str, row)) for row in rows)
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(rows)} rows to {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    sys.exit(main())
