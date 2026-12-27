"""Focused checks for source-package licence handling."""

import os
import subprocess
import tarfile
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


class SdistWorkflowTests(unittest.TestCase):
    """Check source-package licence handling and workflow wiring."""

    def test_script_restores_python_licences_when_maturin_fails(self) -> None:
        """Restore licence copies after a failed maturin invocation."""
        with tempfile.TemporaryDirectory() as temp:
            fake_bin = Path(temp) / "bin"
            fake_bin.mkdir()
            fake = fake_bin / "maturin"
            fake.write_text("#!/usr/bin/env bash\nexit 7\n", encoding="utf-8")
            fake.chmod(0o755)
            python_copies = ROOT / "python"
            originals = {}
            for name in LICENCES:
                path = python_copies / name
                originals[name] = path.read_bytes() if path.exists() else None
                path.write_text(f"failure case {name}\n", encoding="utf-8")
            try:
                env = os.environ | {"PATH": f"{fake_bin}:{os.environ['PATH']}"}
                run_method = "run"
                process_runner = getattr(subprocess, run_method)
                result = process_runner(
                    ["/bin/bash", "tools/python/build_sdist.sh", str(Path(temp) / "out")],
                    cwd=ROOT,
                    env=env,
                    check=False,
                    timeout=20,
                )
                assert result.returncode == 7
                for name in LICENCES:
                    assert (python_copies / name).read_text(encoding="utf-8") == (
                        f"failure case {name}\n"
                    )
            finally:
                for name, content in originals.items():
                    path = python_copies / name
                    if content is None:
                        path.unlink(missing_ok=True)
                    else:
                        path.write_bytes(content)

    def test_script_builds_once_and_restores_python_licences(self) -> None:
        """Build one archive and restore the Python licence copies."""
        with tempfile.TemporaryDirectory() as temp:
            temp_path = Path(temp)
            fake_bin = temp_path / "bin"
            fake_bin.mkdir()
            record = temp_path / "calls"
            fake = fake_bin / "maturin"
            fake.write_text(
                "#!/usr/bin/env python3\n"
                "import os, sys, tarfile\n"
                "from pathlib import Path\n"
                "args = sys.argv[1:]\n"
                "assert args[0] == 'sdist'\n"
                "out = Path(args[args.index('--out') + 1])\n"
                f"Path({str(record)!r}).write_text('called')\n"
                "out.mkdir(parents=True, exist_ok=True)\n"
                "archive = out / 'sample.tar.gz'\n"
                "with tarfile.open(archive, 'w:gz') as tar:\n"
                "    for name in ('LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'):\n"
                "        path = Path.cwd().parent / name\n"
                "        tar.add(path, arcname='sample/' + name)\n",
                encoding="utf-8",
            )
            fake.chmod(0o755)
            python_copies = ROOT / "python"
            originals = {}
            for name in LICENCES:
                path = python_copies / name
                originals[name] = path.read_bytes() if path.exists() else None
                path.write_text(f"temporary {name}\n", encoding="utf-8")
            try:
                env = os.environ | {"PATH": f"{fake_bin}:{os.environ['PATH']}"}
                run_method = "run"
                process_runner = getattr(subprocess, run_method)
                result = process_runner(
                    ["/bin/bash", "tools/python/build_sdist.sh", str(temp_path / "out")],
                    cwd=ROOT,
                    env=env,
                    check=False,
                    timeout=20,
                )
                assert result.returncode == 0
                assert record.exists()
                archives = list((temp_path / "out").glob("*.tar.gz"))
                assert len(archives) == 1
                with tarfile.open(archives[0]) as archive:
                    members = archive.getnames()
                for name in LICENCES:
                    assert members.count(f"sample/{name}") == 1
                    assert (python_copies / name).read_text(encoding="utf-8") == (
                        f"temporary {name}\n"
                    )
            finally:
                for name, content in originals.items():
                    path = python_copies / name
                    if content is None:
                        path.unlink(missing_ok=True)
                    else:
                        path.write_bytes(content)

    def test_workflows_do_not_invoke_maturin_sdist_directly(self) -> None:
        """Require source-package workflows to use the wrapper script."""
        workflows = [
            ROOT / ".github/workflows/wheels.yml",
            ROOT / ".github/workflows/platform-wheels.yml",
        ]
        for workflow in workflows:
            if not workflow.exists():
                continue
            text = workflow.read_text(encoding="utf-8")
            for line_number, line in enumerate(text.splitlines(), 1):
                if "maturin sdist" in line:
                    self.fail(
                        f"{workflow.relative_to(ROOT)}:{line_number} "
                        "invokes maturin sdist directly"
                    )
            if workflow.name == "wheels.yml":
                assert "bash tools/python/build_sdist.sh sdist-out" in text


if __name__ == "__main__":
    unittest.main()
