# Math::RiceMath::Pauli, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#vb)

This library helps you work with the building blocks of quantum computers.
A quantum computer has parts called qubits. A qubit is the quantum version of a bit.
Engineers must often check what a circuit of simple steps does to a qubit.
This library gives the exact answer for a large family of such circuits.
It uses only whole numbers and bits, so the answers have no rounding errors.
Researchers and software teams use it to test quantum error correction and to build simulators.
Example: you write a circuit of 3 qubits with 10 steps. You ask what the circuit does to the string `XZI`. The library gives the new string, for example `-YZZ`, at once.

## Install

Until then, build it from the source. From the repository root:

```sh
cargo build --release -p ricemath-pauli-capi
export PERL5LIB=$PWD/perl/lib
export RICEMATH_PAULI_LIB=$PWD/target/release/libricemath_pauli_capi.so
```

The variable `RICEMATH_PAULI_LIB` names the C library. On macOS the file is `libricemath_pauli_capi.dylib`.

When the package is on CPAN, this command installs it:

```sh
cpanm Math::RiceMath::Pauli
```

`cpanm` also installs the C library through the dist [Alien::RiceMath](https://metacpan.org/pod/Alien::RiceMath). The loader takes from it only the file for this module.

Download the prebuilt C library from the [GitHub releases](https://github.com/ricemath/ricemath-pauli/releases). Set `RICEMATH_PAULI_LIB` to its full path. You can also install the C library on your system. The loader can then find the system library.

To build the library from source, use the steps below.

- **Perl:** 5.20 or later.
- **Perl module:** `FFI::Platypus` 2.00 or later. `Alien::RiceMath` installs the native C library. `Test2::V0` is needed only to run the tests.
- **Platforms:** Linux and macOS. The loader looks for `target/release/libricemath_pauli_capi.so` on Linux and `target/release/libricemath_pauli_capi.dylib` on macOS.
- **Rust:** a Rust toolchain, to build the C library that the module calls.

From the repository root, build the C library and run the example:

```sh
nice -n 10 cargo build --offline --locked --release -j 2 -p ricemath-pauli-capi
perl -Iperl/lib perl/examples/example.pl
```

To use another library path, set the variable `RICEMATH_PAULI_LIB` to the full path of the shared library. This also works after you install the Perl distribution outside the checkout. The distribution tarball does not hold the C library. The module loads `FFI::Platypus` and the library at the first function call, not at `use` time.

The module exports no name by default. Ask for each name that you need. This is the import line:

```perl
use Math::RiceMath::Pauli qw(parse_pauli write_pauli);
```

## Quick start

This program gets a result. It multiplies `X` by `Z`:

<!-- example: quick-result -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli product write_pauli weight);

my $x   = parse_pauli( '+X', [0], [0] );
my $z   = parse_pauli( '+Z', [0], [0] );
my $out = parse_pauli( '+I', [0], [0] );
product( $x, $z, $out );
print 'product ', write_pauli($out), "\n";
print 'weight ',  weight($out),      "\n";
```

```text
product -iY
weight 1
```

This program shows an error. Qubit 1 does not exist in a 1-qubit tableau, so the call throws an exception:

<!-- example: quick-error -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_h);

my $tableau = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
my $ok      = eval { apply_h( $tableau, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::Pauli::Error');
    print 'error ', $error->kind_name, ' field ', $error->field, ' position ', $error->position, "\n";
}
```

```text
error invalid_input field q position 1
```

## Functions

Function arguments are positional. Use these words to read the sections:

- **Qubit count `n`:** from 1 to 16384 for a quantum value.
- **Qubit index:** a whole number from 0. Qubit 0 is the first qubit.
- **Word:** an unsigned 64-bit integer. You own the arrays of words. The library writes its results into them.
- **Pauli hash reference:** `{n => ..., x => [...], z => [...], phase => ...}`. Each array has `words(n)` words with the padding bits clear. The phase is the exponent of `i`, from 0 through 3. Qubit 0 is the lowest bit. The pair `(x,z) = (1,1)` is `Y`.
- **Tableau hash reference:** `{n => ..., bits => [...], signs => [...]}`. `bits` has `tableau_bits_len(n)` words and `signs` has `tableau_signs_len(n)` words. The rows are the X generator images first, then the Z generator images, with the x words before the z words.
- **Gate:** `{kind => ..., a => ..., b => ...}`. Kinds 0 to 8 are H, S, S adjoint, X, Y, Z, CX, CZ and SWAP. An omitted index is 0. For a list of gates that a function writes, make an array of `undef` entries first. Only the returned count of entries holds gates.
- **Text:** normal text puts qubit 0 first. Reversed text puts it last. Sparse text names only the qubits that are not `I`.
- **Random source `rng`:** a code reference that returns independent uniform unsigned 64-bit words. If it throws, the exception passes through unchanged and no further call to it is made.
- **Output arguments:** a function that changes your storage returns the changed hash reference. Do not use one array as both input and output. A predicate returns the integer 0 or 1.

| Function | Arguments | Result |
| --- | --- | --- |
| [`words`](#words) | `n` | Integer |
| [`tableau_bits_len`](#tableau_bits_len) | `n` | Integer |
| [`tableau_signs_len`](#tableau_signs_len) | `n` | Integer |
| [`weight`](#weight) | `p` | Integer |
| [`support`](#support) | `p` | Array reference of ascending support indices |
| [`product`](#product) | `a, b, out` | Updated output hash reference |
| [`symplectic_inner_product`](#symplectic_inner_product) | `a, b` | Integer bit |
| [`commutes`](#commutes) | `a, b` | Integer predicate |
| [`is_symplectic`](#is_symplectic) | `n, bits` | Integer predicate |
| [`conjugate`](#conjugate) | `t, p, out` | Updated output hash reference |
| [`compose`](#compose) | `first, second, out` | Updated `out` tableau for `second * first` |
| [`inverse`](#inverse) | `t, out` | Updated output hash reference |
| [`conjugate_inverse`](#conjugate_inverse) | `t, p, out, work` | Updated output hash reference |
| [`random_clifford`](#random_clifford) | `out, rng` | Updated output hash reference |
| [`random_pauli`](#random_pauli) | `out, rng` | Updated output hash reference |
| [`random_pauli_nonidentity`](#random_pauli_nonidentity) | `out, rng` | Updated output hash reference |
| [`apply_h`](#apply_h) | `t, q` | Updated output hash reference |
| [`apply_s`](#apply_s) | `t, q` | Updated output hash reference |
| [`apply_s_dag`](#apply_s_dag) | `t, q` | Updated output hash reference |
| [`apply_x`](#apply_x) | `t, q` | Updated output hash reference |
| [`apply_y`](#apply_y) | `t, q` | Updated output hash reference |
| [`apply_z`](#apply_z) | `t, q` | Updated output hash reference |
| [`apply_sqrt_x`](#apply_sqrt_x) | `t, q` | Updated output hash reference |
| [`apply_sqrt_x_dag`](#apply_sqrt_x_dag) | `t, q` | Updated output hash reference |
| [`apply_sqrt_y`](#apply_sqrt_y) | `t, q` | Updated output hash reference |
| [`apply_sqrt_y_dag`](#apply_sqrt_y_dag) | `t, q` | Updated output hash reference |
| [`parse_tableau`](#parse_tableau) | `s, bits, signs` | Parsed hash reference; fills supplied arrays |
| [`write_tableau`](#write_tableau) | `t, w` | Text; also fills optional `w` |
| [`parse_pauli`](#parse_pauli) | `s, x, z` | Parsed hash reference; fills supplied arrays |
| [`parse_pauli_sparse`](#parse_pauli_sparse) | `s, n, x, z` | Parsed hash reference; fills supplied arrays |
| [`parse_pauli_reversed`](#parse_pauli_reversed) | `s, x, z` | Parsed hash reference; fills supplied arrays |
| [`write_pauli`](#write_pauli) | `p, w` | Text; also fills optional `w` |
| [`write_pauli_sparse`](#write_pauli_sparse) | `p, w` | Text; also fills optional `w` |
| [`write_pauli_reversed`](#write_pauli_reversed) | `p, w` | Text; also fills optional `w` |
| [`apply_cx`](#apply_cx) | `t, control, target` | Updated output hash reference |
| [`apply_cz`](#apply_cz) | `t, a, b` | Updated output hash reference |
| [`apply_swap`](#apply_swap) | `t, a, b` | Updated output hash reference |
| [`apply_cy`](#apply_cy) | `t, control, target` | Updated output hash reference |
| [`apply_iswap`](#apply_iswap) | `t, a, b` | Updated output hash reference |
| [`apply_iswap_dag`](#apply_iswap_dag) | `t, a, b` | Updated output hash reference |
| [`apply_sqrt_xx`](#apply_sqrt_xx) | `t, a, b` | Updated output hash reference |
| [`apply_sqrt_xx_dag`](#apply_sqrt_xx_dag) | `t, a, b` | Updated output hash reference |
| [`apply_sqrt_yy`](#apply_sqrt_yy) | `t, a, b` | Updated output hash reference |
| [`apply_sqrt_yy_dag`](#apply_sqrt_yy_dag) | `t, a, b` | Updated output hash reference |
| [`apply_sqrt_zz`](#apply_sqrt_zz) | `t, a, b` | Updated output hash reference |
| [`apply_sqrt_zz_dag`](#apply_sqrt_zz_dag) | `t, a, b` | Updated output hash reference |
| [`apply_gate`](#apply_gate) | `t, gate` | Updated output hash reference |
| [`apply_circuit`](#apply_circuit) | `t, gates` | Updated output hash reference |
| [`invert_circuit`](#invert_circuit) | `n, gates, out` | Updated `out` gate array reference |
| [`cancel_inverse_pairs`](#cancel_inverse_pairs) | `n, gates` | Number of gates retained in `gates` |
| [`propagate_pauli`](#propagate_pauli) | `gates, p` | Updated output hash reference |
| [`propagate_pauli_back`](#propagate_pauli_back) | `gates, p` | Updated output hash reference |
| [`synthesis_bound`](#synthesis_bound) | `n` | Integer |
| [`synthesize`](#synthesize) | `t, work, gates` | Number of gates written; leaves identity in `work` |
| [`pauli_to_z_bound`](#pauli_to_z_bound) | `n` | Integer |
| [`pauli_to_z_circuit`](#pauli_to_z_circuit) | `p, gates` | `[count, target]`; rejects identity and imaginary phases |
| [`state_work_len`](#state_work_len) | `n` | Integer |
| [`canonical_rows_len`](#canonical_rows_len) | `n` | Integer |
| [`zero_state`](#zero_state) | `out` | Updated output hash reference |
| [`measure_z`](#measure_z) | `t, qubit, random_bit, work` | `[outcome, random]` |
| [`measure_pauli`](#measure_pauli) | `t, p, random_bit, work` | `[outcome, random]` |
| [`expectation`](#expectation) | `t, p, work` | Integer |
| [`reset_z`](#reset_z) | `t, qubit, random_bit, work` | `[outcome, random]` |
| [`stabilizer_canonical_form`](#stabilizer_canonical_form) | `t, rows, signs` | Updated output hash reference |
| [`states_equal`](#states_equal) | `a, b, work` | Integer predicate |


### `words`

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.

- **Call:** `words( $n )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$n` | integer | qubits | Number of qubits. | 0 or more |

- **Result:** Integer, in 64-bit words.

- **Errors:** none. This function never fails.

- **Example:**

<!-- example: words -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(words);

print words(130), "\n";
```

```text
3
```

- **Method:** It divides `n` by 64 and rounds up.

### `tableau_bits_len`

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.

- **Call:** `tableau_bits_len( $n )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$n` | integer | qubits | Number of qubits. | 1 to 16384 |

- **Result:** Integer, in 64-bit words.

- **Errors:** It throws when: `n` is 0 or more than 16384 (invalid input `n`). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: tableau_bits_len -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(tableau_bits_len);

print tableau_bits_len(3), "\n";
```

```text
12
```

- **Method:** It checks `n` and then multiplies.

### `tableau_signs_len`

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.

- **Call:** `tableau_signs_len( $n )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$n` | integer | qubits | Number of qubits. | 1 to 16384 |

- **Result:** Integer, in 64-bit words.

- **Errors:** It throws when: `n` is 0 or more than 16384 (invalid input `n`). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: tableau_signs_len -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(tableau_signs_len);

print tableau_signs_len(3), "\n";
```

```text
1
```

- **Method:** It checks `n` and then rounds `2n` bits up to words.

### `is_symplectic`

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.

- **Call:** `is_symplectic( $n, $bits )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$n` | integer | qubits | Number of qubits. | 1 to 16384 |
| `$bits` | array reference | 64-bit words | The tableau bits, or storage for them. | `tableau_bits_len(n)` words; no bit at or above `n` |

- **Result:** Integer, 1 when the rows obey the symplectic rule, else 0.

- **Errors:** It throws when: `n` is out of range, a bit at or above `n` is set, or `bits` has the wrong length. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: is_symplectic -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau is_symplectic);

my $t = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
print is_symplectic( 1, $t->{bits} ), "\n";
```

```text
1
```

- **Method:** It checks the commutation of each pair of rows with bit operations.

### `synthesis_bound`

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.

- **Call:** `synthesis_bound( $n )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$n` | integer | qubits | Number of qubits. | 1 to 16384 |

- **Result:** Integer, in gates.

- **Errors:** It throws when: `n` is 0 or more than 16384 (invalid input `n`). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: synthesis_bound -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(synthesis_bound);

print synthesis_bound(3), "\n";
```

```text
33
```

- **Method:** It checks `n` and evaluates the formula with whole numbers.

### `pauli_to_z_bound`

**In plain words:** Tells you the largest number of gates needed to turn a nonidentity Pauli string into one Z letter.

- **Call:** `pauli_to_z_bound( $n )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$n` | integer | qubits | Number of qubits. | 1 to 16384 |

- **Result:** Integer, in gates.

- **Errors:** It throws when: `n` is 0 or more than 16384 (InvalidInput, field `n`). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: pauli_to_z_bound -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(pauli_to_z_bound);

print pauli_to_z_bound(3), "\n";
```

```text
9
```

- **Method:** It computes the bound from `n`.


### `weight`

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.

- **Call:** `weight( $p )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$p` | hash reference | none | A Pauli string `{n, x, z, phase}`. | `n` from 1 to 16384 |

- **Result:** Integer, in qubits.

- **Errors:** none. This function never fails.

- **Example:**

<!-- example: weight -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli weight);

my $p = parse_pauli( '+XZI', [0], [0] );
print weight($p), "\n";
```

```text
2
```

- **Method:** It counts the qubits where the `x` bit or the `z` bit is set.

### `support`

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.

- **Call:** `support( $p )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$p` | hash reference | none | A Pauli string `{n, x, z, phase}`. | `n` from 1 to 16384 |

- **Result:** Array reference of qubit indexes, ascending.

- **Errors:** none. This function never fails.

- **Example:**

<!-- example: support -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli support);

my $p = parse_pauli( '+XZI', [0], [0] );
print join( q{ }, @{ support($p) } ), "\n";
```

```text
0 1
```

- **Method:** It scans the combined `x` and `z` bits for set bits.

### `product`

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.

- **Call:** `product( $a, $b, $out )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$a` | hash reference | none | A Pauli string. | Same `n` as `b` |
| `$b` | hash reference | none | A Pauli string. | Same `n` as `a` |
| `$out` | hash reference | none | Storage for the result. Do not share it with an input. | Same `n` as the inputs |

- **Result:** The updated `$out` Pauli hash reference.

- **Errors:** It throws when: `b` or `out` has a different number of qubits than `a` (size mismatch). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: product -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli product write_pauli);

my $a   = parse_pauli( '+XZ', [0], [0] );
my $b   = parse_pauli( '+ZZ', [0], [0] );
my $out = parse_pauli( '+II', [0], [0] );
product( $a, $b, $out );
print write_pauli($out), "\n";
```

```text
-iYI
```

- **Method:** It combines the bits with exclusive or and counts the phase turns from the letters.

### `commutes`

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.

- **Call:** `commutes( $a, $b )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$a` | hash reference | none | A Pauli string. | Same `n` as `b` |
| `$b` | hash reference | none | A Pauli string. | Same `n` as `a` |

- **Result:** Integer, 1 when the strings commute, else 0.

- **Errors:** It throws when: `b` has a different number of qubits than `a` (size mismatch). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: commutes -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli commutes);

my $a = parse_pauli( '+XZ', [0], [0] );
my $b = parse_pauli( '+ZX', [0], [0] );
print commutes( $a, $b ), "\n";
```

```text
1
```

- **Method:** It computes the symplectic inner product and tests whether it is 0.

### `symplectic_inner_product`

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.

- **Call:** `symplectic_inner_product( $a, $b )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$a` | hash reference | none | A Pauli string. | Same `n` as `b` |
| `$b` | hash reference | none | A Pauli string. | Same `n` as `a` |

- **Result:** Integer, the bit 0 or 1. It is 0 when the strings commute.

- **Errors:** It throws when: `b` has a different number of qubits than `a` (size mismatch). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: symplectic_inner_product -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli symplectic_inner_product);

my $a = parse_pauli( '+XZ', [0], [0] );
my $b = parse_pauli( '+ZX', [0], [0] );
print symplectic_inner_product( $a, $b ), "\n";
```

```text
0
```

- **Method:** It takes the parity of the bits of `x_a` with `z_b` and of `z_a` with `x_b`.


### `parse_pauli`

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.

- **Call:** `parse_pauli( $s, $x, $z )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$s` | string | text | The text to read. | See the plain words above |
| `$x` | array reference | 64-bit words | Storage for the `x` bits. | `words(n)` words each, equal length |
| `$z` | array reference | 64-bit words | Storage for the `z` bits. | `words(n)` words each, equal length |

- **Result:** Hash reference `{n, x, z, phase}`. `n` is the qubit count, `x` and `z` are your arrays, and `phase` is 0 to 3 (the exponent of `i`).

- **Errors:** It throws when: the text has a bad byte or no letter (parse error with the position), it has more than 16384 letters (invalid input `n`), or the storage is too short (buffer too small); nothing is written. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: parse_pauli -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli);

my $p = parse_pauli( '-iXYZ', [0], [0] );
print join( q{ }, $p->{n}, $p->{phase}, $p->{x}[0], $p->{z}[0] ), "\n";
```

```text
3 3 3 6
```

- **Method:** It reads the sign and then sets the `x` and `z` bits for each letter.

### `write_pauli`

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.

- **Call:** `write_pauli( $p, $w )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$p` | hash reference | none | A Pauli string `{n, x, z, phase}`. | `n` from 1 to 16384 |
| `$w` | scalar reference (optional) | text | A scalar that also receives the text. | Optional |

- **Result:** String. A scalar reference `w` also receives it.

- **Errors:** It throws when: the writer `w` cannot take the next character. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: write_pauli -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli write_pauli);

my $p = parse_pauli( '+iXYZI', [0], [0] );
print write_pauli($p), "\n";
```

```text
+iXYZI
```

- **Method:** It writes the sign from the phase and then one letter for each qubit.

### `parse_pauli_sparse`

**In plain words:** Reads a Pauli string from sparse text such as `-iX0*Y64`. Sparse text lists only the qubits that are not `I`. Use it for strings with many qubits.

- **Call:** `parse_pauli_sparse( $s, $n, $x, $z )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$s` | string | text | The text to read. | See the plain words above |
| `$n` | integer | qubits | Number of qubits of the string. | 1 to 16384 |
| `$x` | array reference | 64-bit words | Storage for the `x` bits. | `words(n)` words each, equal length |
| `$z` | array reference | 64-bit words | Storage for the `z` bits. | `words(n)` words each, equal length |

- **Result:** Hash reference `{n, x, z, phase}`, as for `parse_pauli`.

- **Errors:** It throws when: The text is bad (Parse, with the byte offset in `index`), `n` is out of range (InvalidInput), or the storage is too short (BufferTooSmall). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: parse_pauli_sparse -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli_sparse);

my $p = parse_pauli_sparse( '-iX0*Y64', 65, [ 0, 0 ], [ 0, 0 ] );
print join( q{ }, $p->{n}, $p->{phase}, $p->{x}[0], $p->{x}[1], $p->{z}[1] ), "\n";
```

```text
65 3 1 1 1
```

- **Method:** It reads the sign and then each letter with its qubit number.

### `write_pauli_sparse`

**In plain words:** Writes a Pauli string as sparse text such as `+iX0*Z2`. Use it to show a string with many qubits.

- **Call:** `write_pauli_sparse( $p, $w )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$p` | hash reference | none | A Pauli string `{n, x, z, phase}`. | `n` from 1 to 16384 |
| `$w` | scalar reference (optional) | text | A scalar that also receives the text. | Optional |

- **Result:** String. A scalar reference `w` also receives it.

- **Errors:** It throws when: The text does not fit in the buffer (BufferTooSmall). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: write_pauli_sparse -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli write_pauli_sparse);

my $p = parse_pauli( '+iXIZ', [0], [0] );
print write_pauli_sparse($p), "\n";
```

```text
+iX0*Z2
```

- **Method:** It writes the sign and then each letter that is not `I` with its qubit number.

### `parse_pauli_reversed`

**In plain words:** Reads a Pauli string from text with qubit 0 last, such as `-XZI`. Use it for text from tools that write qubit 0 on the right.

- **Call:** `parse_pauli_reversed( $s, $x, $z )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$s` | string | text | The text to read. | See the plain words above |
| `$x` | array reference | 64-bit words | Storage for the `x` bits. | `words(n)` words each, equal length |
| `$z` | array reference | 64-bit words | Storage for the `z` bits. | `words(n)` words each, equal length |

- **Result:** Hash reference `{n, x, z, phase}`, as for `parse_pauli`.

- **Errors:** It throws when: The text is bad (Parse), has more than 16384 letters (InvalidInput), or the storage is too short (BufferTooSmall). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: parse_pauli_reversed -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli_reversed write_pauli);

my $p = parse_pauli_reversed( '-XZI', [0], [0] );
print write_pauli($p), "\n";
```

```text
-IZX
```

- **Method:** It reads the letters from the end of the text to the start.

### `write_pauli_reversed`

**In plain words:** Writes a Pauli string with qubit 0 last, such as `-IZX`. Use it for tools that write qubit 0 on the right.

- **Call:** `write_pauli_reversed( $p, $w )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$p` | hash reference | none | A Pauli string `{n, x, z, phase}`. | `n` from 1 to 16384 |
| `$w` | scalar reference (optional) | text | A scalar that also receives the text. | Optional |

- **Result:** String. A scalar reference `w` also receives it.

- **Errors:** It throws when: The text does not fit in the buffer (BufferTooSmall). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: write_pauli_reversed -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli write_pauli_reversed);

my $p = parse_pauli( '-XZI', [0], [0] );
print write_pauli_reversed($p), "\n";
```

```text
-IZX
```

- **Method:** It writes the sign and then the letters from the last qubit to qubit 0.

### `parse_tableau`

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.

- **Call:** `parse_tableau( $s, $bits, $signs )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$s` | string | text | The text to read. | See the plain words above |
| `$bits` | array reference | 64-bit words | The tableau bits, or storage for them. | `tableau_bits_len(n)` words |
| `$signs` | array reference | 64-bit words | Storage for the tableau signs. | `tableau_signs_len(n)` words |

- **Result:** Hash reference `{n, bits, signs}`. `bits` and `signs` are your arrays.

- **Errors:** It throws when: the text is bad (parse error with the position), `n` is above 16384 (invalid input), the storage is too short (buffer too small), or the rows are not symplectic. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: parse_tableau -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau write_tableau);

my $t = parse_tableau( '+Z,+X', [ 0, 0, 0, 0 ], [0] );
print $t->{n} . q{ } . write_tableau($t), "\n";
```

```text
1 +Z,+X
```

- **Method:** It checks the whole text first, then sets the bits and signs, then checks the symplectic rule.

### `write_tableau`

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.

- **Call:** `write_tableau( $t, $w )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$w` | scalar reference (optional) | text | A scalar that also receives the text. | Optional |

- **Result:** String, the rows with commas between them. A scalar reference `w` also receives it.

- **Errors:** It throws when: the writer `w` cannot take the next character. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: write_tableau -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau write_tableau);

my $t = parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] );
print write_tableau($t), "\n";
```

```text
+XI,+IX,+ZI,+IZ
```

- **Method:** It writes each row as a sign and letters.


### `apply_h`

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.

- **Call:** `apply_h( $t, $q )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$q` | integer | qubit index | The qubit that the gate acts on. | 0 to `n - 1` |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: `q` is not less than the number of qubits. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_h -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_h write_tableau);

my $t = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
apply_h( $t, 0 );
print write_tableau($t), "\n";
```

```text
+Z,+X
```

- **Method:** It swaps the `x` and `z` bits of qubit `q` in each row and flips the sign when both are set.

### `apply_s`

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.

- **Call:** `apply_s( $t, $q )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$q` | integer | qubit index | The qubit that the gate acts on. | 0 to `n - 1` |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: `q` is not less than the number of qubits. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_s -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_s write_tableau);

my $t = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
apply_s( $t, 0 );
print write_tableau($t), "\n";
```

```text
+Y,+Z
```

- **Method:** It adds the `x` bit to the `z` bit of qubit `q` in each row and flips the sign when both are set.

### `apply_s_dag`

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.

- **Call:** `apply_s_dag( $t, $q )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$q` | integer | qubit index | The qubit that the gate acts on. | 0 to `n - 1` |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: `q` is not less than the number of qubits. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_s_dag -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_s_dag write_tableau);

my $t = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
apply_s_dag( $t, 0 );
print write_tableau($t), "\n";
```

```text
-Y,+Z
```

- **Method:** It uses the same bit change as S with the sign rule for the inverse.

### `apply_x`

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.

- **Call:** `apply_x( $t, $q )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$q` | integer | qubit index | The qubit that the gate acts on. | 0 to `n - 1` |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: `q` is not less than the number of qubits. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_x -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_x write_tableau);

my $t = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
apply_x( $t, 0 );
print write_tableau($t), "\n";
```

```text
+X,-Z
```

- **Method:** It flips the sign of each row that has `Z` or `Y` on qubit `q`.

### `apply_y`

**In plain words:** Adds the Pauli `Y` gate to a tableau.

- **Call:** `apply_y( $t, $q )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$q` | integer | qubit index | The qubit that the gate acts on. | 0 to `n - 1` |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: `q` is not less than the number of qubits. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_y -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_y write_tableau);

my $t = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
apply_y( $t, 0 );
print write_tableau($t), "\n";
```

```text
-X,-Z
```

- **Method:** It flips the sign of each row that has `X` or `Z` on qubit `q`.

### `apply_z`

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.

- **Call:** `apply_z( $t, $q )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$q` | integer | qubit index | The qubit that the gate acts on. | 0 to `n - 1` |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: `q` is not less than the number of qubits. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_z -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_z write_tableau);

my $t = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
apply_z( $t, 0 );
print write_tableau($t), "\n";
```

```text
-X,+Z
```

- **Method:** It flips the sign of each row that has `X` or `Y` on qubit `q`.

### `apply_sqrt_x`

**In plain words:** Adds the square root of X gate to a tableau. Two of these gates in a row make an X gate.

- **Call:** `apply_sqrt_x( $t, $q )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$q` | integer | qubit index | The qubit that the gate acts on. | 0 to `n - 1` |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: `q` is not less than the number of qubits (InvalidInput, field `q`). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_sqrt_x -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_sqrt_x write_tableau);

my $t = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
apply_sqrt_x( $t, 0 );
print write_tableau($t), "\n";
```

```text
+X,-Y
```

- **Method:** It updates the bits of qubit `q` in each row and flips the sign by the gate rule.

### `apply_sqrt_x_dag`

**In plain words:** Adds the inverse of the square root of X gate. It undoes `apply_sqrt_x`.

- **Call:** `apply_sqrt_x_dag( $t, $q )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$q` | integer | qubit index | The qubit that the gate acts on. | 0 to `n - 1` |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: `q` is not less than the number of qubits (InvalidInput, field `q`). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_sqrt_x_dag -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_sqrt_x_dag write_tableau);

my $t = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
apply_sqrt_x_dag( $t, 0 );
print write_tableau($t), "\n";
```

```text
+X,+Y
```

- **Method:** It updates the bits of qubit `q` in each row and flips the sign by the gate rule.

### `apply_sqrt_y`

**In plain words:** Adds the square root of Y gate to a tableau. Two of these gates in a row make a Y gate.

- **Call:** `apply_sqrt_y( $t, $q )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$q` | integer | qubit index | The qubit that the gate acts on. | 0 to `n - 1` |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: `q` is not less than the number of qubits (InvalidInput, field `q`). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_sqrt_y -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_sqrt_y write_tableau);

my $t = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
apply_sqrt_y( $t, 0 );
print write_tableau($t), "\n";
```

```text
-Z,+X
```

- **Method:** It updates the bits of qubit `q` in each row and flips the sign by the gate rule.

### `apply_sqrt_y_dag`

**In plain words:** Adds the inverse of the square root of Y gate. It undoes `apply_sqrt_y`.

- **Call:** `apply_sqrt_y_dag( $t, $q )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$q` | integer | qubit index | The qubit that the gate acts on. | 0 to `n - 1` |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: `q` is not less than the number of qubits (InvalidInput, field `q`). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_sqrt_y_dag -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_sqrt_y_dag write_tableau);

my $t = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
apply_sqrt_y_dag( $t, 0 );
print write_tableau($t), "\n";
```

```text
+Z,-X
```

- **Method:** It updates the bits of qubit `q` in each row and flips the sign by the gate rule.

### `apply_cx`

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.

- **Call:** `apply_cx( $t, $control, $target )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$control` | integer | qubit index | The control qubit. | 0 to `n - 1`; `control` and `target` differ |
| `$target` | integer | qubit index | The target qubit. | 0 to `n - 1`; `control` and `target` differ |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: a qubit number is too large, or `control` equals `target`. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_cx -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_cx write_tableau);

my $t = parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] );
apply_cx( $t, 0, 1 );
print write_tableau($t), "\n";
```

```text
+XX,+IX,+ZI,+ZZ
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_cz`

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.

- **Call:** `apply_cz( $t, $a, $b )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$a` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |
| `$b` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: a qubit number is too large, or `a` equals `b`. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_cz -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_cz write_tableau);

my $t = parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] );
apply_cz( $t, 0, 1 );
print write_tableau($t), "\n";
```

```text
+XZ,+ZX,+ZI,+IZ
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_swap`

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.

- **Call:** `apply_swap( $t, $a, $b )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$a` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |
| `$b` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: a qubit number is too large, or `a` equals `b`. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_swap -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_swap write_tableau);

my $t = parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] );
apply_swap( $t, 0, 1 );
print write_tableau($t), "\n";
```

```text
+IX,+XI,+IZ,+ZI
```

- **Method:** It swaps the bits of the two qubits in each row.

### `apply_cy`

**In plain words:** Adds the controlled-Y gate. It applies Y to the target qubit when the control qubit is set.

- **Call:** `apply_cy( $t, $control, $target )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$control` | integer | qubit index | The control qubit. | 0 to `n - 1`; `control` and `target` differ |
| `$target` | integer | qubit index | The target qubit. | 0 to `n - 1`; `control` and `target` differ |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: A qubit number is too large, or the two qubits are equal (InvalidInput). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_cy -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_cy write_tableau);

my $t = parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] );
apply_cy( $t, 0, 1 );
print write_tableau($t), "\n";
```

```text
+XY,+ZX,+ZI,+ZZ
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_iswap`

**In plain words:** Adds the iSWAP gate. It swaps two qubits and adds a phase of `i` when the two differ.

- **Call:** `apply_iswap( $t, $a, $b )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$a` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |
| `$b` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: A qubit number is too large, or the two qubits are equal (InvalidInput). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_iswap -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_iswap write_tableau);

my $t = parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] );
apply_iswap( $t, 0, 1 );
print write_tableau($t), "\n";
```

```text
+ZY,+YZ,+IZ,+ZI
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_iswap_dag`

**In plain words:** Adds the inverse of the iSWAP gate. It undoes `apply_iswap`.

- **Call:** `apply_iswap_dag( $t, $a, $b )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$a` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |
| `$b` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: A qubit number is too large, or the two qubits are equal (InvalidInput). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_iswap_dag -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_iswap_dag write_tableau);

my $t = parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] );
apply_iswap_dag( $t, 0, 1 );
print write_tableau($t), "\n";
```

```text
-ZY,-YZ,+IZ,+ZI
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_sqrt_xx`

**In plain words:** Adds the square root of the XX gate to a tableau. Two of these gates in a row make a XX gate.

- **Call:** `apply_sqrt_xx( $t, $a, $b )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$a` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |
| `$b` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: A qubit number is too large, or the two qubits are equal (InvalidInput). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_sqrt_xx -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_sqrt_xx write_tableau);

my $t = parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] );
apply_sqrt_xx( $t, 0, 1 );
print write_tableau($t), "\n";
```

```text
+XI,+IX,-YX,-XY
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_sqrt_xx_dag`

**In plain words:** Adds the inverse of the square root of the XX gate. It undoes `apply_sqrt_xx`.

- **Call:** `apply_sqrt_xx_dag( $t, $a, $b )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$a` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |
| `$b` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: A qubit number is too large, or the two qubits are equal (InvalidInput). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_sqrt_xx_dag -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_sqrt_xx_dag write_tableau);

my $t = parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] );
apply_sqrt_xx_dag( $t, 0, 1 );
print write_tableau($t), "\n";
```

```text
+XI,+IX,+YX,+XY
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_sqrt_yy`

**In plain words:** Adds the square root of the YY gate to a tableau. Two of these gates in a row make a YY gate.

- **Call:** `apply_sqrt_yy( $t, $a, $b )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$a` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |
| `$b` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: A qubit number is too large, or the two qubits are equal (InvalidInput). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_sqrt_yy -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_sqrt_yy write_tableau);

my $t = parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] );
apply_sqrt_yy( $t, 0, 1 );
print write_tableau($t), "\n";
```

```text
-ZY,-YZ,+XY,+YX
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_sqrt_yy_dag`

**In plain words:** Adds the inverse of the square root of the YY gate. It undoes `apply_sqrt_yy`.

- **Call:** `apply_sqrt_yy_dag( $t, $a, $b )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$a` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |
| `$b` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: A qubit number is too large, or the two qubits are equal (InvalidInput). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_sqrt_yy_dag -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_sqrt_yy_dag write_tableau);

my $t = parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] );
apply_sqrt_yy_dag( $t, 0, 1 );
print write_tableau($t), "\n";
```

```text
+ZY,+YZ,-XY,-YX
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_sqrt_zz`

**In plain words:** Adds the square root of the ZZ gate to a tableau. Two of these gates in a row make a ZZ gate.

- **Call:** `apply_sqrt_zz( $t, $a, $b )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$a` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |
| `$b` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: A qubit number is too large, or the two qubits are equal (InvalidInput). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_sqrt_zz -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_sqrt_zz write_tableau);

my $t = parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] );
apply_sqrt_zz( $t, 0, 1 );
print write_tableau($t), "\n";
```

```text
+YZ,+ZY,+ZI,+IZ
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_sqrt_zz_dag`

**In plain words:** Adds the inverse of the square root of the ZZ gate. It undoes `apply_sqrt_zz`.

- **Call:** `apply_sqrt_zz_dag( $t, $a, $b )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$a` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |
| `$b` | integer | qubit index | A qubit that the gate acts on. | 0 to `n - 1`; `a` and `b` differ |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: A qubit number is too large, or the two qubits are equal (InvalidInput). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_sqrt_zz_dag -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_sqrt_zz_dag write_tableau);

my $t = parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] );
apply_sqrt_zz_dag( $t, 0, 1 );
print write_tableau($t), "\n";
```

```text
-YZ,-ZY,+ZI,+IZ
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.


### `apply_gate`

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.

- **Call:** `apply_gate( $t, $gate )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$gate` | hash reference | none | A gate `{kind, a, b}`. | `kind` 0 to 8; qubit indexes below `n` |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: a qubit number is too large, or the two qubits of a two-qubit gate are equal (invalid input `gate`). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_gate -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_gate write_tableau);

my $t = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
apply_gate( $t, { kind => 0, a => 0 } );
print write_tableau($t), "\n";
```

```text
+Z,+X
```

- **Method:** It checks the gate and calls the function for that gate.

### `apply_circuit`

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.

- **Call:** `apply_circuit( $t, $gates )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$gates` | array reference | none | A list of gates. | Qubit indexes below `n` |

- **Result:** The updated tableau hash reference `$t`. Its `bits` and `signs` change.

- **Errors:** It throws when: any gate has a qubit number that is too large or two equal qubits (invalid input `gate`); the tableau does not change. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: apply_circuit -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_circuit write_tableau);

my $t = parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] );
apply_circuit( $t, [ { kind => 0, a => 0 }, { kind => 6, a => 0, b => 1 } ] );
print write_tableau($t), "\n";
```

```text
+ZI,+IX,+XX,+ZZ
```

- **Method:** It checks each gate and then applies them in order.

### `invert_circuit`

**In plain words:** Gives you the circuit that undoes a list of gates.

- **Call:** `invert_circuit( $n, $gates, $out )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$n` | integer | qubits | Number of qubits. | 1 to 16384 |
| `$gates` | array reference | none | A list of gates. | Qubit indexes below `n` |
| `$out` | array reference | none | Storage for the inverse gates: one `undef` entry for each gate. | Same `n` as the inputs |

- **Result:** The `out` array reference, with the inverse gates. Each gate is a hash reference `{kind, a, b}`.

- **Errors:** It throws when: A gate is not valid (InvalidInput), or `out` has too few entries (BufferTooSmall). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: invert_circuit -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(invert_circuit);

my $gates = [ { kind => 1, a => 0 }, { kind => 6, a => 0, b => 1 } ];
my $out   = [ undef, undef ];
invert_circuit( 2, $gates, $out );
print join( q{ }, map { "$_->{kind}:$_->{a}" } @{$out} ), "\n";
```

```text
6:0 2:0
```

- **Method:** It reads the gates from the last to the first and writes the inverse of each.

### `cancel_inverse_pairs`

**In plain words:** Removes adjacent gates that undo each other. It can find more pairs after a removal.

- **Call:** `cancel_inverse_pairs( $n, $gates )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$n` | integer | qubits | Number of qubits. | 1 to 16384 |
| `$gates` | array reference | none | A list of gates. | Qubit indexes below `n` |

- **Result:** Integer, the number of gates that remain at the start of `gates`.

- **Errors:** It throws when: A gate is not valid (InvalidInput). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: cancel_inverse_pairs -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(cancel_inverse_pairs);

my $gates = [ { kind => 0, a => 0 }, { kind => 0, a => 0 }, { kind => 1, a => 0 } ];
my $count = cancel_inverse_pairs( 1, $gates );
print $count . q{ } . join( q{ }, map { "$_->{kind}:$_->{a}" } @{$gates}[ 0 .. $count - 1 ] ), "\n";
```

```text
1 1:0
```

- **Method:** It scans the list with a stack and drops each gate that is the inverse of the one before it.

### `propagate_pauli`

**In plain words:** Follows a Pauli string forward through a circuit.

- **Call:** `propagate_pauli( $gates, $p )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$gates` | array reference | none | A list of gates. | Qubit indexes below `n` |
| `$p` | hash reference | none | The Pauli string. It is changed in place. | `n` from 1 to 16384 |

- **Result:** The updated `$p` Pauli hash reference.

- **Errors:** It throws when: A gate is not valid or the qubit count differs (InvalidInput or SizeMismatch). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: propagate_pauli -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli propagate_pauli write_pauli);

my $p = parse_pauli( '+X', [0], [0] );
propagate_pauli( [ { kind => 0, a => 0 } ], $p );
print write_pauli($p), "\n";
```

```text
+Z
```

- **Method:** It conjugates the string by each gate in order.

### `propagate_pauli_back`

**In plain words:** Follows a Pauli string backward through a circuit.

- **Call:** `propagate_pauli_back( $gates, $p )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$gates` | array reference | none | A list of gates. | Qubit indexes below `n` |
| `$p` | hash reference | none | The Pauli string. It is changed in place. | `n` from 1 to 16384 |

- **Result:** The updated `$p` Pauli hash reference.

- **Errors:** It throws when: A gate is not valid or the qubit count differs (InvalidInput or SizeMismatch). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: propagate_pauli_back -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli propagate_pauli_back write_pauli);

my $p = parse_pauli( '+X', [0], [0] );
propagate_pauli_back( [ { kind => 0, a => 0 } ], $p );
print write_pauli($p), "\n";
```

```text
+Z
```

- **Method:** It conjugates the string by the inverse of each gate, from the last gate to the first.

### `synthesize`

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.

- **Call:** `synthesize( $t, $work, $gates )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$work` | hash reference | 64-bit words | A scratch tableau with the same `n`. It ends as the identity. | Same `n` as `t` |
| `$gates` | array reference | none | Output list: `undef` entries that receive gates. | At least `synthesis_bound(n)` entries |

- **Result:** Integer, the number of gates written to the start of `gates`.

- **Errors:** It throws when: `work` has a different number of qubits than `t` (size mismatch), or `gates` is too short (buffer too small); nothing is written. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: synthesize -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau synthesize);

my $t     = parse_tableau( '+Z,+X', [ 0, 0, 0, 0 ], [0] );
my $work  = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
my $out   = [ (undef) x 6 ];
my $count = synthesize( $t, $work, $out );
print $count . q{ } . join( q{ }, map { "$_->{kind}:$_->{a}" } @{$out}[ 0 .. $count - 1 ] ), "\n";
```

```text
1 0:0
```

- **Method:** It clears the rows one qubit at a time with Hadamard, S, CX and swap gates, and it records each gate.

### `pauli_to_z_circuit`

**In plain words:** Builds gates that turn a nonidentity Pauli string into one positive Z letter.

- **Call:** `pauli_to_z_circuit( $p, $gates )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$p` | hash reference | none | A Pauli string `{n, x, z, phase}`. | `n` from 1 to 16384 |
| `$gates` | array reference | none | Output list: `undef` entries that receive gates. | At least `pauli_to_z_bound(n)` entries |

- **Result:** Array reference `[count, target]`: `count` is the number of gates written, and `target` is the qubit index that holds the `Z`.

- **Errors:** It throws when: `p` is the identity or has an imaginary phase (InvalidInput), or `gates` is too short (BufferTooSmall). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: pauli_to_z_circuit -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli pauli_to_z_circuit);

my $p = parse_pauli( '+XZ', [0], [0] );
my $out = [ (undef) x 16 ];
my ( $count, $target ) = @{ pauli_to_z_circuit( $p, $out ) };
print join( q{ }, $count, $target, map { "$_->{kind}:$_->{a}" } @{$out}[ 0 .. $count - 1 ] ), "\n";
```

```text
2 0 0:0 6:1
```

- **Method:** It uses H, S and CX gates to move all letters onto one qubit.


### `conjugate`

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.

- **Call:** `conjugate( $t, $p, $out )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$p` | hash reference | none | A Pauli string `{n, x, z, phase}`. | `n` from 1 to 16384 |
| `$out` | hash reference | none | Storage for the result. Do not share it with an input. | Same `n` as the inputs |

- **Result:** The updated `$out` Pauli hash reference.

- **Errors:** It throws when: `p` or `out` has a different number of qubits than `t` (size mismatch); `out` does not change. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: conjugate -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau parse_pauli conjugate write_pauli);

my $t = parse_tableau( '+Z,+X', [ 0, 0, 0, 0 ], [0] );
my $p = parse_pauli( '+X', [0], [0] );
my $out = parse_pauli( '+I', [0], [0] );
conjugate( $t, $p, $out );
print write_pauli($out), "\n";
```

```text
+Z
```

- **Method:** It multiplies the rows of the tableau that match the letters of `p`.

### `compose`

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.

- **Call:** `compose( $first, $second, $out )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$first` | hash reference | none | A tableau. It runs first. | Same `n` as `second` |
| `$second` | hash reference | none | A tableau. It runs second. | Same `n` as `first` |
| `$out` | hash reference | none | Storage for the result. Do not share it with an input. | Same `n` as the inputs |

- **Result:** The updated `$out` tableau hash reference.

- **Errors:** It throws when: `second` or `out` has a different number of qubits than `first` (size mismatch); `out` does not change. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: compose -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau compose write_tableau);

my $first  = parse_tableau( '+Z,+X', [ 0, 0, 0, 0 ], [0] );
my $second = parse_tableau( '+Y,+Z', [ 0, 0, 0, 0 ], [0] );
my $out    = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
compose( $first, $second, $out );
print write_tableau($out), "\n";
```

```text
+Z,+Y
```

- **Method:** It conjugates each row of `first` by `second`.

### `inverse`

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.

- **Call:** `inverse( $t, $out )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$out` | hash reference | none | Storage for the result. Do not share it with an input. | Same `n` as the inputs |

- **Result:** The updated `$out` tableau hash reference.

- **Errors:** It throws when: `out` has a different number of qubits than `t` (size mismatch); `out` does not change. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: inverse -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau inverse write_tableau);

my $t = parse_tableau( '+Y,+Z', [ 0, 0, 0, 0 ], [0] );
my $out = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
inverse( $t, $out );
print write_tableau($out), "\n";
```

```text
-Y,+Z
```

- **Method:** It transposes the symplectic bit matrix and fixes the signs.

### `conjugate_inverse`

**In plain words:** Tells you how a Pauli string changes when you undo a Clifford operation.

- **Call:** `conjugate_inverse( $t, $p, $out, $work )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A tableau `{n, bits, signs}`. | `n` from 1 to 16384 |
| `$p` | hash reference | none | A Pauli string `{n, x, z, phase}`. | `n` from 1 to 16384 |
| `$out` | hash reference | none | Storage for the result. Do not share it with an input. | Same `n` as the inputs |
| `$work` | array reference | 64-bit words | Scratch words. | At least `2 * words(n)` words |

- **Result:** The updated `$out` Pauli hash reference.

- **Errors:** It throws when: `p` or `out` has a different number of qubits than `t` (SizeMismatch), or `work` is too short (BufferTooSmall). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: conjugate_inverse -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau parse_pauli conjugate_inverse write_pauli);

my $t = parse_tableau( '+Y,+Z', [ 0, 0, 0, 0 ], [0] );
my $p = parse_pauli( '+X', [0], [0] );
my $out = parse_pauli( '+I', [0], [0] );
conjugate_inverse( $t, $p, $out, [ 0, 0 ] );
print write_pauli($out), "\n";
```

```text
-Y
```

- **Method:** It runs the inverse of the tableau on the string, with `work` as scratch storage.


### `random_clifford`

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.

- **Call:** `random_clifford( $out, $rng )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$out` | hash reference | none | Storage for the result. Do not share it with an input. | Same `n` as the inputs |
| `$rng` | code reference | 64-bit words | A function that returns a random unsigned 64-bit word each time. | Independent uniform words |

- **Result:** The updated `$out` tableau hash reference.

- **Errors:** It throws when: a row is still not allowed after 1000 draws (invalid input `rng`); then `out` is the identity. A good random source almost never does this. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: random_clifford -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau random_clifford write_tableau);

my $state = 88172645463325252;
my $rng   = sub {
    $state ^= $state << 13;
    $state ^= $state >> 7;
    $state ^= $state << 17;
    return $state;
};
my $out = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
random_clifford( $out, $rng );
print write_tableau($out), "\n";
```

```text
+Z,-Y
```

- **Method:** It draws each row at random until it has the correct commutation with the rows before it.

### `random_pauli`

**In plain words:** Makes a random Pauli string with a real sign. Each string, including the identity, is equally likely.

- **Call:** `random_pauli( $out, $rng )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$out` | hash reference | none | Storage for the result. Do not share it with an input. | Same `n` as the inputs |
| `$rng` | code reference | 64-bit words | A function that returns a random unsigned 64-bit word each time. | Independent uniform words |

- **Result:** The updated `$out` Pauli hash reference.

- **Errors:** It throws when: `out` is not valid (InvalidInput or SizeMismatch). An exception from `rng` passes through unchanged. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: random_pauli -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli random_pauli write_pauli);

my $state = 88172645463325252;
my $rng   = sub {
    $state ^= $state << 13;
    $state ^= $state >> 7;
    $state ^= $state << 17;
    return $state;
};
my $out = parse_pauli( '+III', [0], [0] );
random_pauli( $out, $rng );
print write_pauli($out), "\n";
```

```text
+ZZI
```

- **Method:** It draws random words and clears the padding bits.

### `random_pauli_nonidentity`

**In plain words:** Makes a random Pauli string with a real sign and at least one letter other than I.

- **Call:** `random_pauli_nonidentity( $out, $rng )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$out` | hash reference | none | Storage for the result. Do not share it with an input. | Same `n` as the inputs |
| `$rng` | code reference | 64-bit words | A function that returns a random unsigned 64-bit word each time. | Independent uniform words |

- **Result:** The updated `$out` Pauli hash reference.

- **Errors:** It throws when: `out` is not valid (InvalidInput or SizeMismatch). An exception from `rng` passes through unchanged. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: random_pauli_nonidentity -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli random_pauli_nonidentity write_pauli);

my $state = 88172645463325252;
my $rng   = sub {
    $state ^= $state << 13;
    $state ^= $state >> 7;
    $state ^= $state << 17;
    return $state;
};
my $out = parse_pauli( '+III', [0], [0] );
random_pauli_nonidentity( $out, $rng );
print write_pauli($out), "\n";
```

```text
+ZZI
```

- **Method:** It draws strings until one is not the identity.

### `state_work_len`

**In plain words:** Tells how many words of work memory the measurement functions need (`4 words(n)`).

- **Call:** `state_work_len( $n )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$n` | integer | qubits | Number of qubits. | 1 to 16384 |

- **Result:** Integer.

- **Errors:** It throws when `n` is 0 or more than 16384 (InvalidInput). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: state_work_len -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(state_work_len);
print state_work_len(3), "\n";
```

```text
4
```

- **Method:** It gives 4 times `words(n)`.


### `canonical_rows_len`

**In plain words:** Tells you how many 64-bit words `stabilizer_canonical_form` writes into `rows` for `n` qubits.

- **Call:** `canonical_rows_len( $n )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$n` | integer | qubits | Number of qubits. | 1 to 16384 |

- **Result:** Integer.

- **Errors:** It throws when `n` is 0 or more than 16384 (InvalidInput). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: canonical_rows_len -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(canonical_rows_len);
print canonical_rows_len(3), "\n";
```

```text
6
```

- **Method:** It gives `2 * n * words(n)`.


### `zero_state`

**In plain words:** Makes the state of `n` qubits that are all `|0>`.

- **Call:** `zero_state( $out )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$out` | hash reference | none | A tableau `{n, bits, signs}` with zero arrays of the right size. | `n` from 1 to 16384 |

- **Result:** The same `$out`, now the state `|0...0>`.

- **Errors:** It throws when `n` is out of range (InvalidInput) or an array has the wrong length (SizeMismatch). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: zero_state -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(zero_state tableau_bits_len tableau_signs_len write_tableau);
my $s = zero_state( { n => 2, bits => [ (0) x tableau_bits_len(2) ], signs => [ (0) x tableau_signs_len(2) ] } );
my $text;
write_tableau( $s, \$text );
print "$text\n";
```

```text
+XI,+IX,+ZI,+IZ
```

- **Method:** It writes the identity tableau: X rows are the destabilizers and Z rows are the stabilizers.


### `measure_z`

**In plain words:** Measures one qubit in the Z basis. If the result is not certain, it is the bit that you give, and the state collapses to match.

- **Call:** `measure_z( $t, $qubit, $random_bit, $work )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A state: a tableau `{n, bits, signs}`. The first `n` rows are destabilizers and the last `n` rows are stabilizers. | Valid tableau |
| `$qubit` | integer | none | The qubit to measure. | 0 to n-1 |
| `$random_bit` | integer | none | The result to use when it is not certain. | 0 or 1 |
| `$work` | array reference | 64-bit words | Work memory. | At least `state_work_len(n)` words |

- **Result:** Array reference `[outcome, random]`. An outcome of 1 is the eigenvalue -1. `random` is 1 when the result was not certain. `$t` changes.

- **Errors:** It throws when `qubit` is out of range (InvalidInput) or `work` is too short (BufferTooSmall). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: measure_z -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(zero_state apply_circuit tableau_bits_len tableau_signs_len state_work_len measure_z);

my $n = 2;
my $t = zero_state( { n => $n, bits => [ (0) x tableau_bits_len($n) ], signs => [ (0) x tableau_signs_len($n) ] } );
apply_circuit( $t, [ { kind => 0, a => 0 }, { kind => 6, a => 0, b => 1 } ] );
my $work = [ (0) x state_work_len($n) ];
my $m = measure_z( $t, 0, 1, $work );
print join( q{ }, @{$m} ), "\n";
```

```text
1 1
```

- **Method:** It multiplies the rows that anticommute with Z by the pivot stabilizer, as in the notes of the Rust module.


### `measure_pauli`

**In plain words:** Measures any Hermitian Pauli string (phase +1 or -1).

- **Call:** `measure_pauli( $t, $p, $random_bit, $work )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A state, as for `measure_z`. | Valid tableau |
| `$p` | hash reference | none | A Pauli string `{n, x, z, phase}` with the same `n` as `$t`. | Phase 0 or 2 |
| `$random_bit` | integer | none | The result to use when it is not certain. | 0 or 1 |
| `$work` | array reference | 64-bit words | Work memory. | At least `state_work_len(n)` words |

- **Result:** As `measure_z`.

- **Errors:** It throws when `p` has an imaginary phase (InvalidInput), has another size than `t` (SizeMismatch) or `work` is too short (BufferTooSmall). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: measure_pauli -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(zero_state apply_circuit tableau_bits_len tableau_signs_len state_work_len measure_pauli parse_pauli);

my $n = 2;
my $t = zero_state( { n => $n, bits => [ (0) x tableau_bits_len($n) ], signs => [ (0) x tableau_signs_len($n) ] } );
apply_circuit( $t, [ { kind => 0, a => 0 }, { kind => 6, a => 0, b => 1 } ] );
my $work = [ (0) x state_work_len($n) ];
my $m = measure_pauli( $t, parse_pauli( '+XX', [0], [0] ), 0, $work );
print join( q{ }, @{$m} ), "\n";
```

```text
0 0
```

- **Method:** It works as `measure_z` for the string `p`.


### `expectation`

**In plain words:** Gives the mean value of a Hermitian Pauli string on the state: -1, 0 or 1. The state does not change.

- **Call:** `expectation( $t, $p, $work )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A state. | Valid tableau |
| `$p` | hash reference | none | A Pauli string with the same `n`. | Phase 0 or 2 |
| `$work` | array reference | 64-bit words | Work memory. | At least `state_work_len(n)` words |

- **Result:** The integer -1, 0 or 1.

- **Errors:** It throws as `measure_pauli`. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: expectation -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(zero_state apply_circuit tableau_bits_len tableau_signs_len state_work_len expectation parse_pauli);

my $n = 2;
my $t = zero_state( { n => $n, bits => [ (0) x tableau_bits_len($n) ], signs => [ (0) x tableau_signs_len($n) ] } );
apply_circuit( $t, [ { kind => 0, a => 0 }, { kind => 6, a => 0, b => 1 } ] );
my $work = [ (0) x state_work_len($n) ];
print join( q{ }, map { expectation( $t, parse_pauli( $_, [0], [0] ), $work ) } qw(+ZZ -ZZ +ZI) ), "\n";
```

```text
1 -1 0
```

- **Method:** It tests the string against each stabilizer and destabilizer pairing.


### `reset_z`

**In plain words:** Sets a qubit to `|0>`: it measures Z and flips the qubit if the result was -1.

- **Call:** `reset_z( $t, $qubit, $random_bit, $work )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A state. | Valid tableau |
| `$qubit` | integer | none | The qubit to reset. | 0 to n-1 |
| `$random_bit` | integer | none | The result to use when it is not certain. | 0 or 1 |
| `$work` | array reference | 64-bit words | Work memory. | At least `state_work_len(n)` words |

- **Result:** As `measure_z`: the measurement that was made.

- **Errors:** It throws as `measure_z`. Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: reset_z -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(zero_state apply_circuit tableau_bits_len tableau_signs_len state_work_len reset_z expectation parse_pauli);

my $n = 2;
my $t = zero_state( { n => $n, bits => [ (0) x tableau_bits_len($n) ], signs => [ (0) x tableau_signs_len($n) ] } );
apply_circuit( $t, [ { kind => 0, a => 0 }, { kind => 6, a => 0, b => 1 } ] );
my $work = [ (0) x state_work_len($n) ];
my $m = reset_z( $t, 0, 1, $work );
print join( q{ }, @{$m}, expectation( $t, parse_pauli( '+ZI', [0], [0] ), $work ) ), "\n";
```

```text
1 1 1
```

- **Method:** It measures Z, then applies X when the outcome is 1.


### `stabilizer_canonical_form`

**In plain words:** Writes the stabilizer rows in one fixed reduced form, so two equal states give equal output.

- **Call:** `stabilizer_canonical_form( $t, $rows, $signs )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$t` | hash reference | none | A state. | Valid tableau |
| `$rows` | array reference | 64-bit words | Output: the `n` rows, x words then z words for each row. | `canonical_rows_len(n)` words |
| `$signs` | array reference | 64-bit words | Output: one sign bit for each row. | `words(n)` words |

- **Result:** The tableau `$t`. The form is in `$rows` and `$signs`.

- **Errors:** It throws when `rows` or `signs` has the wrong length (SizeMismatch). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: stabilizer_canonical_form -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(zero_state apply_circuit tableau_bits_len tableau_signs_len state_work_len stabilizer_canonical_form canonical_rows_len);

my $n = 2;
my $t = zero_state( { n => $n, bits => [ (0) x tableau_bits_len($n) ], signs => [ (0) x tableau_signs_len($n) ] } );
apply_circuit( $t, [ { kind => 0, a => 0 }, { kind => 6, a => 0, b => 1 } ] );
my $work = [ (0) x state_work_len($n) ];
my ( $rows, $signs ) = ( [ (0) x canonical_rows_len($n) ], [0] );
stabilizer_canonical_form( $t, $rows, $signs );
print join( q{ }, @{$rows}, q{|}, @{$signs} ), "\n";
```

```text
3 0 0 3 | 0
```

- **Method:** It reduces the rows by Gaussian elimination over the two-element field.


### `states_equal`

**In plain words:** Tells if two states of the same size are the same state.

- **Call:** `states_equal( $a, $b, $work )`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$a` | hash reference | none | A state. | Valid tableau |
| `$b` | hash reference | none | A state with the same `n`. | Same `n` as `$a` |
| `$work` | array reference | 64-bit words | Work memory. | At least `state_work_len(n)` words |

- **Result:** The integer 1 or 0.

- **Errors:** It throws when the sizes differ (SizeMismatch) or `work` is too short (BufferTooSmall). Each error is an exception object: see [Errors](#errors). Correct the input and call again.

- **Example:**

<!-- example: states_equal -->

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(zero_state apply_circuit tableau_bits_len tableau_signs_len state_work_len states_equal);

my $n = 2;
my $t = zero_state( { n => $n, bits => [ (0) x tableau_bits_len($n) ], signs => [ (0) x tableau_signs_len($n) ] } );
apply_circuit( $t, [ { kind => 0, a => 0 }, { kind => 6, a => 0, b => 1 } ] );
my $work = [ (0) x state_work_len($n) ];
my $u = zero_state( { n => $n, bits => [ (0) x tableau_bits_len($n) ], signs => [ (0) x tableau_signs_len($n) ] } );
print join( q{ }, states_equal( $t, $t, $work ), states_equal( $t, $u, $work ) ), "\n";
```

```text
1 0
```

- **Method:** It tests that each stabilizer of `a` has the value 1 on `b`.


## C names that have another name here

These C functions have no sub with the same name. Each has the reason:

- `identity`, `letter`, `set_letter`: a Pauli string is a hash. Make one with `parse_pauli`, and read or set a letter in the `x` and `z` bits.
- `tableau_identity`: `zero_state` writes the same tableau.
- `tableau_row`: a tableau is a hash. `write_tableau` gives all rows as text.
- `state_apply_gate`, `state_apply_circuit`: a state is a tableau hash. Use `apply_gate` and `apply_circuit`.
- `error_kind`, `error_kind_name`: an error is an exception object, and its class gives the kind.
- `version`: read `$Math::RiceMath::Pauli::VERSION`.

## Errors

Catch an error with `eval`. Save `$@` at once. Check `->isa` before you use an accessor. The library throws these classes. Each is a subclass of `Math::RiceMath::Pauli::Error`:

| Class | `kind` | Cause |
| --- | --- | --- |
| `InvalidInput` | 1 | An argument is out of range, such as a qubit index that is too large. |
| `SizeMismatch` | 2 | Two values have different qubit counts, or an array has the wrong length. |
| `NotSymplectic` | 3 | The rows of a tableau break the symplectic rule. |
| `Parse` | 4 | The text is bad. `index` is the byte offset. |
| `BufferTooSmall` | 5 | Your output storage is too short. |
| `NullPointer` | 6 | A null pointer reached the C library. |
| `Panic` | 7 | The core library stopped on an internal fault. |
| `UnknownError` | 8 | A status code that this module does not know. |

The fields of the exception object are accessors:

- `status`: the C status code.
- `kind` and `kind_name`: the number and the name from the table.
- `field`: the name of the input that is wrong.
- `reason`: the cause, in words.
- `position`: the zero-based number of the C argument.
- `expected`, `found`, `index`, `expected_value` and `found_value`: optional details. They are `undef` when C gives none. `index` is the byte offset of a parse error. It is not the same as `position`.

The text of the exception holds its kind, its field and its reason. When a call fails, the output storage may have changed.

`Math::RiceMath::Pauli::Error::LibraryNotFound` is thrown when the shared library is missing. It names the place that was set by `RICEMATH_PAULI_LIB` and the default place. It has no C detail fields. An exception from a random callback is not wrapped. You get the original exception.

```perl
my $ok = eval { apply_h( $tableau, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Pauli::Error::InvalidInput') ) {
        print $error->field, "\n";    # q
    }
}
```

## Number types

- **Counts and indexes:** whole numbers. A qubit count is 1 to 16384.
- **Words:** unsigned 64-bit integers. Perl needs a 64-bit build for this.
- **Phase:** an integer from 0 to 3. It is the power of `i`.
- **Predicates:** the integers 0 and 1.
- **Text:** strings.
- **No floating point:** the library has no function that takes or gives a floating-point number. It has no single-precision form.

## Accuracy

The library uses whole numbers and bits only, so its answers are exact. There is no rounding and no tolerance. The tests compare each result of the Perl module with the result of the Rust core on the same input, word by word, and they compare the error details too. The largest difference is 0. The examples on this page are also run by a test, and the printed text must be equal.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-pauli/blob/main/CHANGELOG.md).

### Unreleased

- The guides list the five error kinds of the core library. They also say which functions each language binding has.
- The C library `capi/` has a static and a shared library with a generated header. The Perl module calls it. It is in this repository and in no package registry. Build it from a checkout.
- Perl module `Math::RiceMath::Pauli` 0.1.2 is in the folder `perl/`. It is not on CPAN.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-pauli/issues).


## Technical notes

This part is for people who maintain the binding.

### How the binding is made

FFI::Platypus 2.x calls the [C library](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md), which calls the Rust core.
The binding has no mathematical implementation of its own. Results use the same
integer words and phases as the core; no floating point or tolerance is involved.
FFI::Platypus is the only runtime dependency. Test2::V0 is required for tests.

### Lint and tests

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

`20-docs.t` runs the example, checks each output line against this page,
compares the Perl block with the script, and checks all exports appear in the API
table. `21-dist.t` copies the manifest files to a temporary directory outside the
checkout, runs `perl Makefile.PL`, `make distcheck` and `make dist`, and checks that
a nonempty tarball was made. It skips with a reason if `make` is unavailable and
cleans its temporary directory. It never publishes or creates build files in `perl/`.

### Example script

The script `perl/examples/example.pl` is below. The test `20-docs.t` checks that this block equals the script.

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
