# Math::RiceMath::Pauli

This module calculates with Pauli strings and Clifford tableaux. It binds the C library of ricemath-pauli with FFI::Platypus.

## Install

1. Get a prebuilt C archive from <https://github.com/ricemath/ricemath-pauli/releases>.
2. Set `RICEMATH_PAULI_LIB` to the path of the shared library.
3. Run `cpanm Math::RiceMath::Pauli`.

## Example

```perl
use Math::RiceMath::Pauli;
print Math::RiceMath::Pauli::words(65), "\n";
```

See [docs/perl.md](https://github.com/ricemath/ricemath-pauli/blob/HEAD/docs/perl.md).
