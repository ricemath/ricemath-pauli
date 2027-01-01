# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits or tables.
"""Reject rounded decimal text in the Rust files of tools/exact_scope.txt."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

NUMBER = re.compile(
    r"0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[A-Za-z][A-Za-z0-9_]*)?"
    r"|[0-9][0-9_]*(?:\.(?:[0-9][0-9_]*|(?![.\w])))?"
    r"(?:[eE][+-]?[0-9_]+)?(?:[A-Za-z][A-Za-z0-9_]*)?"
)
OTHER = re.compile(
    r"(?P<comment>//[^\n]*)"
    r'|(?P<string>(?:b|c)?"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<char>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')"
    r"|(?P<identifier>(?:r#)?[^\W\d]\w*)"
    r"|(?P<range>\.\.(?:=)?)|(?P<space>\s+)|(?P<other>[\s\S])"
)
RAW = re.compile(r'(?:br|cr|r)(?P<hashes>\#*)"')
TEST_LINE = re.compile(r"#\[cfg\(test\)\][ \t]*(?:\r?\n|$)")
FLOAT_SUFFIX = re.compile(r"_?f(?:32|64)$")
MARK = re.compile(r"^(cited|exact-ok)(-begin)?:\s*(.*)$")
Token = tuple[str, str, int]


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    position = start + 2
    while position < len(text) and depth:
        pair = text[position : position + 2]
        if pair == "/*":
            depth += 1
            position += 2
        elif pair == "*/":
            depth -= 1
            position += 2
        else:
            position += 1
    return position


def skipped_end(text: str, start: int) -> int | None:
    """Find an entire block comment or raw string beginning at this offset."""
    if text.startswith("/*", start):
        return block_end(text, start)
    match = RAW.match(text, start)
    if match:
        close = '"' + match["hashes"]
        end = text.find(close, match.end())
        return len(text) if end < 0 else end + len(close)
    return None


def test_boundary(text: str, position: int) -> bool:
    """Recognize a standalone test attribute only while scanning code."""
    start = text.rfind("\n", 0, position) + 1
    return not text[start:position].strip() and TEST_LINE.match(text, position) is not None


def next_token(text: str, position: int, previous: str) -> tuple[str, int]:
    """Read a number or another token without treating tuple fields as floats."""
    if text[position].isascii() and text[position].isdigit():
        pattern = re.compile(r"[0-9][0-9_]*") if previous == "." else NUMBER
        match = pattern.match(text, position)
        assert match is not None
        return "number", match.end()
    match = OTHER.match(text, position)
    assert match is not None
    assert match.lastgroup is not None
    return match.lastgroup, match.end()


def tokens(text: str) -> Iterator[Token]:
    """Yield Rust tokens with source lines, omitting literal contents and blocks."""
    position, line = 0, 1
    previous = ""
    while position < len(text):
        if text[position] == "#" and test_boundary(text, position):
            break
        end = skipped_end(text, position)
        if end is None:
            kind, end = next_token(text, position, previous)
            value = text[position:end]
            if kind not in {"space", "string", "char"}:
                yield kind, value, line
            if kind not in {"space", "comment"}:
                previous = value
        elif not text.startswith("/*", position):
            previous = '"'
        line += text.count("\n", position, end)
        position = end


def is_exact(literal: str) -> bool:
    """Test the decimal value as a rational, without binary float conversion."""
    if literal.startswith(("0x", "0o", "0b")):
        return True
    if re.fullmatch(r"[0-9][0-9_]*(?:[iu](?:8|16|32|64|128|size))?", literal):
        return True
    value = FLOAT_SUFFIX.sub("", literal)
    if value == literal and not any(character in literal for character in ".eE"):
        return True
    denominator = Fraction(value.replace("_", "")).denominator
    return denominator & (denominator - 1) == 0


def comment_mark(comment: str) -> tuple[str, str]:
    """Return a mark at the start of a line comment and its explanation."""
    body = comment[2:].strip()
    if body in {"cited-end", "exact-ok-end"}:
        return body, ""
    match = MARK.fullmatch(body)
    if match:
        return match[1] + (match[2] or ""), match[3].strip()
    return "", ""


def marked_lines(stream: list[Token], name: str) -> tuple[set[int], list[str]]:
    """Collect line and region exemptions and reject explanations with no text."""
    allowed: set[int] = set()
    errors: list[str] = []
    active: set[str] = set()
    for kind, value, line in stream:
        if active:
            allowed.add(line)
        if kind != "comment":
            continue
        mark, reason = comment_mark(value)
        if mark.endswith("-end"):
            active.discard(mark.removesuffix("-end"))
        elif mark:
            if not reason:
                errors.append(f"{name}:{line}: mark {mark}: requires text")
            else:
                allowed.add(line)
                if mark.endswith("-begin"):
                    active.add(mark.removesuffix("-begin"))
    return allowed, errors


def check_text(text: str, name: str) -> list[str]:
    """Return diagnostics for unmarked inexact decimals in Rust text."""
    stream = list(tokens(text))
    allowed, errors = marked_lines(stream, name)
    errors.extend(
        f"{name}:{line}: literal {value} is not exact; use a fraction or mark"
        for kind, value, line in stream
        if kind == "number" and line not in allowed and not is_exact(value)
    )
    return errors


def passing_cases() -> tuple[str, ...]:
    """List the required accepted forms and scanner edge cases."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "3usize; 2isize; 0xFE_u64; 0o7u32; 0b1_u8; 4_u128",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.2 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'a'; '\\''; '\\u{41}'; b'0'; br##\"0.1\"##; c\"0.1\"",
        '"multi\n0.1\n#[cfg(test)]\n"; 0.5',
        "pair . 0 + pair.1 /* comment */ .0; 1..=2; 1.; 1e+3; 2_f64",
        "// exact-ok-begin: formula pi\n0.3\n0.1\n// exact-ok-end",
        "/* #[cfg(test)] */ 0.5\n  #[cfg(test)]\n0.1",
        'r#"text"\n// cited:\n0.1"#; 0.5',
    )


def failing_cases() -> tuple[str, ...]:
    """List the required rejected forms and attempts to hide code decimals."""
    return (
        "0.3333333333333333", "0.1_f64", "0.1f32", "1e-7", "2.5e-3",
        "3.1_41", "1_000.1", "1.1e0",
        "0.1; // cited:", "0.1; // exact-ok:", "// cited-begin:",
        "// cited-begin: source\n0.2\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: formula pi\n0.3\n// exact-ok-end\n0.1",
        '"0.2"; 0.1', 'r#"0.2"#; 0.1', "/* 0.2 /* 0.3 */ */ 0.1",
        "fn f<'a>(x: &'a f64) { let y = 0.1; }",
        "'a'; 0.1", "1..0.1", "0.1..2", "thing0.1 + 0.2",
        'r#"\n#[cfg(test)]\n"#; 0.1',
        "/*\n#[cfg(test)]\n*/ 0.1",
        "/* // cited: source */ 0.1", '"// cited: source"; 0.1',
    )


def self_test() -> None:
    """Check all required forms and the exact file, line, and literal diagnostic."""
    for text in passing_cases():
        assert not check_text(text, "case.rs"), text
    for text in failing_cases():
        assert check_text(text, "case.rs"), text
    failures = check_text("fn f() {\n    let x = 0.3333333333333333;\n}\n", "case.rs")
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert failures == [expected], (failures, expected)
    assert not check_text("fn f() {\n    let x = 1.0 / 3.0;\n}\n", "case.rs")
    assert check_text("// cited-begin:", "case.rs") == [
        "case.rs:1: mark cited-begin: requires text"
    ]
    print("check_exact_numbers self-test: ok")


def check_scope() -> list[str]:
    """Check each file named in the scope, rejecting missing files."""
    errors: list[str] = []
    scope = Path("tools/exact_scope.txt").read_text(encoding="utf-8")
    for name in scope.splitlines():
        if not name.strip():
            continue
        path = Path(name)
        if not path.is_file():
            errors.append(f"{name}: scope path is not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the in-memory self-test or check the repository-relative scope."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        print("usage: python3 -I tools/check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    try:
        errors = check_scope()
    except (OSError, UnicodeError) as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
