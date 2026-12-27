//! Linux only: the shared library has the SONAME `libricemath_pauli_capi.so`, and a program
//! linked with the full path of the file records only that short name (no build folder).
#![cfg(target_os = "linux")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_pauli_capi.so";

fn shared_library() -> PathBuf {
    let target = std::env::var("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| Path::new(env!("CARGO_MANIFEST_DIR")).join("../target"));
    for profile in ["release", "debug"] {
        let path = target.join(profile).join(SHORT);
        if path.is_file() {
            return path;
        }
    }
    panic!("build the library first: cargo build -p ricemath-pauli-capi");
}

fn readelf_dynamic(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .unwrap_or_else(|e| panic!("readelf did not run: {e}"));
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn needed_names(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split("Shared library: [").nth(1))
        .filter_map(|rest| rest.split(']').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn soname_is_short_name() {
    let lib = shared_library();
    let dynamic = readelf_dynamic(&lib);
    let soname = dynamic
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .and_then(|l| l.split("Library soname: [").nth(1))
        .and_then(|rest| rest.split(']').next())
        .unwrap_or_default();
    assert_eq!(soname, SHORT, "SONAME of {}", lib.display());
}

#[test]
fn linked_program_needs_only_short_name() {
    let lib = shared_library();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-link");
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("cannot create {}: {e}", dir.display()));
    let src = dir.join("main.c");
    // The program takes the address of one function, so the linker keeps the library as NEEDED.
    fs::write(
        &src,
        "#include \"ricemath_pauli.h\"\nint main(void) { void *p = (void *)rm_pauli_write_pauli; return p == 0; }\n",
    )
    .unwrap_or_else(|e| panic!("cannot write source: {e}"));
    let exe = dir.join("main");
    let include = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg("-I")
        .arg(&include)
        .arg(&src)
        .arg(&lib)
        .arg("-lm")
        .arg("-o")
        .arg(&exe)
        .status()
        .unwrap_or_else(|e| panic!("cc did not run: {e}"));
    assert!(status.success(), "linking with the full path failed");
    let needed = needed_names(&readelf_dynamic(&exe));
    assert!(needed.iter().any(|n| n == SHORT), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}
