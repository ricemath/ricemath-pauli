# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it in the wheel as `pyrmathpauli/_lib/`."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
CRATE = "ricemath-pauli-capi"


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_pauli_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_pauli_capi.dylib"
    return "libricemath_pauli_capi.so"


class BuildWithCargo(build_py):
    """Run the cargo release build, then copy the C library into the build copy of the package."""

    def run(self) -> None:
        """Build the C library with cargo and copy it into the build copy."""
        super().run()
        cargo = os.environ.get("CARGO", "cargo")
        # The tool is the cargo of the packager's own environment, with fixed arguments.
        subprocess.run(  # noqa: S603
            [cargo, "build", "--release", "--locked", "-p", CRATE], cwd=REPO, check=True
        )
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = REPO / "target" / triple / "release" if triple else REPO / "target" / "release"
        source = release / library_name()
        if not source.is_file():
            msg = f"cargo build made no C library at {source}"
            raise FileNotFoundError(msg)
        folder = Path(self.build_lib) / "pyrmathpauli" / "_lib"
        folder.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, folder / library_name())


class PlatformDistribution(Distribution):
    """A distribution with a native part: the wheel tag names the platform, never `-any`."""

    def has_ext_modules(self) -> bool:
        """Return True so the wheel is platform-specific."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes needs only the library's platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Return the tag with the Python and ABI parts fixed."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


setup(
    cmdclass={"build_py": BuildWithCargo, "bdist_wheel": PlatformWheel},
    distclass=PlatformDistribution,
)
