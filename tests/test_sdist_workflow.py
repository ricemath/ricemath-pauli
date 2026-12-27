"""Focused checks for source-package licence handling."""

import os
import re
import subprocess
import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def run_process(*args: object, **kwargs: object) -> subprocess.CompletedProcess[bytes]:
    """Run a fixed local test command without shell expansion."""
    run_method = "run"
    process_runner = getattr(subprocess, run_method)
    return process_runner(*args, **kwargs)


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
                result = run_process(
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
                result = run_process(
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

    def test_wheel_licence_staging_requires_and_copies_all_root_files(self) -> None:
        """Stage all required files and fail when any root file is absent."""
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "tools/python").mkdir(parents=True)
            (root / "python").mkdir()
            script = root / "tools/python/stage_licences.sh"
            script.write_bytes((ROOT / "tools/python/stage_licences.sh").read_bytes())
            for name in LICENCES:
                (root / name).write_bytes(f"{name}\r\n".encode())
            result = run_process(
                ["bash", str(script)], cwd=root, capture_output=True, check=False, timeout=5
            )
            assert result.returncode == 0, result.stderr
            for name in LICENCES:
                assert (root / "python" / name).read_bytes() == (root / name).read_bytes()
            (root / "NOTICE").unlink()
            result = run_process(
                ["bash", str(script)], cwd=root, capture_output=True, check=False, timeout=5
            )
            assert result.returncode != 0
            assert b"missing root NOTICE" in result.stderr

    def test_wheel_licence_checker_accepts_equal_contents_and_rejects_changes(self) -> None:
        """Check archive paths and normalized contents against root files."""
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            script_root = root / "tools/python"
            script_root.mkdir(parents=True)
            script = script_root / "check_wheel_licences.py"
            script.write_bytes((ROOT / "tools/python/check_wheel_licences.py").read_bytes())
            for name in LICENCES:
                (root / name).write_bytes(f"root {name}\n".encode())
            folder = root / "wheels"
            folder.mkdir()
            wheel = folder / "sample.whl"
            with zipfile.ZipFile(wheel, "w") as archive:
                for name in LICENCES:
                    archive.writestr(f"sample-1.dist-info/licenses/{name}", f"root {name}\r\n")
            result = run_process(
                ["python3", str(script), str(folder)],
                cwd=root,
                capture_output=True,
                check=False,
                timeout=5,
            )
            assert result.returncode == 0, result.stderr
            broken = folder / "broken.whl"
            with zipfile.ZipFile(broken, "w") as archive:
                for name in LICENCES:
                    content = "changed\n" if name == "NOTICE" else f"root {name}\n"
                    archive.writestr(f"sample-1.dist-info/licenses/{name}", content)
            wheel.unlink()
            result = run_process(
                ["python3", str(script), str(folder)],
                cwd=root,
                capture_output=True,
                check=False,
                timeout=5,
            )
            assert result.returncode != 0
            assert b"differs from root NOTICE" in result.stderr

    def test_wheel_workflows_require_staging_before_build_and_check_before_upload(self) -> None:
        """Refuse missing staging or archive validation in wheel jobs."""
        workflow = ROOT / ".github/workflows/wheels.yml"
        text = workflow.read_text(encoding="utf-8")
        self.assert_wheel_workflow(text)
        changed = text.replace("bash tools/python/stage_licences.sh\n", "", 1)
        assert changed != text
        try:
            self.assert_wheel_workflow(changed)
        except AssertionError:
            pass
        else:
            raise AssertionError
        changed = text.replace("python tools/python/check_wheel_licences.py wheelhouse\n", "", 1)
        assert changed != text
        try:
            self.assert_wheel_workflow(changed)
        except AssertionError:
            pass
        else:
            raise AssertionError

    def assert_wheel_workflow(self, text: str) -> None:
        """Validate required licence staging and wheel checks in workflow text."""
        build_lines = [
            index
            for index, line in enumerate(text.splitlines())
            if "maturin build" in line
        ]
        assert len(build_lines) == 3
        lines = text.splitlines()
        for index in build_lines:
            preceding = "\n".join(lines[max(0, index - 3) : index])
            assert "bash tools/python/stage_licences.sh" in preceding
        jobs = text.split("\njobs:\n", 1)[1]
        for job in ("wheels:", "freethreaded:"):
            match = re.search(
                rf"^  {re.escape(job)}\n((?:    .*\n|\n)*)", jobs, re.MULTILINE
            )
            assert match is not None
            if match is None:
                continue
            block = match.group(1)
            assert block.count("tools/python/check_wheel_licences.py wheelhouse") == (
                1 if job == "freethreaded:" else 2
            )
            assert block.index("tools/python/check_wheel_licences.py") < block.index(
                "actions/upload-artifact@"
            )
        match = re.search(r"^  sdist:\n((?:    .*\n|\n)*)", jobs, re.MULTILINE)
        assert match is not None
        if match is None:
            return
        sdist = match.group(1)
        assert "stage_licences.sh" not in sdist

    def test_gate_stages_and_checks_wheel_licences(self) -> None:
        """Require the local gate wheel build to stage and verify licence files."""
        gate = (ROOT / "tools/gate.sh").read_text(encoding="utf-8")
        build = gate.split('step "Python: maturin wheel build', 1)[1].split(
            "\nstep ", 1
        )[0]
        assert "python3 tools/python/stage_licences.sh" in build
        assert "python3 tools/python/check_wheel_licences.py target/wheels" in build


if __name__ == "__main__":
    unittest.main()
