# Releasing pyrmathpauli to PyPI

The `wheels` workflow (`.github/workflows/wheels.yml`) builds the wheels and publishes them to PyPI
when a `py-v*` tag is pushed. It uses PyPI trusted publishing: there is no token and no secret.

## One-time setup: the trusted publisher

On PyPI, add a trusted publisher for the project `pyrmathpauli` with these fields:

- PyPI project: `pyrmathpauli`
- Owner: `ricemath`
- Repository: `ricemath-pauli`
- Workflow: `wheels.yml`
- Environment: `pypi`

The publisher must exist before the first tag is pushed.

## Version

The Python version follows the crate version: `version` in `python/pyproject.toml` is the same as
`version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the crate, and its
tag is `py-v0.1.1`. The gate fails when the two versions differ (`tools/check_versions.py`).

## Release steps

1. Bump `version` in `python/pyproject.toml` and in the root `Cargo.toml` (the tag must match it).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`.
4. The `publish` job runs after the wheel jobs. It checks that the `version` in `python/pyproject.toml`
   equals the tag without `py-v`, and that every file in `dist` starts with `pyrmathpauli-`. Then it
   uploads the wheels to PyPI.

A tag `v*` (the Rust release) does not start this workflow.
