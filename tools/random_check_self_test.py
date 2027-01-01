"""Stand-in tests for the scalar random checker; run through --self-test."""

from __future__ import annotations

import contextlib
import ctypes
import io
import os
import tempfile
from pathlib import Path
from typing import TYPE_CHECKING
from unittest.mock import patch

if TYPE_CHECKING:
    from collections.abc import Callable

    from random_check import Types

# Supplied by runpy.run_path; no import search path change is needed with python -I.
checker = globals()["checker"]
HEADER = """
typedef struct ratio { int64_t numerator; int64_t denominator; } ratio;
typedef struct uncertain { double value; double standard_uncertainty; } uncertain;
double rm_pauli_square(double x);
float rm_pauli_square_f32(float x);
uncertain rm_pauli_square_u(uncertain x);
double rm_pauli_square_ratio(ratio x);
double rm_pauli_square_i64(int64_t x);
int32_t rm_pauli_retry(double x, double *out, rm_pauli_error_detail *detail);
const char *rm_pauli_text(void);
int32_t rm_pauli_array(const double *values, size_t len, double *out);
"""


class Call:
    """A callable with the same assignable ABI attributes as ctypes exports."""

    def __init__(self, operation: Callable[..., object]) -> None:
        """Keep a stand-in mathematical operation."""
        self.operation = operation
        self.argtypes = []
        self.restype = None
        self.calls = 0

    def __call__(self, *values: object) -> object:
        """Count calls, then apply the chosen operation."""
        self.calls += 1
        return self.operation(*values)


class Library:
    """A deterministic collection of scalar number-form stand-ins."""

    def __init__(self, types: Types, *, wrong: bool = False) -> None:
        """Provide correct forms, with an optional intentional f32 fault."""
        operations: dict[str, Callable[..., object]] = {
            "square": lambda x: x * x,
            "square_f32": lambda x: ctypes.c_float(x * x + int(wrong)).value,
            "square_u": lambda x: types.abi["uncertain"](
                x.value * x.value,
                2 * abs(x.value) * x.standard_uncertainty,
            ),
            "square_ratio": lambda x: (x.numerator / x.denominator) ** 2,
            "square_i64": lambda x: float(x * x),
        }
        for name, operation in operations.items():
            setattr(self, checker.PREFIX + name, Call(operation))
        self.rm_pauli_retry = Call(lambda *_args: 1)


def sample(root: Path, seed: int, *, wrong: bool = False) -> tuple[int, str, str]:
    """Run production execution against the stand-in and capture both outputs."""
    types, functions, _ = checker.read_header(HEADER)
    table, stdout = io.StringIO(), io.StringIO()
    runner = checker.Runner(seed, types, Library(types, wrong=wrong), table)
    with contextlib.redirect_stdout(stdout):
        print(f"random check: seed {seed}")
        table.write(f"# seed {seed}\n")
        status = checker.execute(runner, [f for f in functions if not f.output], 8, root)
    return status, stdout.getvalue(), table.getvalue()


def make_inputs(root: Path) -> None:
    """Create ephemeral example metadata, never stored fixture values."""
    folder = root / "tools/random_inputs.d"
    folder.mkdir(parents=True)
    (folder / "ranges.tsv").write_text(
        "function\tinput\tlow\thigh\tkind\nsquare\tx\t-10\t10\treal\n",
        encoding="utf-8",
    )


def test_seeds(root: Path) -> None:
    """Fresh entropy changes cases; a supplied seed repeats every byte."""
    with patch.dict(os.environ, {}, clear=True):
        first, second = checker.seed_value(), checker.seed_value()
    assert first != second
    fresh_a, fresh_b = sample(root, first), sample(root, second)
    assert fresh_a[2] != fresh_b[2]
    assert fresh_a[1].startswith(f"random check: seed {first}\n")
    print("self-test: fresh seeds: PASS")
    with patch.dict(os.environ, {"RICEMATH_RANDOM_SEED": "123456"}, clear=True):
        assert checker.seed_value() == 123456
        replay_a = sample(root, checker.seed_value())
        replay_b = sample(root, checker.seed_value())
    assert replay_a == replay_b
    assert replay_a[0] == 0, replay_a[1]
    print("self-test: seed replay: PASS")


def test_failure(root: Path) -> None:
    """An intentionally wrong result reports every replay detail and exit code 1."""
    status, output, _ = sample(root, 42, wrong=True)
    assert status == 1
    for text in (
        "seed 42",
        "rm_pauli_square_f32",
        "inputs [x=",
        "(f:",
        "actual ",
        "expected ",
        "difference ",
        "limit ",
        "repeat with RICEMATH_RANDOM_SEED=42",
    ):
        assert text in output, output
    assert output.splitlines()[-1].startswith("random check: 8 failures;")
    print("self-test: wrong result: PASS")


def test_retries() -> None:
    """A permanently invalid range fails after the documented retry bound."""
    types, functions, _ = checker.read_header(HEADER)
    library = Library(types)
    runner = checker.Runner(9, types, library, io.StringIO())
    retry = next(f for f in functions if f.name == "rm_pauli_retry")
    source = {"x": {"low": "1", "high": "2", "kind": "real"}}
    with contextlib.redirect_stdout(io.StringIO()):
        assert runner.sample(retry, source, 1, checker.ReplayRandom(9)) == []
    assert library.rm_pauli_retry.calls == checker.RETRIES + 1
    assert runner.failures == 1
    library.rm_pauli_retry = Call(
        lambda _x, out, _detail: (
            setattr(ctypes.cast(out, ctypes.POINTER(ctypes.c_double)).contents, "value", 4) or 0
        )
    )
    runner.failures = 0
    assert len(runner.sample(retry, source, 1, checker.ReplayRandom(9))) == 1
    assert runner.failures == 0
    print("self-test: retry limit: PASS")


def test_header(root: Path) -> None:
    """Every parsed header export is either drawn or named with a reason."""
    types, functions, excluded = checker.read_header(HEADER)
    assert len(functions) == 6
    assert set(excluded) == {"rm_pauli_text", "rm_pauli_array"}
    text = (checker.ROOT / "capi/include/ricemath_pauli.h").read_text(encoding="utf-8")
    _, real, rejected = checker.read_header(text)
    checker.check_coverage(checker.ROOT, rejected)
    assert len(real) == 8
    assert types.shapes == {"ratio": "r", "uncertain": "u"}
    try:
        checker.check_coverage(root, excluded)
    except ValueError:
        pass
    else:
        message = "missing exclusion list was accepted"
        raise AssertionError(message)
    _, extra, rejected = checker.read_header(
        "int32_t rm_pauli_fill(double x, double *out, size_t out_len);\n"
        "int32_t rm_pauli_batch(double x, double *out);\n"
        "int32_t rm_pauli_first(double *out, double x, rm_pauli_error_detail *detail);\n"
    )
    assert len(extra) == 1
    assert extra[0].output_index == 0
    assert set(rejected) == {"rm_pauli_fill", "rm_pauli_batch"}
    print("self-test: header coverage: PASS")


def test_forms(root: Path) -> None:
    """Exercise all table tags and bit/relative/uncertainty comparison rules."""
    status, output, table = sample(root, 123456)
    assert status == 0, output
    assert "40 cases, 5 functions, 0 failures" in output
    for name, tag in (
        ("square", "d:"),
        ("square_f32", "f:"),
        ("square_u", "u:d:"),
        ("square_ratio", "r:"),
        ("square_i64", "i:"),
    ):
        assert f"{name}\t{tag}" in table
    types, functions, _ = checker.read_header(HEADER)
    by_name = {f.name: f for f in functions}
    f32, uncertain = by_name["rm_pauli_square_f32"], by_name["rm_pauli_square_u"]
    assert checker.comparison(f32, 1.00001, 1, "native", types)[0]
    assert not checker.comparison(f32, 1.001, 1, "native", types)[0]
    ratio = by_name["rm_pauli_square_ratio"]
    assert checker.comparison(ratio, 1 + 1e-10, 1, "exact", types)[0]
    assert not checker.comparison(ratio, 1 + 1e-7, 1, "exact", types)[0]
    assert not checker.comparison(uncertain, types.abi["uncertain"](1, -1), 1, "", types)[0]
    assert not checker.comparison(uncertain, types.abi["uncertain"](1, float("nan")), 1, "", types)[
        0
    ]
    assert checker.comparison(ratio, 5e-13, 0, "exact", types)[0]
    assert not checker.comparison(ratio, 2e-12, 0, "exact", types)[0]
    metadata = checker.metadata(root)
    with patch.object(checker, "metadata", return_value=(*metadata[:2], {"square_f32"})):
        status, output, table = sample(root, 3)
    assert status == 0
    assert "open findings: 1" in output
    assert "square_f32\t" not in table
    with patch.object(checker, "sources", return_value={}):
        status, output, _ = sample(root, 3)
    assert status == 1
    assert "no inputs: 5" in output
    assert "repeat with RICEMATH_RANDOM_SEED=3" in output
    print("self-test: number forms: PASS")


def run() -> int:
    """Run all stand-in assertions, each independent of the real C library."""
    with tempfile.TemporaryDirectory(prefix="random-check-self-test-") as folder:
        root = Path(folder)
        make_inputs(root)
        test_seeds(root)
        test_failure(root)
        test_retries()
        test_header(root)
        test_forms(root)
    return 0
