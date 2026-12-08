//! README.md is the crate page: it starts with the library and holds no repository work text.

const README: &str = include_str!("../README.md");

#[test]
fn readme_starts_with_the_crate_and_a_description() {
    // Given the README, when reading its start, then the name and a description come first.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-pauli"));
    assert_eq!(lines.next(), Some(""));
    assert!(lines.next().is_some_and(|line| line.contains("calculates")));
}

#[test]
fn readme_has_user_sections_in_order() {
    // Given the README, when scanning headings, then install, example and citations are ordered.
    let mut rest = README;
    for heading in [
        "\n## Install\n",
        "cargo add ricemath-pauli",
        "\n## Example\n",
        "\n## Citations and licence\n",
    ] {
        let found = rest.split_once(heading);
        assert!(found.is_some(), "missing or out of order: {heading}");
        rest = found.map_or("", |(_, tail)| tail);
    }
    if let Some((before, _)) = README.split_once("\n## Other languages\n") {
        assert!(before.contains("\n## Example\n"));
    }
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when searching it, then no text about the repository work occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "unwanted text: {text}");
    }
}

#[test]
fn readme_has_a_header_status_and_link_per_language() {
    // Given the language section, when read, then each language has a status and its document.
    let section = README
        .split_once("\n## Other languages\n")
        .map_or("", |(_, tail)| tail);
    let section = section.split("\n## ").next().unwrap_or_default();
    let mut parts = section.split("\n### ").skip(1);
    for (name, document) in [
        ("Python", "docs/python.md"),
        ("C", "docs/c-api.md"),
        ("WebAssembly and JavaScript", "docs/wasm.md"),
        ("Go", "docs/go.md"),
        ("Perl", "docs/perl.md"),
        ("Excel (Office add-in)", "docs/excel.md"),
        ("Excel (XLL add-in)", "docs/excel-xll.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
    ] {
        let part = parts.next().unwrap_or_default();
        assert_eq!(part.lines().next(), Some(name));
        assert!(
            part.contains("Status: complete, not yet published.")
                || part.contains("Status: partial."),
            "{name}: no status"
        );
        assert!(part.contains(&format!("]({document})")), "{name}: no link");
    }
    assert_eq!(parts.next(), None);
}
