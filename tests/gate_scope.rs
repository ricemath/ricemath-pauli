//! Runs the self-test of `tools/gate_scope.py`: the review gate must leave out only the steps of the
//! languages that a change does not touch. The check passes with a message when `python3` or the
//! file is not there, because the crate package has no `tools/` folder.

use std::path::Path;
use std::process::Command;

/// The `gate_scope` self-test exits 0 on this repository.
#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools").join("gate_scope.py");
    if !script.is_file() {
        eprintln!("skip: tools/gate_scope.py is not in this package");
        return;
    }
    let python = match Command::new("python3").arg("--version").output() {
        Ok(out) if out.status.success() => "python3",
        _ => {
            eprintln!("skip: python3 is not installed");
            return;
        }
    };
    let out = Command::new(python)
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("run tools/gate_scope.py --self-test");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
