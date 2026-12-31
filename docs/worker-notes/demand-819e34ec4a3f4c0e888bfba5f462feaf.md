I will trace the Python source-package gate and its Cargo patch configuration.
The retained failure says the packaged crate cannot resolve the local shared number crate.
I will make a scoped packaging fix and run focused checks for that path.
The source package needs the local crate as a direct dependency, not only a Cargo patch.
I added the explicit path dependency in python/pyo3/Cargo.toml; next I am checking lockfile and packaging metadata.
The focused Python sdist workflow tests pass (7 tests), and Cargo locked check passes with the new dependency.
I am checking the final diff and recording the focused evidence; the full gate is intentionally not run in this session.
