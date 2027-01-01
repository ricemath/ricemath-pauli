# Exact numbers in Rust

An exact number has no measurement in it: an integer, a fraction of two integers in a
formula, a number defined by a standard, or a mathematical constant such as pi or ln 10.
Round it to the float type only once. The owner set this rule on 2026-12-24.

The arithmetic rule has seven parts:

a. Write a fraction as two integers and one division in the float type:
   `1.0 / 3.0`, never `0.3333333333333333`.
b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes the one fraction
   `3/2`, written as `3.0 / 2.0`.
c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
   otherwise multiply by one constant.
d. For an integer exponent, use a product or `powi`. For `1/2`, use `sqrt`; for
   `1/3`, use `cbrt`. For another fixed `p/q`, use `pow` with the one constant.
e. Take mathematical constants from `core::f64::consts` or `core::f32::consts`.
   Otherwise use one constant with 17 significant digits and its exact formula in
   a comment. Keep every digit of a number defined by a standard.
f. Write a power of ten as `1eN`, with `N` zero or positive. For a negative power,
   divide instead: `x / 1e7`.
g. A measured, fitted, or chosen number is not exact. Write it as its source
   prints it, and mark it `cited` with the citation used by its documentation.

`python3 -I tools/check_exact_numbers.py` checks the files listed in
`tools/exact_scope.txt`. It uses integer rational arithmetic to accept decimal
literals whose values are integers or fractions with power-of-two denominators.
For example, `2.0`, `0.125`, and `1e3` pass without a mark. It rejects each other
unmarked decimal literal with exit code 1 and a diagnostic of the form:

```text
src/example.rs:3: literal 0.3333333333333333 is not exact; use a fraction or mark
```

The marks are line comments. After whitespace, the comment must start with the
mark; `// note: cited: source` does not count. Every opening or single-line mark
requires text after its colon, even when that line contains no decimal literal.

| Mark | Permitted purpose |
|---|---|
| `// cited: <source>` | Measured, fitted, or chosen numbers on that line, citing their documentation source |
| `// cited-begin: <source>` through `// cited-end` | A region of those numbers |
| `// exact-ok: <reason>` | An algorithm tolerance or limit on that line, never a formula number |
| `// exact-ok-begin: <reason>` through `// exact-ok-end` | Only a table of mathematical constants; give the exact formula or generator in the reason |

The check validates the presence of mark text. Review must still establish that
the source or reason supports the number and that each mark has its permitted
purpose. The check does not prove the arithmetic transformations in parts b to f.

The scanner ignores comments (including nested block comments), strings, raw
strings, and character literals. Lifetimes remain code. It distinguishes decimal
literals from integers with integer suffixes, base-prefixed integers, tuple
indices, ranges, and method calls on integers. It stops at a standalone
`#[cfg(test)]` line in code, so test-only numbers are outside this check.

The initial scope contains **17 files**, sorted by path. It includes every tracked
hand-written Rust source file under `src/`; no hand-written source file is out of
the scope. Generated files stay outside the scope, including files under a folder
named `generated` or whose first comment says that a tool writes that file. No
existing library number or public name was changed to establish this scope. A task
that adds a source file with new functions adds its path to the scope.

The gate step `tools/gate.d/15-exact-numbers.sh` runs the in-memory self-test first,
then the scope check. Run them directly with:

```sh
python3 -I tools/check_exact_numbers.py --self-test
python3 -I tools/check_exact_numbers.py
```

The self-test covers the accepted and rejected forms specified by the task,
including empty mark text, mark boundaries, suffixes, nesting, and diagnostic line
numbers. It does not read the scope.
