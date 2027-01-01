# Excel XLL add-in

The XLL gives the Pauli library to Windows desktop Excel through `PAULI` worksheet functions.
See [the XLL page](../docs/excel-xll.md) for installation, range formats and function arguments.

`PAULI.VERSION()` takes no arguments and returns the loaded C library version as text.
The registration and UDF harness compares this text with `rm_pauli_version()`.

`random_clifford`, `random_pauli` and `random_pauli_nonidentity` require a caller random source
callback. A worksheet cell cannot pass a callback, so the XLL does not expose these functions.
