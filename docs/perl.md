# Perl binding

## Status

`perl/` contains Math::RiceMath::Pauli 0.1.1. It is not on CPAN and has not been
published. Use it from this repository or build a local distribution tarball.

## Why this route

FFI::Platypus 2.x calls the [C library](c-api.md), which calls the Rust core.
The binding has no mathematical implementation of its own. Results use the same
integer words and phases as the core; no floating point or tolerance is involved.
FFI::Platypus is the only runtime dependency. Test2::V0 is required for tests.

## Setup

Use Perl 5.20 or later with FFI::Platypus 2.00 or later installed. From the repository root:

```sh
nice -n 10 cargo build --offline --locked --release -j 2 -p ricemath-pauli-capi
perl -Iperl/lib perl/examples/example.pl
```

The loader looks for `target/release/libricemath_pauli_capi.so` on Linux and
`target/release/libricemath_pauli_capi.dylib` on macOS. Set `RICEMATH_PAULI_LIB`
to an explicit shared-library path to override that default, including after
installing the Perl distribution outside this checkout. The tarball does not bundle
the C library. Loading the Perl module defers loading FFI and the library until the
first function call. There are no default exports; request names explicitly:

```text
use Math::RiceMath::Pauli qw(parse_pauli write_pauli);
```

## API

Every name in `@EXPORT_OK` appears below. Function arguments are positional.
`n` is a qubit count (1 to 16384 for quantum values), and `q`, `a`, `b`, `control`
and `target` are zero-based qubit indices. A word is an unsigned 64-bit integer.

- A Pauli hash reference is `{n => ..., x => [...], z => [...], phase => ...}`.
  Each array has `words(n)` words with padding bits clear. The phase is the exponent
  of `i`, from 0 through 3; qubit 0 is the lowest bit and `(x,z) = (1,1)` denotes Y.
- A tableau hash reference is `{n => ..., bits => [...], signs => [...]}`. Use
  `tableau_bits_len(n)` and `tableau_signs_len(n)` words respectively. Rows are X
  generator images first, then Z generator images, with x words before z words.
- `p`, `a`, `b` and `out` denote Pauli values where used in Pauli operations;
  `t`, `first`, `second` and tableau `out` denote tableaux. `work` for
  synthesis is a separate tableau; `work` for `conjugate_inverse` is an array of
  at least `2 * words(n)` words. Do not share output arrays with inputs.
- `x`, `z`, `bits`, `signs` and `work` word arrays are array references, not sizes.
  Parsers fill their arrays and return a new hash reference. Pauli parse arrays
  must have equal capacity. `s` is text; normal text puts qubit 0 first,
  reversed text puts it last, and sparse text names nonidentity qubits.
- A gate is `{kind => ..., a => ..., b => ...}`; omitted indices default to zero.
  Kinds 0 through 8 are H, S, S adjoint, X, Y, Z, CX, CZ and SWAP. `gates` and
  circuit `out` are array references. Preallocate output capacity with `undef`
  entries; use the bound functions for synthesis. Only a returned count prefix
  contains output gates.
- `rng` is a code reference returning independent uniform unsigned 64-bit words.
  The binding supplies the C callback context. An exception is rethrown unchanged
  after the C call returns; no further user callbacks run after that exception.
- Mutating functions update caller storage and return the updated hash reference,
  except where a count or gate array is stated. `w` is an optional scalar reference
  receiving the same text that the writer returns. Predicates return integer 0 or 1.

| Function | Arguments | Result |
| --- | --- | --- |
| `words` | `n` | Integer |
| `tableau_bits_len` | `n` | Integer |
| `tableau_signs_len` | `n` | Integer |
| `weight` | `p` | Integer |
| `support` | `p` | Array reference of ascending support indices |
| `product` | `a, b, out` | Updated output hash reference |
| `symplectic_inner_product` | `a, b` | Integer bit |
| `commutes` | `a, b` | Integer predicate |
| `is_symplectic` | `n, bits` | Integer predicate |
| `conjugate` | `t, p, out` | Updated output hash reference |
| `compose` | `first, second, out` | Updated `out` tableau for `second * first` |
| `inverse` | `t, out` | Updated output hash reference |
| `conjugate_inverse` | `t, p, out, work` | Updated output hash reference |
| `random_clifford` | `out, rng` | Updated output hash reference |
| `random_pauli` | `out, rng` | Updated output hash reference |
| `random_pauli_nonidentity` | `out, rng` | Updated output hash reference |
| `apply_h` | `t, q` | Updated output hash reference |
| `apply_s` | `t, q` | Updated output hash reference |
| `apply_s_dag` | `t, q` | Updated output hash reference |
| `apply_x` | `t, q` | Updated output hash reference |
| `apply_y` | `t, q` | Updated output hash reference |
| `apply_z` | `t, q` | Updated output hash reference |
| `apply_sqrt_x` | `t, q` | Updated output hash reference |
| `apply_sqrt_x_dag` | `t, q` | Updated output hash reference |
| `apply_sqrt_y` | `t, q` | Updated output hash reference |
| `apply_sqrt_y_dag` | `t, q` | Updated output hash reference |
| `parse_tableau` | `s, bits, signs` | Parsed hash reference; fills supplied arrays |
| `write_tableau` | `t, w` | Text; also fills optional `w` |
| `parse_pauli` | `s, x, z` | Parsed hash reference; fills supplied arrays |
| `parse_pauli_sparse` | `s, n, x, z` | Parsed hash reference; fills supplied arrays |
| `parse_pauli_reversed` | `s, x, z` | Parsed hash reference; fills supplied arrays |
| `write_pauli` | `p, w` | Text; also fills optional `w` |
| `write_pauli_sparse` | `p, w` | Text; also fills optional `w` |
| `write_pauli_reversed` | `p, w` | Text; also fills optional `w` |
| `apply_cx` | `t, control, target` | Updated output hash reference |
| `apply_cz` | `t, a, b` | Updated output hash reference |
| `apply_swap` | `t, a, b` | Updated output hash reference |
| `apply_cy` | `t, control, target` | Updated output hash reference |
| `apply_iswap` | `t, a, b` | Updated output hash reference |
| `apply_iswap_dag` | `t, a, b` | Updated output hash reference |
| `apply_sqrt_xx` | `t, a, b` | Updated output hash reference |
| `apply_sqrt_xx_dag` | `t, a, b` | Updated output hash reference |
| `apply_sqrt_yy` | `t, a, b` | Updated output hash reference |
| `apply_sqrt_yy_dag` | `t, a, b` | Updated output hash reference |
| `apply_sqrt_zz` | `t, a, b` | Updated output hash reference |
| `apply_sqrt_zz_dag` | `t, a, b` | Updated output hash reference |
| `apply_gate` | `t, gate` | Updated output hash reference |
| `apply_circuit` | `t, gates` | Updated output hash reference |
| `invert_circuit` | `n, gates, out` | Updated `out` gate array reference |
| `cancel_inverse_pairs` | `n, gates` | Number of gates retained in `gates` |
| `propagate_pauli` | `gates, p` | Updated output hash reference |
| `propagate_pauli_back` | `gates, p` | Updated output hash reference |
| `synthesis_bound` | `n` | Integer |
| `synthesize` | `t, work, gates` | Number of gates written; leaves identity in `work` |
| `pauli_to_z_bound` | `n` | Integer |
| `pauli_to_z_circuit` | `p, gates` | `[count, target]`; rejects identity and imaginary phases |

## Errors

Catch errors with `eval`, save `$@` immediately, and check `->isa` before using
accessors. C failures throw subclasses of `Math::RiceMath::Pauli::Error`:
`InvalidInput`, `SizeMismatch`, `NotSymplectic`, `Parse`, `BufferTooSmall`,
`NullPointer`, `Panic` and `UnknownError` (kinds 1 through 8).

Accessors are `status` (the C code), `kind`, `kind_name`, `field` (the core input
name), `reason`, `position` (the C argument index, zero-based), `expected`, `found`,
`index`, `expected_value` and `found_value`. Optional numeric details are `undef`
unless set by C. `index` is the byte offset for parse errors; it differs from the
argument `position`. The exception string contains its kind, field and reason.
Output storage may have changed when a call fails.

`Math::RiceMath::Pauli::Error::LibraryNotFound` names the override and default
library locations. It has no C detail fields. A random callback's exception is
preserved as the original exception rather than wrapped as a C error.

## Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps run `perl -c` on
all Perl sources, `podchecker -warnings -warnings` on modules, perlcritic at
severity 3 with `perl/.perlcriticrc`, and perltidy with `perl/.perltidyrc`, comparing
formatted output with the source. Lint exceptions must use
`## no critic (Policy::Name) -- reason` with the actual policy and a reason.
No new dependency is needed by the example or packaging tests.

The prove step requires FFI::Platypus and Test2::V0; it reports a skip if either
is missing. It builds the C shared library, generates native fixture results,
and runs `prove -I perl/lib -r perl/t` with `RICEMATH_PAULI_LIB` and
`RICEMATH_PAULI_RESULTS` set to the generated paths. `10-replay.t` compares every
fixture result with the binding, including words and error details.

`20-docs.t` runs the example, checks each output line against this document,
compares the Perl block with the script, and checks all exports appear in the API
table. `21-dist.t` copies the manifest files to a temporary directory outside the
checkout, runs `perl Makefile.PL`, `make distcheck` and `make dist`, and checks that
a nonempty tarball was made. It skips with a reason if `make` is unavailable and
cleans its temporary directory. It never publishes or creates build files in `perl/`.

## Example

Run `perl -Iperl/lib perl/examples/example.pl` after Setup. The example uses text
parsing, Pauli arithmetic, tableau gates, and a caught invalid-index error.

```perl
package main;
use 5.020;
use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Pauli qw(parse_pauli product write_pauli weight
    parse_tableau apply_h write_tableau);

my $x   = parse_pauli( '+X', [0], [0] );
my $z   = parse_pauli( '+Z', [0], [0] );
my $out = parse_pauli( '+I', [0], [0] );
product( $x, $z, $out );
print 'product ', write_pauli($out), "\n";
print 'weight ',  weight($out),      "\n";

my $tableau = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
apply_h( $tableau, 0 );
print 'tableau ', write_tableau($tableau), "\n";

my $ok = eval { apply_h( $tableau, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Pauli::Error::InvalidInput');
    print 'error ', $error->kind_name, ' field ', $error->field, ' position ', $error->position,
        "\n";
}
1;
```

<!-- expected output of perl/examples/example.pl -->

```text
product -iY
weight 1
tableau +Z,+X
error invalid_input field q position 1
```
