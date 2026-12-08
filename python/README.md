# pyrmathpauli

Python package of `ricemath-pauli`: Pauli strings and stabilizer tableaux on bit-packed words. The package
calls the C library of the Rust crate through `ctypes`; a platform wheel holds that library in
`pyrmathpauli/_lib/`. The words of every result are the words of the Rust result.

```sh
pip install pyrmathpauli
```

```python
import pyrmathpauli
```

See `docs/python.md` in https://github.com/ricemath/ricemath-pauli-rust for the API. Licence: MIT OR Apache-2.0.
