# Random C input check

The gate runs `tools/random_check.py` after building the shared C library. Each run
uses fresh system entropy unless `RICEMATH_RANDOM_SEED` is set. Its first output
line is `random check: seed N`. Keep this seed when reporting a failure. The same
seed, header, library, and input lists give identical output and table bytes.

Run from the repository root, after building the C library:

```sh
python3 -I tools/random_check.py --self-test
python3 -I tools/random_check.py --table /tmp/random.tsv
RICEMATH_RANDOM_SEED=42 python3 -I tools/random_check.py --table /tmp/replay.tsv
python3 -I tools/random_check.py --count 10
```

The default library is `target/release/libricemath_pauli_capi.so`. Use
`RICEMATH_PAULI_LIB` or `--library PATH` for another shared library. A missing
library, missing tool, invalid range, stale exclusion list, or empty table fails
the check. The gate part is `tools/gate.d/40-random-inputs.sh`; its temporary table
is `$WORK/random.tsv`. No fixture is changed.

The tool reads every prototype in `capi/include/ricemath_pauli.h`. Scalar integer,
float, double, ratio, and uncertain-value inputs and results are eligible. The
C status/output/detail convention is supported as well as direct scalar returns.
Arrays, text, callbacks, and other structures are named, with reasons, in
`tools/random_inputs.d/not-drawn.tsv`. After a header change, review and refresh
this complete list with `python3 -I tools/random_check.py --write-not-drawn`.

There are currently eight scalar integer functions and no real-number C forms.
The self-test supplies number-form stand-ins to exercise those comparisons. For
plain integer functions the tool checks successful calls and records results; it
does not provide an independent correctness oracle. Future language and oracle
checks can read the same table.

Input sources are chosen for each parameter in this order:

1. `tools/random_inputs.d/ranges.tsv`: function (without `rm_pauli_`), input,
   low, high, kind (`integer`, `real`, or positive `log`), and reason. Integer
   bounds are inclusive. Real ranges are uniform; log ranges are uniform in
   the logarithm. Use explicit ranges when an example cannot cover the domain.
2. The `example` column of `docs/number-forms.tsv` and the module lists in
   `docs/number-forms/`. Numeric `name=value` or `name: value` pairs, including
   fractions, are accepted. Real examples are multiplied by a factor drawn
   uniformly in the logarithm from 1/4 to 4; integer examples remain fixed.
3. The `example:` section of `spec/functions/NAME.yaml`, if present, using the
   same numeric pair syntax.

Functions without an input source are counted and named as `no inputs: N`.
This alone is not a failure, but a run with no case fails. By default the tool
requests 200 cases per function; `--count N` changes this count. A domain error
redraws the case, with up to 20 retries after the initial attempt. Exhausting
these attempts fails and identifies the function and seed.

Number forms use the plain function at the inputs actually sent to the form:

- `_f32` rounds inputs to single precision. The default/`rounded` rule compares
  result bits after one rounding of the plain result to single precision.
  The `native` rule uses relative limit `F32_RELATIVE_LIMIT = 1e-4`.
- `_u` uses standard uncertainties from the absolute input value times a factor
  drawn in the logarithm from `UNCERTAINTY_LOW = 1e-6` to
  `UNCERTAINTY_HIGH = 1e-2`. Its value must match the plain double result bits;
  its uncertainty must be finite and nonnegative.
- `_ratio` and `_i64` use small integers (numerator magnitude at most 1000,
  denominator 1 through 1000). A `rounded` result matches double bits. An
  `exact` result uses `EXACT_RELATIVE_LIMIT = 1e-9` or
  `EXACT_ABSOLUTE_LIMIT = 1e-12`, whichever permits the larger difference.

These constants are defined at the top of the tool. Do not enlarge a limit or
cut a range to hide a defect. Record unresolved faults in
`tools/random_inputs.d/findings.tsv` (function, seed, inputs, actual, expected).
The named function is left out and every run prints `open findings: N`. Fix a
small C-layer or generated-form defect with a stored regression test when the
task authorizes it. A failed case reports seed, function, decimal inputs with
17 significant digits and exact bits, actual and expected results, difference,
and limit. The final failure line includes the replay command and exit code is 1.

`--table FILE` writes `# seed N`, then one line per successful call, including
forms, in declaration order (each plain function followed by its forms). Columns
are function name without the library prefix, one column per input, and result,
separated by tabs. Numeric cells are:

| Tag | Encoding |
| --- | --- |
| `d:` | 16 hexadecimal digits, IEEE double bits, most significant byte first |
| `f:` | 8 hexadecimal digits, IEEE single bits, most significant byte first |
| `i:` | Decimal integer |
| `r:` | Exact `numerator/denominator` |
| `u:` | Two `d:` values separated by a comma: value, standard uncertainty |

Tables use UTF-8 and LF line endings. Failed calls are reported but are not case
rows. Successful runs end with `random check: N cases, M functions, 0 failures`.
The self-test checks fresh seeds, byte-for-byte replay, intentional wrong results,
retry exhaustion and recovery, prototype coverage, and every number-form rule.

## Reference mode

`--reference` calls the callable named in `tools/random_reference.d/PROGRAM.tsv` (columns: function, program, callable, arguments, relative, absolute, source) for the same new inputs and compares it at 50 digits with mpmath 1.3.0. A function with the callable `none` has the reason in the last column.

The gate runs `--reference --complete`: a drawn function with no line in `tools/random_reference.d/` fails. Programs that a tool imports write no file; only `python3 -I tools/oracle/PROGRAM.py --date D` writes its table. Counts of the last run: 5 functions with a reference, 70 lines `none` (each with its reason), 0 open findings. The lines of `none` for programs that compare a GF(2) model with dense matrices or state vectors have no scalar result and no closed form; `state_work_len`, `canonical_rows_len`, `error_kind`, `error_kind_name` and `version` have no program. The regenerated `state_measure.tsv` differs from the stored file only in the Python version of its header line (the data rows are the same).
