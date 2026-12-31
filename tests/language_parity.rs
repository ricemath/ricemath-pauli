//! Language gap storage and independent updates, exercised in temporary trees.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Option<Self> {
        let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
        assert!(tool.is_file() || !Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists());
        if !tool.is_file() {
            return None;
        }
        let root = std::env::temp_dir().join(format!("rm_language_{name}_{}", std::process::id()));
        fs::create_dir_all(root.join("tools")).unwrap();
        fs::copy(tool, root.join("tools/check_language_functions.py")).unwrap();
        let tree = Self(root);
        tree.write(
            "capi/include/ricemath_pauli.h",
            "void rm_pauli_alpha(void);\nvoid rm_pauli_beta(void);\nvoid rm_pauli_gamma(void);\n",
        );
        tree.write("go/api.go", "package pauli\n");
        tree.write("java/Api.java", "class Api {}\n");
        Some(tree)
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new("python3")
            .arg("-I")
            .arg(self.0.join("tools/check_language_functions.py"))
            .args(args)
            .output()
            .unwrap()
    }

    fn good(&self, args: &[&str]) {
        let out = self.run(args);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    fn bad(&self, args: &[&str], message: &str) {
        let out = self.run(args);
        assert!(!out.status.success());
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(message),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    fn bytes(&self, name: &str) -> Vec<u8> {
        fs::read(self.0.join(name)).unwrap()
    }

    fn git(&self, args: &[&str]) -> Output {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.0)
            .args([
                "-c",
                "user.name=Kevin J. Rice",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: status {:?}; stdout {}; stderr {}",
            out.status,
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        out
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn per_language_updates_preserve_other_bytes_and_never_add_gaps() {
    let Some(tree) = Tree::new("updates") else {
        return;
    };
    tree.good(&["--write"]);
    let header = "# Functions of the C header that this language does not have yet. Write them; add no line.\n";
    let initial = format!("{header}alpha\nbeta\ngamma\n");
    assert_eq!(tree.bytes("tools/language_gaps/go.txt"), initial.as_bytes());
    assert_eq!(
        tree.bytes("tools/language_gaps/java.txt"),
        initial.as_bytes()
    );
    tree.write(
        "tools/language_gaps/java.txt",
        &format!("{initial}# preserve these bytes\n"),
    );
    let other = tree.bytes("tools/language_gaps/java.txt");
    let modified = fs::metadata(tree.0.join("tools/language_gaps/java.txt"))
        .unwrap()
        .modified()
        .unwrap();
    tree.write("go/api.go", "package pauli\nfunc Alpha() {}\n");
    tree.bad(&[], "go: alpha is there: run --write");
    tree.good(&["--write"]);
    assert_eq!(
        tree.bytes("tools/language_gaps/go.txt"),
        format!("{header}beta\ngamma\n").as_bytes()
    );
    assert_eq!(tree.bytes("tools/language_gaps/java.txt"), other);
    assert_eq!(
        fs::metadata(tree.0.join("tools/language_gaps/java.txt"))
            .unwrap()
            .modified()
            .unwrap(),
        modified
    );
    tree.write("go/api.go", "package pauli\n");
    tree.bad(&["--write"], "go: alpha is absent");
    assert_eq!(
        tree.bytes("tools/language_gaps/go.txt"),
        format!("{header}beta\ngamma\n").as_bytes()
    );
    tree.write(
        "go/api.go",
        "package pauli\nfunc Alpha() {}\nfunc Beta() {}\nfunc Gamma() {}\n",
    );
    tree.good(&["--write"]);
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    tree.write("go/api.go", "package pauli\n");
    tree.bad(&["--write"], "go: alpha is absent");
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    assert_eq!(tree.bytes("tools/language_gaps/java.txt"), other);
}

#[test]
fn invalid_names_and_legacy_file_are_errors_in_check_and_write_modes() {
    let Some(tree) = Tree::new("invalid") else {
        return;
    };
    tree.good(&["--write"]);
    for name in ["unknown.txt", "go.csv"] {
        let path = format!("tools/language_gaps/{name}");
        tree.write(&path, "alpha\n");
        tree.bad(&[], name);
        tree.bad(&["--write"], name);
        fs::remove_file(tree.0.join(path)).unwrap();
    }
    tree.write("tools/language_gaps.txt", "alpha: go java\n");
    for args in [&[][..], &["--write"][..]] {
        tree.bad(args, "git rm tools/language_gaps.txt");
        tree.bad(args, "python3 -I tools/check_language_functions.py --write");
    }
}

#[test]
fn exception_and_absence_checks_remain_strict() {
    let Some(tree) = Tree::new("checks") else {
        return;
    };
    tree.good(&["--write"]);
    tree.write("docs/language-coverage.md", "| go | alpha | later |\n");
    tree.bad(&[], "go: alpha: this is no reason: later");
    tree.write(
        "docs/language-coverage.md",
        "| go | alpha | No matching representation |\n",
    );
    tree.bad(&[], "go: alpha is there: run --write");
    tree.good(&["--write"]);
    tree.write("go/api.go", "package pauli\nfunc Alpha() {}\n");
    tree.bad(&[], "go: alpha: the exception is not necessary");
    tree.write("docs/language-coverage.md", "");
    tree.good(&[]);
    tree.write("tools/language_gaps/java.txt", "beta\ngamma\n");
    tree.bad(&[], "java: alpha is absent");
    tree.bad(&["--write"], "java: alpha is absent");
}

#[test]
fn two_languages_removing_the_same_function_merge_without_conflict() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let Some(tree) = Tree::new("merge") else {
        return;
    };
    tree.good(&["--write"]);
    tree.git(&["init", "-q"]);
    tree.git(&["add", "."]);
    tree.git(&["commit", "-qm", "initial gap lists"]);
    tree.git(&["checkout", "-qb", "first"]);
    tree.write("go/api.go", "package pauli\nfunc Alpha() {}\n");
    tree.good(&["--write"]);
    tree.git(&["add", "."]);
    tree.git(&["commit", "-qm", "complete Go function"]);
    tree.git(&["checkout", "-qb", "second", "HEAD~1"]);
    tree.write("java/Api.java", "class Api { void alpha() {} }\n");
    tree.good(&["--write"]);
    tree.git(&["add", "."]);
    tree.git(&["commit", "-qm", "complete Java function"]);
    tree.git(&["merge", "--no-edit", "first"]);
    tree.good(&[]);
    for name in ["go", "java"] {
        let text =
            String::from_utf8(tree.bytes(&format!("tools/language_gaps/{name}.txt"))).unwrap();
        assert!(!text.lines().any(|line| line == "alpha"));
        assert!(text.lines().any(|line| line == "beta"));
    }
}
