//! tools/lint.sh: it lints only the languages that the branch changed, exits 1 with the language name
//! on a finding, and fails when a tool is missing. The test uses a temporary git repository with a
//! false linter on its own small PATH, so that it needs no real tool.
//! The script is read at run time. The unpacked crate file has no tools/ folder: then the test passes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run(dir: &Path, path: &str, args: &[&str]) -> Output {
    Command::new("/bin/sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", dir)
        .output()
        .expect("sh runs")
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?}");
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn tool(bin: &Path, name: &str, body: &str) {
    let file = bin.join(name);
    fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
    Command::new("chmod")
        .arg("755")
        .arg(&file)
        .status()
        .unwrap();
}

#[test]
fn lint_script_selects_reports_and_requires_tools() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools").join("lint.sh");
    if !root.join("tools").is_dir() {
        eprintln!("no tools/ folder (unpacked crate): test skipped");
        return;
    }
    let body = fs::read_to_string(&script).expect("tools/lint.sh is present");

    let tmp = std::env::temp_dir().join(format!("lint_script_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let bin = tmp.join("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::create_dir_all(tmp.join("repo/tools")).unwrap();
    let repo = tmp.join("repo");
    fs::write(repo.join("tools/lint.sh"), body).unwrap();
    for folder in ["wasm", "perl"] {
        fs::create_dir_all(repo.join(folder)).unwrap();
        fs::write(repo.join(folder).join("a.js"), "1\n").unwrap();
    }
    // The tools on the small PATH: node is false (it fails) or true; tsc and the Perl tools pass.
    for name in [
        "tsc",
        "perlcritic",
        "podchecker",
        "mktemp",
        "git",
        "grep",
        "sort",
        "cut",
        "sed",
        "dirname",
        "cat",
        "touch",
        "rm",
        "test",
        "echo",
        "printf",
    ] {
        let real = Command::new("/bin/sh")
            .args(["-c", &format!("command -v {name}")])
            .output()
            .unwrap();
        let real = String::from_utf8_lossy(&real.stdout).trim().to_string();
        if name == "tsc" || name == "perlcritic" || name == "podchecker" {
            tool(&bin, name, "exit 0");
        } else if !real.is_empty() && real.starts_with('/') {
            #[cfg(unix)]
            std::os::unix::fs::symlink(&real, bin.join(name)).unwrap();
        }
    }
    tool(&bin, "node", "exit 0");
    let path = bin.to_str().unwrap().to_string();

    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    // The shared branch has the base commit.
    git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);

    // Given a clean branch, no language is named.
    let out = run(&repo, &path, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("lint: "), "{}", text(&out));

    // Given a new file that is not in git, only its language is linted.
    fs::write(repo.join("perl/b.js"), "2\n").unwrap();
    let out = run(&repo, &path, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("lint: perl is done"), "{}", text(&out));
    assert!(!text(&out).contains("wasm"), "{}", text(&out));

    // Given a finding, the script exits 1 and names the language.
    tool(&bin, "perlcritic", "echo finding; exit 1");
    let out = run(&repo, &path, &["perl"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: perl has findings"),
        "{}",
        text(&out)
    );

    // Given a tool that is not installed, the script fails.
    fs::remove_file(bin.join("perlcritic")).unwrap();
    let out = run(&repo, &path, &["perl"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("perlcritic is not installed"),
        "{}",
        text(&out)
    );

    let _ = fs::remove_dir_all(&tmp);
}
