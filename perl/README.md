# Math::RiceMath::Pauli

This module calculates with Pauli strings and Clifford tableaux. It binds the C library of ricemath-pauli with FFI::Platypus.

## Install

```sh
cpanm Math::RiceMath::Pauli@0.1.2
```

If the registry does not have this version, build it from the source using the steps in [docs/perl.md](https://github.com/ricemath/ricemath-pauli/blob/HEAD/docs/perl.md).

## Example

```perl
use Math::RiceMath::Pauli;
print Math::RiceMath::Pauli::words(65), "\n";
```

See [docs/perl.md](https://github.com/ricemath/ricemath-pauli/blob/HEAD/docs/perl.md).
