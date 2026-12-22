//! Given/When/Then regression checks for the public-function rustdoc gate.

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const DOCS: &str = "/// # Usage\n/// Call this function.\n/// # Examples\n/// ```\n/// sample();\n/// ```\n/// # See also\n/// Related functions.\n";
static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Source(PathBuf);

impl Source {
    fn new(text: &str) -> Self {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target/fn-docs-tests")
            .join(format!(
                "{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
        fs::create_dir_all(path.join("nested")).unwrap();
        fs::write(path.join("nested/sample.rs"), text).unwrap();
        Self(path)
    }

    fn check(&self) -> Output {
        Command::new("python3")
            .args(["-I", "tools/lint/check_fn_docs.py"])
            .arg(&self.0)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap()
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

/// False, with a SKIP reason on stdout, when the program python3 cannot start.
fn python_available() -> bool {
    if Command::new("python3").arg("-V").output().is_ok() {
        return true;
    }
    println!("SKIP: python3 cannot start");
    false
}

#[test]
fn missing_sections_fail_with_location_and_name() {
    if !python_available() {
        return;
    }
    // Given each required section is absent, when checked, then name it and fail.
    for section in ["Usage", "Examples", "See also", "Errors"] {
        let docs = format!("{DOCS}/// # Errors\n/// On invalid input.\n")
            .replace(&format!("/// # {section}\n"), "");
        let source = Source::new(&format!("{docs}pub fn sample() -> Result<(), E> {{}}\n"));
        let output = source.check();
        assert_eq!(output.status.code(), Some(1));
        let diagnostic = String::from_utf8(output.stdout).unwrap();
        assert!(diagnostic.contains("sample.rs:"), "{diagnostic}");
        assert!(
            diagnostic.contains(&format!("missing # {section}")),
            "{diagnostic}"
        );
    }
    let output = Source::new("pub fn bare() {}\n").check();
    let diagnostic = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(diagnostic.contains("sample.rs:1: bare:"), "{diagnostic}");
}

#[test]
fn documented_functions_pass_and_non_items_are_ignored() {
    if !python_available() {
        return;
    }
    // Given complete docs and non-public lookalikes, when checked, then pass.
    let text = format!(
        "{DOCS}#[must_use]\npub const fn sample() -> usize {{ 1 }}\n\
         {DOCS}/// # Errors\n/// On failure.\n#[cfg(\nfeature = \"std\"\n)]\n\
         pub\nasync fn fallible(\n) -> core::fmt::Result {{ Ok(()) }}\n\
         pub(crate) fn internal() {{}}\nfn private() {{}}\n\
         // pub fn comment() {{}}\n/* outer /* nested */ pub fn block() {{}} */\n\
         const TEXT: &str = r###\"pub fn string() {{}}\"###;\n"
    );
    let output = Source::new(&text).check();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn code_examples_and_previous_items_do_not_supply_sections() {
    if !python_available() {
        return;
    }
    // Given headings in a code fence or previous item, when checked, then fail.
    let text = format!(
        "{DOCS}pub fn first() {{}}\n\
         /// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\n\
         pub fn second() {{}}\n"
    );
    let output = Source::new(&text).check();
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stdout).unwrap();
    assert!(
        diagnostic.contains("second: missing # Usage"),
        "{diagnostic}"
    );
}
