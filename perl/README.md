# Math::RiceMath::Pauli

This module calculates with Pauli strings and Clifford tableaux. It binds the C library of ricemath-pauli with FFI::Platypus.

## Install

The package is not on CPAN yet. Build it from the source with the steps in [docs/perl.md](https://github.com/ricemath/ricemath-pauli/blob/HEAD/docs/perl.md).
When the package is on CPAN, `cpanm Math::RiceMath::Pauli` installs it.

## Example

```perl
use Math::RiceMath::Pauli;
print Math::RiceMath::Pauli::words(65), "\n";
```

See [docs/perl.md](https://github.com/ricemath/ricemath-pauli/blob/HEAD/docs/perl.md).
