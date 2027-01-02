"""Draw reproducible scalar C cases and compare the available number forms.

Only the Python standard library is used. See docs/random-input-check.md.
"""

from __future__ import annotations

import argparse
import ast
import contextlib
import csv
import ctypes
import importlib.util
import io
import math
import operator
import os
import random
import re
import runpy
import secrets
import struct
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

mpmath: Any
try:
    import mpmath
except ImportError:
    mpmath = None

PRECISION_ATTRIBUTE = "dps"
Value = int | float | ctypes.Structure


class ReplayRandom(random.Random):
    """Deterministic test sampling, never used for cryptographic purposes."""


ROOT = Path(__file__).resolve().parent.parent
PREFIX = "rm_pauli_"
RETRIES = 20
F32_RELATIVE_LIMIT = 1e-4
EXACT_RELATIVE_LIMIT = 1e-9
EXACT_ABSOLUTE_LIMIT = 1e-12
UNCERTAINTY_LOW = 1e-6
UNCERTAINTY_HIGH = 1e-2
SCALARS = {
    "double": ctypes.c_double,
    "float": ctypes.c_float,
    "int": ctypes.c_int,
    "unsigned int": ctypes.c_uint,
    "size_t": ctypes.c_size_t,
    "int8_t": ctypes.c_int8,
    "uint8_t": ctypes.c_uint8,
    "int16_t": ctypes.c_int16,
    "uint16_t": ctypes.c_uint16,
    "int32_t": ctypes.c_int32,
    "uint32_t": ctypes.c_uint32,
    "int64_t": ctypes.c_int64,
    "uint64_t": ctypes.c_uint64,
}


@dataclass(frozen=True)
class Argument:
    """One named C parameter with its ABI type."""

    name: str
    kind: str
    pointer: bool = False
    const: bool = False


@dataclass
class Function:
    """A supported scalar function and its result convention."""

    name: str
    inputs: list[Argument]
    result: str
    output: Argument | None = None
    detail: bool = False
    output_index: int = 0


@dataclass
class Types:
    """Recognized numeric structures and their ctypes layouts."""

    abi: dict[str, Any]
    shapes: dict[str, str]


def argument(text: str) -> Argument:
    """Parse a single named parameter, rejecting arrays and callbacks."""
    match = re.fullmatch(r"([\w\s*]+?)\s*\b(\w+)", text.strip())
    if not match:
        return Argument(text, "unsupported")
    raw, name = match.groups()
    kind = " ".join(raw.replace("const", "").replace("*", "").split())
    return Argument(name, kind, "*" in raw, "const" in raw)


def header_types(text: str) -> Types:
    """Recognize ratio and uncertain structures by their two scalar fields."""
    types = Types(SCALARS.copy(), {})
    for body, name in re.findall(r"typedef\s+struct\s*(?:\w+\s*)?\{([^}]+)\}\s*(\w+)\s*;", text):
        fields = [argument(field) for field in body.split(";") if field.strip()]
        names = [field.name for field in fields]
        if names == ["numerator", "denominator"]:
            shape = "r"
        elif names in (["value", "standard_uncertainty"], ["value", "uncertainty"]):
            shape = "u"
        else:
            continue
        if any(f.pointer or f.kind not in SCALARS for f in fields):
            continue
        types.abi[name] = type(
            name,
            (ctypes.Structure,),
            {
                "_fields_": [(f.name, SCALARS[f.kind]) for f in fields],
            },
        )
        types.shapes[name] = shape
    for original, alias in re.findall(r"typedef\s+(\w+)\s+(\w+)\s*;", text):
        if original in types.abi:
            types.abi[alias] = types.abi[original]
            if original in types.shapes:
                types.shapes[alias] = types.shapes[original]
    return types


def classify(name: str, result: str, args: list[Argument], types: Types) -> Function | str:
    """Return a scalar signature or an explicit reason for exclusion."""
    detail = bool(args and args[-1].kind == "rm_pauli_error_detail")
    params = args[:-1] if detail else args
    outputs = [a for a in params if a.pointer and not a.const]
    output = outputs[0] if len(outputs) == 1 else None
    inputs = [a for a in params if a != output]
    if "_batch" in name or (
        output and (output.name != "out" or any(a.name in {"out_len", "out_count"} for a in params))
    ):
        return "array, storage, or multiple output parameters"
    for param in params:
        if param.kind not in types.abi:
            return f"array, text, callback, or non-number structure: {param.name} ({param.kind})"
        if param.pointer and param != output and param.kind not in types.shapes:
            return f"array or pointer input: {param.name}"
    if len(outputs) > 1:
        return "array, storage, or multiple output parameters"
    if (output and result != "int32_t") or (not output and (result not in types.abi or detail)):
        return f"unsupported scalar result convention: {result}"
    return Function(
        name,
        inputs,
        output.kind if output else result,
        output,
        detail,
        params.index(output) if output else 0,
    )


def read_header(text: str) -> tuple[Types, list[Function], dict[str, str]]:
    """Read all C prototypes; never silently discard an unsupported prototype."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    types = header_types(text)
    functions, excluded = [], {}
    pattern = r"(?m)^\s*((?:const\s+)?\w+\s*\*?)\s*\b(rm_pauli_\w+)\s*\(([^;{}]*)\)\s*;"
    for result, name, raw in re.findall(pattern, text):
        params = [] if raw.strip() in ("", "void") else [argument(a) for a in raw.split(",")]
        found = classify(name, " ".join(result.split()), params, types)
        if isinstance(found, str):
            excluded[name] = found
        else:
            functions.append(found)
    declared = set(re.findall(r"\b(rm_pauli_\w+)\s*\(", text))
    parsed = {f.name for f in functions} | excluded.keys()
    if declared != parsed:
        message = f"unparsed C prototypes: {sorted(declared - parsed)}"
        raise ValueError(message)
    if not parsed:
        message = "C header contains no prototypes"
        raise ValueError(message)
    return types, functions, excluded


def rows(path: Path) -> list[dict[str, str]]:
    """Read a tab-separated source list, ignoring comments."""
    if not path.exists():
        return []
    with path.open(encoding="utf-8") as source:
        return list(
            csv.DictReader((line for line in source if not line.startswith("#")), delimiter="\t")
        )


def metadata(root: Path) -> tuple[dict, dict, set[str]]:
    """Read ranges, example/form lists and open findings in a stable order."""
    ranges: dict[str, dict] = {}
    for path in sorted((root / "tools/random_inputs.d").glob("ranges*.tsv")):
        for row in rows(path):
            ranges.setdefault(row["function"], {})[row["input"]] = row
    forms = {}
    for path in (
        root / "docs/number-forms.tsv",
        *sorted((root / "docs/number-forms").glob("*.tsv")),
    ):
        forms.update({row["function"]: row for row in rows(path)})
    findings = {row["function"] for row in rows(root / "tools/random_inputs.d/findings.tsv")}
    return ranges, forms, findings


def example_values(text: str) -> dict[str, int | float]:
    """Read numeric name=value examples without evaluating executable text."""
    out = {}
    for name, literal in re.findall(r"(\w+)\s*[:=]\s*([-+\d.eE/]+)", text):
        pieces = literal.split("/")
        value = ast.literal_eval(pieces[0])
        out[name] = value / ast.literal_eval(pieces[1]) if len(pieces) == 2 else value
    return out


def sources(function: Function, ranges: dict, forms: dict, root: Path) -> dict:
    """Choose each input's explicit range, number-form example, or spec example."""
    name = function.name.removeprefix(PREFIX)
    selected = {}
    example = example_values(forms.get(name, {}).get("example", ""))
    spec = root / "spec/functions" / f"{name}.yaml"
    if spec.exists():
        text = spec.read_text(encoding="utf-8")
        match = re.search(r"(?ms)^example:\s*(.*?)(?=^\w|\Z)", text)
        if match:
            example = example_values(match[1]) | example
    for param in function.inputs:
        explicit = ranges.get(name, {}).get(param.name)
        if explicit:
            selected[param.name] = explicit
        elif param.name in example:
            selected[param.name] = {"example": example[param.name]}
        else:
            return {}
    return selected


def draw(param: Argument, source: dict, rng: random.Random) -> int | float:
    """Draw an input using a range, or a logarithmic factor on its example."""
    if "example" in source:
        value = source["example"]
        return (
            value * math.exp(rng.uniform(math.log(1 / 4), math.log(4)))
            if param.kind
            in {
                "double",
                "float",
            }
            else int(value)
        )
    low, high = float(source["low"]), float(source["high"])
    kind = source["kind"]
    if low > high:
        message = f"inverted range for {param.name}"
        raise ValueError(message)
    if kind == "integer":
        return rng.randint(int(source["low"]), int(source["high"]))
    if kind == "real":
        return rng.uniform(low, high)
    if kind == "log" and low > 0:
        return math.exp(rng.uniform(math.log(low), math.log(high)))
    message = f"invalid range kind or log bounds for {param.name}"
    raise ValueError(message)


def numeric(kind: str, value: Value, types: Types) -> int | float:
    """Project a numeric structure onto its plain numeric value."""
    if types.shapes.get(kind) == "r":
        assert isinstance(value, ctypes.Structure)
        return value.numerator / value.denominator
    if types.shapes.get(kind) == "u":
        assert isinstance(value, ctypes.Structure)
        return value.value
    if not isinstance(value, (int, float)):
        message = f"expected scalar value for {kind}"
        raise TypeError(message)
    return value


def cell(kind: str, value: Value, types: Types) -> str:
    """Encode a scalar or number structure without decimal round trips."""
    shape = types.shapes.get(kind)
    if shape == "r":
        assert isinstance(value, ctypes.Structure)
        return f"r:{value.numerator}/{value.denominator}"
    if shape == "u":
        fields = [getattr(value, name) for name, _ in types.abi[kind]._fields_]
        return "u:" + ",".join(cell("double", field, types) for field in fields)
    if types.abi[kind] is ctypes.c_double:
        return "d:" + struct.pack(">d", value).hex()
    if types.abi[kind] is ctypes.c_float:
        return "f:" + struct.pack(">f", value).hex()
    return f"i:{value}"


def invoke(library: object, function: Function, inputs: list, types: Types) -> tuple[int, Any]:
    """Call one ABI function, honoring status and output-pointer conventions."""
    target = getattr(library, function.name)
    target.argtypes = [
        ctypes.POINTER(types.abi[a.kind]) if a.pointer else types.abi[a.kind]
        for a in function.inputs
    ]
    args = [
        ctypes.byref(value) if arg.pointer else value
        for arg, value in zip(function.inputs, inputs, strict=True)
    ]
    output = types.abi[function.result]()
    if function.output:
        target.argtypes.insert(function.output_index, ctypes.POINTER(types.abi[function.result]))
        args.insert(function.output_index, ctypes.byref(output))
    if function.detail:
        target.argtypes.append(ctypes.c_void_p)
        args.append(None)
    target.restype = ctypes.c_int32 if function.output else types.abi[function.result]
    result = target(*args)
    if function.output:
        return int(result), output if function.result in types.shapes else output.value
    return 0, result


def plain_inputs(function: Function, values: list, types: Types) -> list:
    """Apply the ABI conversion before reference calls or table serialization."""
    return [
        types.abi[arg.kind](value).value if arg.kind not in types.shapes else value
        for arg, value in zip(function.inputs, values, strict=True)
    ]


def form_inputs(function: Function, base: list, rng: random.Random, types: Types) -> list:
    """Construct rounded floats, uncertainties and small exact ratio inputs."""
    values = []
    for arg, value in zip(function.inputs, base, strict=True):
        shape = types.shapes.get(arg.kind)
        if shape == "r":
            values.append(types.abi[arg.kind](rng.randint(-1000, 1000), rng.randint(1, 1000)))
        elif shape == "u":
            uncertainty = abs(value) * math.exp(
                rng.uniform(
                    math.log(UNCERTAINTY_LOW),
                    math.log(UNCERTAINTY_HIGH),
                )
            )
            values.append(types.abi[arg.kind](value, uncertainty))
        elif function.name.endswith(("_ratio", "_i64")):
            values.append(rng.randint(-1000, 1000))
        else:
            values.append(value)
    return plain_inputs(function, values, types)


def comparison(
    form: Function, actual: Value, expected: float, mode: str, types: Types
) -> tuple[bool, float, str]:
    """Check the documented form rule, with named and fixed numeric limits."""
    value = numeric(form.result, actual, types)
    difference = abs(value - expected)
    if form.name.endswith("_u"):
        uncertainty = getattr(actual, types.abi[form.result]._fields_[1][0])
        good = math.isfinite(uncertainty) and uncertainty >= 0
        return (
            good and cell("double", value, types) == cell("double", expected, types),
            difference,
            "bits; finite nonnegative uncertainty",
        )
    if form.name.endswith("_f32") and mode != "native":
        return (
            cell("float", value, types) == cell("float", expected, types),
            difference,
            "single precision bits",
        )
    if mode == "exact" or (form.name.endswith("_f32") and mode == "native"):
        relative = F32_RELATIVE_LIMIT if mode == "native" else EXACT_RELATIVE_LIMIT
        absolute = 0 if mode == "native" else EXACT_ABSOLUTE_LIMIT
        limit = max(absolute, relative * abs(expected))
        return math.isfinite(value) and difference <= limit, difference, f"{limit:.17g}"
    return (
        cell("double", value, types) == cell("double", expected, types),
        difference,
        "double precision bits",
    )


def describe(kind: str, value: Value, types: Types) -> str:
    """Show a diagnostic decimal value and its exact table encoding."""
    return f"{numeric(kind, value, types):.17g} ({cell(kind, value, types)})"


@dataclass
class Runner:
    """Per-run data, with no persistent state or cached results."""

    seed: int
    types: Types
    library: Any
    table: Any
    failures: int = 0
    cases: int = 0
    functions: int = 0

    def failure(
        self,
        function: Function,
        inputs: list,
        results: tuple[str, str, float | str, str],
    ) -> None:
        """Print one complete, replayable failed-case diagnostic."""
        self.failures += 1
        actual, expected, difference, limit = results
        details = ", ".join(
            f"{arg.name}={describe(arg.kind, value, self.types)}"
            for arg, value in zip(function.inputs, inputs, strict=True)
        )
        print(
            f"seed {self.seed}; function {function.name}; inputs [{details}]; "
            f"actual {actual}; expected {expected}; difference {difference}; limit {limit}"
        )

    def record(self, function: Function, inputs: list, result: Value) -> None:
        """Append one accepted C call to the table."""
        cells = [
            cell(a.kind, value, self.types)
            for a, value in zip(function.inputs, inputs, strict=True)
        ]
        self.table.write(
            "\t".join(
                [
                    function.name.removeprefix(PREFIX),
                    *cells,
                    cell(function.result, result, self.types),
                ]
            )
            + "\n"
        )
        self.cases += 1

    def sample(self, function: Function, source: dict, count: int, rng: random.Random) -> list:
        """Draw valid cases, with at most twenty retries after the initial call."""
        accepted = []
        for _ in range(count):
            values = []
            status = 1
            for _attempt in range(RETRIES + 1):
                values = [draw(arg, source[arg.name], rng) for arg in function.inputs]
                values = form_inputs(function, values, rng, self.types)
                status, result = invoke(self.library, function, values, self.types)
                if status == 0:
                    self.record(function, values, result)
                    accepted.append(values)
                    break
            else:
                self.failure(
                    function,
                    values,
                    (f"status {status}", "valid case", "n/a", "20 retries"),
                )
        if accepted:
            self.functions += 1
        return accepted

    def check_form(
        self, form: Function, base: Function, cases: list, mode: str, rng: random.Random
    ) -> None:
        """Compare each number form against the plain call at its actual inputs."""
        valid = 0
        for inputs in cases:
            values = []
            for _attempt in range(RETRIES + 1):
                values = form_inputs(form, inputs, rng, self.types)
                reference = [
                    numeric(a.kind, v, self.types) for a, v in zip(form.inputs, values, strict=True)
                ]
                status, expected = invoke(self.library, base, reference, self.types)
                if status:
                    continue
                status, actual = invoke(self.library, form, values, self.types)
                if status:
                    self.failure(
                        form,
                        values,
                        (
                            f"status {status}",
                            describe(base.result, expected, self.types),
                            "n/a",
                            "success for valid plain inputs",
                        ),
                    )
                    break
                self.record(form, values, actual)
                valid += 1
                good, difference, limit = comparison(form, actual, expected, mode, self.types)
                if not good:
                    self.failure(
                        form,
                        values,
                        (
                            describe(form.result, actual, self.types),
                            describe(base.result, expected, self.types),
                            difference,
                            limit,
                        ),
                    )
                break
            else:
                self.failure(
                    form,
                    values,
                    ("no valid plain case", "valid case", "n/a", "20 retries"),
                )
        if valid:
            self.functions += 1


def check_coverage(root: Path, excluded: dict[str, str]) -> None:
    """Require a current, complete exclusion list rather than silently skip APIs."""
    recorded = {
        row["function"]: row["reason"] for row in rows(root / "tools/random_inputs.d/not-drawn.tsv")
    }
    wanted = {name.removeprefix(PREFIX): reason for name, reason in excluded.items()}
    if recorded != wanted:
        message = "not-drawn.tsv is stale; run tools/random_check.py --write-not-drawn"
        raise ValueError(message)


def execute(runner: Runner, functions: list[Function], count: int, root: Path) -> int:
    """Sample base APIs and compare their forms, in header declaration order."""
    ranges, forms, findings = metadata(root)
    rng = ReplayRandom(runner.seed)
    by_name = {f.name: f for f in functions}
    variants = {
        f.name
        for f in functions
        if f.name.endswith(("_f32", "_u", "_ratio", "_i64")) and f.name.rsplit("_", 1)[0] in by_name
    }
    no_inputs = []
    print(f"open findings: {len(findings)}")
    for function in functions:
        name = function.name.removeprefix(PREFIX)
        if name in findings or function.name in variants:
            continue
        source = sources(function, ranges, forms, root)
        if not source and function.inputs:
            no_inputs.append(name)
            no_inputs.extend(
                form.removeprefix(PREFIX)
                for form in sorted(variants)
                if form.rsplit("_", 1)[0] == function.name
                and form.removeprefix(PREFIX) not in findings
            )
            continue
        accepted = runner.sample(function, source, count, rng)
        for suffix, column in (
            ("_f32", "f32"),
            ("_u", "uncertain"),
            ("_ratio", "ratio"),
            ("_i64", "integer"),
        ):
            form = by_name.get(function.name + suffix)
            if form and name + suffix not in findings:
                runner.check_form(
                    form,
                    function,
                    accepted,
                    forms.get(name, {}).get(column, "rounded"),
                    rng,
                )
    print(f"no inputs: {len(no_inputs)}" + ("; " + ", ".join(no_inputs) if no_inputs else ""))
    if runner.cases == 0:
        runner.failures += 1
        print("random check: table has no case")
    if runner.failures:
        print(
            f"random check: {runner.failures} failures; "
            f"repeat with RICEMATH_RANDOM_SEED={runner.seed}"
        )
        return 1
    print(f"random check: {runner.cases} cases, {runner.functions} functions, 0 failures")
    return 0


MPMATH_VERSION = "1.3.0"
REFERENCE_DIGITS = 50


def load_mpmath() -> ModuleType | None:
    """Return mpmath at the fixed version, or None (the caller fails, never skips)."""
    return mpmath if mpmath is not None and mpmath.__version__ == MPMATH_VERSION else None


def program_callables(root: Path, table: list[dict[str, str]]) -> dict[str, Any]:
    """Import each oracle program named in the list as a module (it writes no file)."""
    modules: dict[str, Any] = {}
    for row in table:
        name = row["program"]
        if name in modules or row["callable"] == "none":
            continue
        path = root / "tools/oracle" / name
        spec = importlib.util.spec_from_file_location(path.stem, path)
        if spec is None or spec.loader is None:
            message = f"cannot import {path}"
            raise ValueError(message)
        module = importlib.util.module_from_spec(spec)
        sys.dont_write_bytecode = True
        try:
            spec.loader.exec_module(module)
        except ImportError as error:
            message = f"cannot import {name}: {error}"
            raise ValueError(message) from error
        modules[name] = module
    return modules


def reference_table(root: Path) -> list[dict[str, str]]:
    """Read every PROGRAM.tsv of the list of references."""
    table: list[dict[str, str]] = []
    for path in sorted((root / "tools/random_reference.d").glob("*.tsv")):
        table.extend(rows(path))
    return table


def reference_failure(
    seed: int, function: Function, inputs: list, result: tuple[str, str, str, str], types: Types
) -> None:
    """Print one failed reference case with everything needed to replay it."""
    details = ", ".join(
        f"{arg.name}={describe(arg.kind, value, types)}"
        for arg, value in zip(function.inputs, inputs, strict=True)
    )
    actual, expected, difference, limit = result
    print(
        f"seed {seed}; function {function.name}; inputs [{details}]; rust {actual}; "
        f"reference {expected}; difference {difference}; limit {limit}"
    )


@dataclass
class ReferenceJob:
    """The inputs of one reference run."""

    seed: int
    root: Path
    functions: list[Function]
    types: Types
    library: object
    count: int
    override: dict[str, Any] | None = None
    complete: bool = False


def compare_reference(
    job: ReferenceJob,
    function: Function,
    row: dict[str, str],
    call: Callable[..., float],
    rng: random.Random,
) -> tuple[int, int]:
    """Compare one function on new inputs; return the cases compared and the failures."""
    source = sources(function, *metadata(job.root)[:2], job.root)
    names = row["arguments"].split(",")
    if not source or names != [a.name for a in function.inputs]:
        print(f"random check: reference {row['function']}: no inputs or wrong argument order")
        return 0, 1
    compared = failures = 0
    for _ in range(job.count):
        values = form_inputs(
            function, [draw(a, source[a.name], rng) for a in function.inputs], rng, job.types
        )
        status, actual = invoke(job.library, function, values, job.types)
        if status:
            continue  # an invalid draw: the table mode reports such cases
        compared += 1
        mine = mpmath.mpf(numeric(function.result, actual, job.types))
        theirs = mpmath.mpf(call(*values))
        limit = max(mpmath.mpf(row["absolute"]), mpmath.mpf(row["relative"]) * abs(theirs))
        if abs(mine - theirs) > limit:
            failures += 1
            results = (
                mpmath.nstr(mine, 20),
                mpmath.nstr(theirs, 20),
                mpmath.nstr(abs(mine - theirs), 5),
                str(limit),
            )
            reference_failure(job.seed, function, values, results, job.types)
    return compared, failures


def reference_run(job: ReferenceJob) -> int:
    """Compare the Rust result with a 50 digit mpmath result on new random inputs."""
    if load_mpmath() is None:
        print(f"MISSING TOOL: mpmath (version {MPMATH_VERSION})")
        return 1
    setattr(mpmath.mp, PRECISION_ATTRIBUTE, REFERENCE_DIGITS)
    findings = metadata(job.root)[2]
    table = {row["function"]: row for row in reference_table(job.root)}
    modules = program_callables(job.root, list(table.values())) if job.override is None else {}
    rng = ReplayRandom(job.seed)
    failures = compared = no_line = done = 0
    none = sum(
        1
        for r in table.values()
        if r["callable"] == "none" and r["function"] not in ("dense", "model")
    )
    for function in job.functions:
        name = function.name.removeprefix(PREFIX)
        row = table.get(name)
        if name in findings:
            continue
        if row is None:
            no_line += 1
        elif row["callable"] != "none":
            call = (job.override or {}).get(name) or getattr(
                modules[row["program"]], row["callable"]
            )
            done += 1
            cases, bad = compare_reference(job, function, row, call, rng)
            compared += cases
            failures += bad
    print(
        f"reference: {done} functions, none: {none}, no line: {no_line}, "
        f"open findings: {len(findings)}"
    )
    if job.complete and no_line:
        failures += 1
        print(f"random check: {no_line} drawn functions have no line in tools/random_reference.d/")
    if compared == 0:
        failures += 1
        print("random check: no reference case was compared")
    if failures:
        print(f"random check: {failures} failures; repeat with RICEMATH_RANDOM_SEED={job.seed}")
        return 1
    print(f"random check: {compared} reference cases, {done} functions, 0 failures")
    return 0


def reference_self_test() -> int:
    """Prove that a wrong reference gives the exit code 1 and a full diagnostic."""
    header = "int32_t rm_pauli_words(size_t n, size_t *out, rm_pauli_error_detail *detail);"
    types, functions, _ = read_header(header)

    def fake(n: int, out: object, _detail: object) -> int:
        # The pointer argument is a byref object; its target is the output variable.
        operator.attrgetter("_obj")(out).value = (n + 63) // 64
        return 0

    fake.argtypes = None  # type: ignore[attr-defined]
    library = type("Library", (), {"rm_pauli_words": staticmethod(fake)})()
    buffer = io.StringIO()
    codes = []
    for call in (lambda n: (n + 63) // 64, lambda n: (n + 63) // 64 + 1):
        with contextlib.redirect_stdout(buffer):
            job = ReferenceJob(7, ROOT, functions, types, library, 3, {"words": call})
            codes.append(reference_run(job))
    text = buffer.getvalue()
    want = ("seed 7; function rm_pauli_words; inputs [n=", "rust ", "reference ", "difference ")
    good = codes == [0, 1] and all(x in text for x in want)
    good = good and "repeat with RICEMATH_RANDOM_SEED=7" in text
    if not good:
        print(f"random check: reference self-test failed: {codes}\n{text}")
        return 1
    return 0


def seed_value() -> int:
    """Use an explicit replay seed, or fresh system entropy on every run."""
    return (
        int(os.environ["RICEMATH_RANDOM_SEED"])
        if "RICEMATH_RANDOM_SEED" in os.environ
        else secrets.randbits(63)
    )


def main() -> int:
    """Run the checker, or its stand-in tests, without third-party modules."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--count", type=int, default=200)
    parser.add_argument("--table", type=Path)
    parser.add_argument("--library", type=Path)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--reference", action="store_true")
    parser.add_argument("--complete", action="store_true")
    parser.add_argument("--write-not-drawn", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    seed = seed_value()
    print(f"random check: seed {seed}", flush=True)
    if args.count <= 0:
        print("random check: --count must be positive")
        print(f"random check: 1 failures; repeat with RICEMATH_RANDOM_SEED={seed}")
        return 1
    try:
        types, functions, excluded = read_header(
            (ROOT / "capi/include/ricemath_pauli.h").read_text(encoding="utf-8")
        )
        if args.write_not_drawn:
            text = "function\treason\n" + "".join(
                f"{name.removeprefix(PREFIX)}\t{reason}\n" for name, reason in excluded.items()
            )
            (ROOT / "tools/random_inputs.d/not-drawn.tsv").write_text(text, encoding="utf-8")
            return 0
        check_coverage(ROOT, excluded)
        library = args.library or Path(
            os.environ.get("RICEMATH_PAULI_LIB", ROOT / "target/release/libricemath_pauli_capi.so")
        )
        loaded = ctypes.CDLL(str(library.resolve()))
        if args.reference:
            job = ReferenceJob(
                seed, ROOT, functions, types, loaded, args.count, complete=args.complete
            )
            return reference_run(job)
        with (
            args.table.open("w", encoding="utf-8", newline="\n")
            if args.table
            else contextlib.nullcontext(io.StringIO()) as table
        ):
            table.write(f"# seed {seed}\n")
            return execute(Runner(seed, types, loaded, table), functions, args.count, ROOT)
    except (
        OSError,
        ValueError,
        AttributeError,
        OverflowError,
        ZeroDivisionError,
    ) as error:
        print(f"random check: {error}")
        print(f"random check: 1 failures; repeat with RICEMATH_RANDOM_SEED={seed}")
        return 1


def self_test() -> int:
    """Exercise the real sampling and comparison paths with stand-in C calls."""
    # The stand-in suite is kept separate so production execution never imports it.
    path = ROOT / "tools/random_check_self_test.py"
    namespace = runpy.run_path(str(path), init_globals={"checker": sys.modules[__name__]})
    return namespace["run"]() or reference_self_test()


if __name__ == "__main__":
    sys.exit(main())
