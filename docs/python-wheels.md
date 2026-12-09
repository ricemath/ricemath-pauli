# pyrmathpauli wheels

The workflow `.github/workflows/wheels.yml` builds the wheels with maturin.

## Platforms

| Operating system | CPU | Platform tag | Python and ABI tag |
|---|---|---|---|
| Linux | x86_64 | `manylinux_2_17_x86_64` (`manylinux2014_x86_64`) | `cp311-abi3` |
| Linux | aarch64 | `manylinux_2_17_aarch64` (`manylinux2014_aarch64`) | `cp311-abi3` |
| macOS | x86_64 | `macosx_11_0_x86_64` | `cp311-abi3` |
| macOS | arm64 | `macosx_11_0_arm64` | `cp311-abi3` |
| Windows | x86_64 | `win_amd64` | `cp311-abi3` |

The Linux builds set `manylinux: auto`. They run in a manylinux2014 container (glibc 2.17).
The pyo3 module and the C library are both built in that container.
The workflow makes no musllinux wheel.
The macOS builds set the minimum version 11.0.

## Content of a wheel

- The compiled pyo3 module `pyrmathpauli._native_pyo3`.
- The C library in `pyrmathpauli/_lib/`.
- The Python files of the package, which include the ctypes layer.
- The type marker `py.typed` and the `.pyi` stub files.
- The licence files.

## Runtime dependencies

A wheel has no runtime dependency.

## Source distribution

The workflow builds no source distribution.
To build the package yourself, see [Install pyrmathpauli](python-install.md#build-from-source).

## Tests of each wheel

The workflow installs each wheel in a new virtual environment with Python 3.12.
It runs `python/tests/test_pyo3_wheel.py` and `python/tests/test_replay.py`.
These tests check the compiled module and compare results with the Rust result words.

## Releases

1. A tag that starts with `v` starts the workflow. A person can also start it by hand.
2. The workflow keeps the wheels as workflow artifacts.
3. A person uploads the wheels to PyPI by hand.

The wheel workflow has no publish step and uses no secret.
