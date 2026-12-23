"""Skip an existing Maven Central version; fail closed on network/server errors."""

import os
import tomllib
import urllib.error
import urllib.request
from pathlib import Path

version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
url = (
    "https://repo.maven.apache.org/maven2/com/ricemath/ricemath-pauli/"
    f"{version}/ricemath-pauli-{version}.pom"
)
try:
    urllib.request.urlopen(url, timeout=30).close()  # noqa: S310 - https literal
    exists = True
except urllib.error.HTTPError as error:
    if error.code != 404:
        raise
    exists = False
with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as output:
    output.write(f"exists={str(exists).lower()}\n")
print(
    f"Maven Central: {version} already published; skipping"
    if exists
    else f"Maven Central: {version} is new"
)
