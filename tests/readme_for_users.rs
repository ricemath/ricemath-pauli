//! README.md is the crate page: it starts with the library and holds no repository work text.

const README: &str = include_str!("../README.md");

#[test]
fn readme_starts_with_the_crate_the_languages_and_a_description() {
    // Given the README, when reading its start, then the name, the Languages line and the plain
    // description come before Install.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-pauli"));
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .is_some_and(|line| line.starts_with("**Languages:** [Rust]("))
    );
    let start = README.split("\n## Install\n").next().unwrap_or_default();
    assert!(
        start
            .contains("This library helps you work with the building blocks of quantum computers.")
    );
}

#[test]
fn readme_has_user_sections_in_order() {
    // Given the README, when scanning headings, then each user section comes in its place.
    let mut rest = README;
    for heading in [
        "\n## Install\n",
        "cargo add ricemath-pauli",
        "\n## Quick start\n",
        "\n## Functions\n",
        "\n## Errors\n",
        "\n## Number types\n",
        "\n## Accuracy\n",
        "\n## Sources\n",
        "\n## Release notes\n",
        "\n## Help\n",
        "<!-- user-page -->",
    ] {
        let found = rest.split_once(heading);
        assert!(found.is_some(), "missing or out of order: {heading}");
        rest = found.map_or("", |(_, tail)| tail);
    }
    assert!(!README.contains("## Other languages"));
}

#[test]
fn readme_has_release_notes_with_dates_and_the_footer() {
    // Given the README, when searching it, then release notes carry dates and the footer is whole.
    let notes = README
        .split_once("\n## Release notes\n")
        .map_or("", |(_, tail)| tail);
    assert!(notes.contains("### Rust 0.1.2 (2026-12-14)"));
    assert!(notes.contains("### Rust 0.1.1 (2026-12-08)"));
    assert!(notes.contains("### Rust 0.1.0 (2026-12-08)"));
    assert!(notes.contains("[justanyone.com](https://justanyone.com)"));
    assert!(notes.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(notes.contains("LICENSE-MIT") && notes.contains("LICENSE-APACHE"));
    assert!(!README.contains("Progress"));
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
        "not yet published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "unwanted text: {text}");
    }
}
