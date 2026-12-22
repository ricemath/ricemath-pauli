"""Require the full native matrix before Maven packaging or publication."""

from pathlib import Path

root = Path("target/java-natives/native")
expected = {
    "linux-x86_64/libricemath_pauli_capi.so",
    "linux-aarch64/libricemath_pauli_capi.so",
    "macos-x86_64/libricemath_pauli_capi.dylib",
    "macos-aarch64/libricemath_pauli_capi.dylib",
    "windows-x86_64/ricemath_pauli_capi.dll",
}
actual = {p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file()}
assert actual == expected, f"native matrix mismatch: {actual ^ expected}"
assert all((root / p).stat().st_size for p in expected), "empty native library"
print("Java native matrix: PASS (5 libraries)")
