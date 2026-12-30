//! The lint checker exempts exactly the two boundary members (C ABI and WebAssembly) from
//! the `forbid(unsafe_code)` rule, and the wasm crate has no remaining lint exceptions.

use std::fs;

#[test]
fn checker_exempts_capi_and_wasm_only() {
    let text = fs::read_to_string("tools/lint/check_lints.py").expect("checker is readable");
    assert!(
        text.contains(r#"UNSAFE_MEMBERS = ("capi/Cargo.toml", "wasm/Cargo.toml")"#),
        "the unsafe exemption names exactly capi and wasm"
    );
}

#[test]
fn baseline_has_no_wasm_exceptions() {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "tools/lint/baseline.txt"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert!(out.status.success(), "parts.py --show failed");
    let text = String::from_utf8(out.stdout).expect("baseline is text");
    assert!(
        !text
            .lines()
            .any(|line| line.starts_with("wasm/src/lib.rs "))
    );
}
