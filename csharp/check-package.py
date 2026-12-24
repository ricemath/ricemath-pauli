"""Check the NuGet package metadata and contents.

Usage: python3 -I check-package.py <nupkg> <version>.
"""
import re
import sys
import zipfile

pkg, version = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(pkg) as z:
    names = z.namelist()
    spec = z.read("RiceMath.Pauli.nuspec").decode()


def field(tag: str) -> str | None:
    """Return the text of the first nuspec element named tag, or None."""
    m = re.search(rf"<{tag}[^>]*>([^<]*)</{tag}>", spec)
    return m.group(1) if m else None


problems = []
if field("id") != "RiceMath.Pauli":
    problems.append("id")
if field("version") != version:
    problems.append("version is not the version of Cargo.toml")
if field("license") != "MIT OR Apache-2.0":
    problems.append("license")
if field("readme") != "README.md":
    problems.append("readme")
if (field("projectUrl") or "").rstrip("/") != "https://ricemath.com":
    problems.append("projectUrl")
if not re.search(r'<repository[^>]*url="https://github.com/ricemath/ricemath-pauli"', spec):
    problems.append("repository")
if "<dependency " in spec:
    problems.append("the package has a dependency")
if "README.md" not in names:
    problems.append("README.md is not in the package")
if not any(n.startswith("lib/net10.0/RiceMath.Pauli") and n.endswith(".xml") for n in names):
    problems.append("XML documentation")
if not any(re.match(r"runtimes/[a-z0-9-]+/native/[^/]+$", n) for n in names):
    problems.append("no C library under runtimes/<rid>/native/")
if problems:
    sys.exit("package check failed: " + "; ".join(problems))
print("package check passed: " + pkg)
