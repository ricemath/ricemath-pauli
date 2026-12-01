"""Check public function rustdoc sections using only the standard library.

Run with ``python3 -I tools/lint/check_fn_docs.py [source-directory]``.
The default is this repository's src directory; an override supports regression tests.
This lexical check covers explicit pub functions, including associated and const functions.
"""

import re
import sys
from pathlib import Path

TOKEN = re.compile(
    r'//[^\n]*|/\*|r(?P<hashes>\#*)".*?"(?P=hashes)|'
    r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'',
    re.DOTALL,
)
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)")
RESULT = re.compile(r"\s*->\s*(?:::)?(?:\w+\s*::\s*)*Result\b")


def code_only(source: str) -> str:
    """Mask comments and literals, preserving offsets and newlines."""
    masked = list(source)
    cursor = 0
    while match := TOKEN.search(source, cursor):
        end = match.end()
        if match.group() == "/*":
            depth = 1
            while depth and (marker := re.search(r"/\*|\*/", source[end:])):
                depth += 1 if marker.group() == "/*" else -1
                end += marker.end()
            if depth:
                end = len(source)
        masked[match.start() : end] = [
            "\n" if c == "\n" else " " for c in source[match.start() : end]
        ]
        cursor = end
    return "".join(masked)


def docs_before(source: str, code: str, start: int) -> str:
    """Read the preceding /// block, skipping intervening item attributes."""
    end = len(source[:start].rstrip())
    while end and code[end - 1] == "]":
        depth = 1
        cursor = end - 1
        while cursor and depth:
            cursor -= 1
            depth += (code[cursor] == "]") - (code[cursor] == "[")
        if cursor == 0 or code[cursor - 1] != "#":
            break
        end = len(source[: cursor - 1].rstrip())
    lines = []
    for line in reversed(source[:end].splitlines()):
        text = line.strip()
        if text.startswith("///") and not text.startswith("////"):
            lines.append(text[3:].strip())
        elif text:
            break
    return "\n".join(reversed(lines))


def headings(docs: str) -> set[str]:
    """Find section headings outside fenced code examples."""
    found = set()
    fence = ""
    for line in docs.splitlines():
        if fence:
            if line.startswith(fence) and not line[len(fence) :].strip():
                fence = ""
        elif match := re.match(r"(`{3,}|~{3,})", line):
            fence = match.group()
        elif line.startswith("# "):
            found.add(line[2:].strip())
    return found


def returns_result(code: str, start: int) -> bool:
    """Check the return type after the function's parameter list."""
    angles = 0
    cursor = start
    while cursor < len(code):
        char = code[cursor]
        if char == "<":
            angles += 1
        elif char == ">" and code[cursor - 1] != "-":
            angles -= 1
        elif char == "(" and angles == 0:
            break
        cursor += 1
    depth = 1
    cursor += 1
    while cursor < len(code) and depth:
        depth += (code[cursor] == "(") - (code[cursor] == ")")
        cursor += 1
    return RESULT.match(code, cursor) is not None


def check(path: Path) -> list[str]:
    """Return file:line diagnostics for missing function sections."""
    source = path.read_text(encoding="utf-8")
    code = code_only(source)
    faults = []
    for match in FUNCTION.finditer(code):
        required = ["Usage", "Examples", "See also"]
        if returns_result(code, match.end()):
            required.append("Errors")
        present = headings(docs_before(source, code, match.start()))
        missing = [f"# {name}" for name in required if name not in present]
        if missing:
            line = source.count("\n", 0, match.start()) + 1
            faults.append(f"{path}:{line}: {match.group(1)}: missing {', '.join(missing)}")
    return faults


def main() -> int:
    """Check all Rust source files recursively and report missing sections."""
    root = Path(sys.argv[1]) if len(sys.argv) == 2 else Path(__file__).resolve().parents[2] / "src"
    paths = sorted(root.rglob("*.rs"))
    if not paths:
        print(f"check_fn_docs: no Rust source files in {root}")
        return 1
    faults = [fault for path in paths for fault in check(path)]
    for fault in faults:
        print(fault)
    if faults:
        return 1
    print(f"check_fn_docs: public function sections complete in {len(paths)} Rust files")
    return 0


if __name__ == "__main__":
    sys.exit(main())

# temporary noqa fault injection
