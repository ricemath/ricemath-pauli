"""Generate deterministic random-Pauli word streams and independent reference text."""

from __future__ import annotations

import argparse
import datetime as dt
import math
import platform
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator, Sequence

try:
    from scipy.stats import chi2
except ImportError:
    chi2 = None


ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "data" / "random_pauli.tsv"
MASK64 = (1 << 64) - 1
GAMMA_1_2 = math.sqrt(math.pi)


def splitmix(seed: int) -> Iterator[int]:
    """Yield SplitMix64 words from a deterministic state."""
    state = seed
    while True:
        state = (state + 0x9E3779B97F4A7C15) & MASK64
        value = state
        value = ((value ^ (value >> 30)) * 0xBF58476D1CE4E5B9) & MASK64
        value = ((value ^ (value >> 27)) * 0x94D049BB133111EB) & MASK64
        yield (value ^ (value >> 31)) & MASK64


def q_gamma_half(shape: float, x: float) -> float:
    """Regularized upper incomplete gamma for positive half-integer shape."""
    steps = int(shape - 0.5)
    q = math.erfc(math.sqrt(x))
    term = 2 * math.sqrt(x) * math.exp(-x) / GAMMA_1_2
    for index in range(steps):
        q += term
        term *= x / (index + 1.5)
    return q


def chi_square_quantile(df: int) -> float:
    """Return the 0.999 chi-square quantile for odd degrees of freedom."""
    shape = df / 2
    low, high = 0.0, float(df + 20 * math.sqrt(2 * df))
    for _ in range(100):
        mid = (low + high) / 2
        if q_gamma_half(shape, mid) > 0.001:
            low = mid
        else:
            high = mid
    return low + high


def decode_integer(n: int, x: int, z: int, sign: int) -> str:
    """Decode packed bit integers by indexing the four letter values."""
    letters = "IXZY"
    body = "".join(letters[((x >> q) & 1) | (((z >> q) & 1) << 1)] for q in range(n))
    return ("-" if sign & 1 else "+") + body


def decode_letters(n: int, x: int, z: int, sign: int) -> str:
    """Decode packed bit integers with an independent pair-by-pair method."""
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


def mask_words(values: list[int], n: int) -> list[int]:
    """Clear padding bits in the last word of a word list."""
    width = (n + 63) // 64
    values = values[:width]
    if n % 64:
        values[-1] &= (1 << (n % 64)) - 1
    return values


def integer(values: Sequence[int]) -> int:
    """Combine little-endian words into one Python integer."""
    return sum(value << (64 * index) for index, value in enumerate(values))


def stream_text(values: Sequence[int]) -> str:
    """Format stream words as comma-separated fixed-width hexadecimal values."""
    return ",".join(f"{value:016x}" for value in values) if values else "-"


def checked_row(
    function: str, n: int, stream: list[int], packed: tuple[list[int], list[int], int]
) -> tuple[str, int, str, str]:
    """Check the two decoder routes and return one fixture row."""
    x, z, sign = packed
    x_words, z_words = mask_words(x, n), mask_words(z, n)
    o = decode_integer(n, integer(x_words), integer(z_words), sign)
    s = decode_letters(n, integer(x_words), integer(z_words), sign)
    if o != s:
        sys.exit("route O/S disagreement")
    return (function, n, stream_text(stream), o)


def make_rows() -> list[tuple[str, int, str, str]]:
    """Build deterministic streams across all specified widths and modes."""
    rows = []
    for n in (1, 2, 3, 63, 64, 65, 129):
        width = (n + 63) // 64
        for index in range(3):
            rng = splitmix(0xA7000000 + 101 * n + index)
            x = [next(rng) for _ in range(width)]
            z = [next(rng) for _ in range(width)]
            sign = next(rng)
            rows.append(checked_row("random_pauli", n, x + z + [sign], (x, z, sign)))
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
            rows.append(checked_row("random_pauli_nonidentity", n, stream, (x, z, sign)))
    rows.append(("random_pauli_nonidentity", 3, stream_text([0] * 1000 * 2), "ERR|+III"))
    return rows


def main() -> None:
    """Write the generated fixture for the requested date."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(dt.UTC).date().isoformat())
    args = parser.parse_args()
    quantiles = {
        df: chi2.ppf(0.999, df) if chi2 else chi_square_quantile(df)
        for df in (5, 7, 29, 31)
    }
    lines = [
        "# gen_random_pauli.py version 1; Python " + platform.python_version() +
        "; scipy.stats.chi2.ppf(0.999) (standard-library fallback if scipy is "
        "unavailable); date " + args.date,
    ]
    lines.extend(f"# quantile\t{df}\t{quantiles[df]:.12f}" for df in (5, 7, 29, 31))
    lines.append("function\tn\twords_hex\ttext")
    rows = make_rows()
    if len(rows) != 50:
        sys.exit("unexpected fixture row count")
    lines.extend("\t".join(map(str, row)) for row in rows)
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(rows)} rows to {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    sys.exit(main())
