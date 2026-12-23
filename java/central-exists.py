"""Skip an existing Maven Central version; fail closed on network/server errors."""

import http.client
import os
import tomllib
from pathlib import Path

version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
host = "repo.maven.apache.org"
path = f"/maven2/com/ricemath/ricemath-pauli/{version}/ricemath-pauli-{version}.pom"
connection = http.client.HTTPSConnection(host, timeout=30)
try:
    connection.request("HEAD", path)
    status = connection.getresponse().status
finally:
    connection.close()
if status not in (200, 404):
    message = f"Maven Central: unexpected HTTP status {status}"
    raise SystemExit(message)
exists = status == 200
with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as output:
    output.write(f"exists={str(exists).lower()}\n")
print(
    f"Maven Central: {version} already published; skipping"
    if exists
    else f"Maven Central: {version} is new"
)
