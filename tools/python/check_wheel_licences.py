#!/usr/bin/env python3
"""Check wheel licence files against the repository root copies."""

from __future__ import annotations

import sys
import zipfile
from pathlib import Path

LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = Path(__file__).resolve().parents[2]


def normalized(data: bytes) -> bytes:
    """Normalize line endings for cross-platform licence comparisons."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check(folder: Path) -> None:
    """Verify every wheel contains exact normalized root licence copies."""
    expected = {name: normalized((ROOT / name).read_bytes()) for name in LICENCES}
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        raise ValueError("no wheel files in folder: " + str(folder))
    for wheel in wheels:
        with zipfile.ZipFile(wheel) as archive:
            names = set(archive.namelist())
            for name, content in expected.items():
                matches = [
                    entry
                    for entry in names
                    if entry.endswith(f".dist-info/licenses/{name}")
                    and entry.count("/") >= 2
                ]
                if len(matches) != 1:
                    raise ValueError(
                        "wheel licence path count mismatch: "
                        + str(wheel)
                        + ": .dist-info/licenses/"
                        + name
                        + ": "
                        + str(len(matches))
                    )
                if normalized(archive.read(matches[0])) != content:
                    raise ValueError(
                        "wheel licence differs from root: "
                        + str(wheel)
                        + ": "
                        + matches[0]
                        + " differs from root "
                        + name
                    )


def main(argv: list[str]) -> int:
    """Check command-line wheel folder and report validation result."""
    if len(argv) != 2:
        print(f"usage: {Path(argv[0]).name} FOLDER", file=sys.stderr)
        return 2
    try:
        check(Path(argv[1]))
    except (OSError, ValueError, zipfile.BadZipFile) as error:
        print(f"wheel licences: {error}", file=sys.stderr)
        return 1
    print(f"wheel licences: checked {len(list(Path(argv[1]).glob('*.whl')))} wheel(s)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
