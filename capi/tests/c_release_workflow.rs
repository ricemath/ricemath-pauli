//! Checks the text of `.github/workflows/c-release.yml` and the archive section of the C page.

use std::fs;

fn read(path: &str) -> String {
    let full = format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), path);
    // An unreadable file gives an empty text, and every check then fails.
    fs::read_to_string(&full).unwrap_or_default()
}

fn check_workflow(text: &str) -> Result<(), String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !text.contains(t) {
            return Err(format!("missing trigger {t}"));
        }
    }
    for line in text.lines().filter(|l| l.contains("uses:")) {
        let rest = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = rest.split('@').nth(1).unwrap_or("");
        let sha = sha.split_whitespace().next().unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("unpinned: {line}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "SHA256SUMS.txt",
    ] {
        if !text.contains(t) {
            return Err(format!("missing {t}"));
        }
    }
    let at = text.find("\n  release:").ok_or("no release job")?;
    let cond = text[at..]
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release has no if")?;
    if !cond.contains("github.event_name == 'push'") || cond.contains("workflow_dispatch") {
        return Err("release is not gated on push".into());
    }
    Ok(())
}

#[test]
fn workflow_is_valid() {
    let text = read(".github/workflows/c-release.yml");
    assert_eq!(check_workflow(&text), Ok(()));
}

#[test]
fn workflow_check_fails_without_push_gate() {
    let text =
        read(".github/workflows/c-release.yml").replace("github.event_name == 'push' && ", "");
    assert!(check_workflow(&text).is_err());
}

#[test]
fn workflow_check_fails_on_unpinned_action() {
    let text = read(".github/workflows/c-release.yml").replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
    );
    assert!(check_workflow(&text).is_err());
}

#[test]
fn docs_have_prebuilt_section() {
    let doc = read("docs/c-api.md");
    for t in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-pauli/releases",
        "ricemath-pauli-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(doc.contains(t), "missing {t}");
    }
}

#[test]
fn matrix_has_ten_entries_with_levels() {
    let text = read(".github/workflows/c-release.yml");
    let build = &text[..text.find("\n  release:").unwrap_or(text.len())];
    let entries: Vec<String> = build
        .split("\n          - ")
        .skip(1)
        .map(|e| format!("{e}\n"))
        .collect();
    assert_eq!(entries.len(), 10);
    let count = |t: &str, l: &str| {
        entries
            .iter()
            .filter(|e| {
                e.contains(&format!("target: {t}\n")) && e.contains(&format!("level: {l}\n"))
            })
            .count()
    };
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "aarch64-pc-windows-msvc",
    ] {
        assert_eq!(count(t, "baseline"), 1, "{t}");
    }
    for t in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for l in ["x86-64-v3", "x86-64-v4"] {
            assert_eq!(count(t, l), 1, "{t} {l}");
        }
    }
    assert!(build.contains("os: windows-11-arm"));
    assert!(build.contains("-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!build.contains("target-cpu=native"));
    assert!(build.contains("-arch=$arch -host_arch=$arch"));
    assert!(build.contains("VC.Tools.ARM64"));
    assert!(build.contains("built and not run"));
    assert!(build.contains("test_replay.py"));
    assert!(text.contains("-eq 10"));
    assert!(!text.contains("-eq 5"));
}

#[test]
fn docs_have_archive_table_with_normal_first() {
    let doc = read("docs/c-api.md");
    let table = doc.find("| Archive |").expect("table");
    let normal = doc[table..]
        .find("`ricemath-pauli-capi-<version>-<target>`")
        .expect("normal row");
    let v3 = doc[table..].find("-x86-64-v3").expect("v3 row");
    assert!(normal < v3);
    assert!(doc.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}
