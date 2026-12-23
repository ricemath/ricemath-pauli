"""Validate the dependency-free Maven coordinates using the standard library."""

import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path


def check() -> None:
    """Fail before packaging if Maven metadata and Cargo disagree."""
    parser = ET.XMLPullParser(("end",))
    parser.feed(Path("java/pom.xml").read_bytes())
    parser.close()
    root = next(el for _, el in parser.read_events() if el.tag.endswith("}project"))
    assert root.tag.endswith("}project"), root.tag
    ns = {"m": "http://maven.apache.org/POM/4.0.0"}

    def value(path: str) -> str:
        node = root.find("/".join("m:" + part for part in path.split("/")), ns)
        assert node is not None, path
        assert node.text, path
        assert node.text.strip(), path
        return node.text.strip()

    assert value("groupId") == "com.ricemath"
    assert value("artifactId") == "ricemath-pauli"
    version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
    assert value("version") == version, "Maven version must match Cargo.toml"
    for field in (
        "name",
        "description",
        "url",
        "developers/developer/name",
        "scm/connection",
        "scm/developerConnection",
        "scm/url",
    ):
        value(field)
    assert value("url") == "https://ricemath.com"
    licenses = {node.text for node in root.findall("m:licenses/m:license/m:name", ns)}
    assert licenses == {"MIT License", "Apache License, Version 2.0"}
    assert len(root.findall("m:licenses/m:license/m:url", ns)) == 2
    assert not root.findall(".//m:dependency", ns), "no Maven dependencies"
    plugins = root.findall("m:build/m:plugins/m:plugin", ns)
    for artifact, goal in (("maven-source-plugin", "jar-no-fork"), ("maven-javadoc-plugin", "jar")):
        assert any(
            p.findtext("m:artifactId", namespaces=ns) == artifact
            and goal in [g.text for g in p.findall(".//m:goal", ns)]
            for p in plugins
        ), artifact
    print("Java Maven metadata: PASS (version " + version + ")")


if __name__ == "__main__":
    check()
