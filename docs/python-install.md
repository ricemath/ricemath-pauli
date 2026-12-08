# Install pyrmathpauli

## Install with pip

```sh
pip install pyrmathpauli
```

## Python versions

The package needs CPython 3.11 or later (`requires-python = ">=3.11"`).
A wheel has the tag `cp311-abi3`. One wheel serves CPython 3.11 and later on its platform.
See [pyrmathpauli wheels](python-wheels.md) for the platforms.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathpauli
```

On Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathpauli
```

## Check the installation

```sh
python -c "import pyrmathpauli as rp; print(rp.write_pauli(rp.parse_pauli('+XYZ', 1, 1), 8))"
```

The command prints `+XYZ`. The same check in a Python file:

```python
import pyrmathpauli as rp

assert rp.write_pauli(rp.parse_pauli("+XYZ", 1, 1), 8) == "+XYZ"
```

## Build from source

Use this procedure when no wheel matches your platform.

You need these tools:

- Rust. The file `rust-toolchain.toml` selects the `stable` channel. The pyo3 crate needs Rust 1.85 or later.
- maturin, version 1.8 or later and below 2.
- A copy of the [repository](https://github.com/ricemath/ricemath-pauli).

Run these commands in the root of the repository.

1. Build the C library.
2. Copy the C library into the package.
3. Build the wheel.
4. Install the wheel.

```sh
cargo build --release --locked -p ricemath-pauli-capi
mkdir -p python/pyrmathpauli/_lib
cp target/release/libricemath_pauli_capi.so python/pyrmathpauli/_lib/
(cd python && maturin build --release --locked --out ../target/wheels)
python -m pip install target/wheels/pyrmathpauli-*.whl
```

These commands are for Linux.
On macOS, the library file is `libricemath_pauli_capi.dylib`.
On Windows, it is `ricemath_pauli_capi.dll`.

The test script `tools/gate.sh` builds the Linux wheel with this command in the `python` folder:

```sh
maturin build --quiet --release --offline --locked --compatibility linux \
  --target-dir "$OLDPWD/target/pyo3" --out "$OLDPWD/target/wheels"
```

The option `--offline` needs all Rust dependencies on your computer before the build.

## Use your own C library

Set the environment variable `RICEMATH_PAULI_LIB` to the full path of your library file.
For example, on Linux:

```sh
export RICEMATH_PAULI_LIB="$PWD/target/release/libricemath_pauli_capi.so"
```

Without the variable, the package first looks in `_lib/` next to `_native.py`.
Then it looks in `target/release/` of a repository copy.
When the variable is set, the package looks only at that path.

## Library not found

If there is no library file, `import pyrmathpauli` raises `LibraryNotFoundError`.
This class is a subclass of `OSError`.
The message starts with `C library not found:`.
It shows the value of `RICEMATH_PAULI_LIB`, the installed path and the release build path.

## Uninstall

```sh
pip uninstall pyrmathpauli
```
