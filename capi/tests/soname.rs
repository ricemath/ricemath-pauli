//! Linux only: the shared library has the SONAME `libricemath_pauli_capi.so`, and a program
//! linked with the full path of the file records only that short name (no build folder).
#![cfg(target_os = "linux")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_pauli_capi.so";

fn shared_library() -> Result<PathBuf, String> {
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../target"),
    };
    let mut candidates = Vec::new();
    let target_triple = std::env::var("TARGET").ok();
    for profile in ["release", "debug"] {
        candidates.push(target.join(profile).join(SHORT));
        if let Some(triple) = &target_triple {
            candidates.push(target.join(triple).join(profile).join(SHORT));
        }
    }
    // Cargo places cross-target test executables under target/<triple>/<profile>/deps.
    // Resolve that profile directory from the running test instead of relying on TARGET,
    // which Cargo does not guarantee in the test process environment.
    if let Ok(exe) = std::env::current_exe() {
        if let Some(profile_dir) = exe.parent().and_then(Path::parent) {
            candidates.push(profile_dir.join(SHORT));
        }
    }
    candidates.push(PathBuf::from("release").join(SHORT));
    candidates
        .into_iter()
        .find(|path| path.is_file())
        .ok_or_else(|| "build the library first: cargo build -p ricemath-pauli-capi".to_owned())
}

fn missing_library_is_expected() -> bool {
    cfg!(target_env = "musl") || std::env::var_os("PAULI_EMULATED_TARGET").is_some()
}

fn require_shared_library() -> Result<Option<PathBuf>, String> {
    match shared_library() {
        Ok(path) => Ok(Some(path)),
        Err(error) if missing_library_is_expected() => {
            std::io::Write::write_all(
                &mut std::io::stdout().lock(),
                format!("soname test skipped: shared library is unavailable ({error})\n")
                    .as_bytes(),
            )
            .map_err(|e| e.to_string())?;
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

fn readelf_dynamic(path: &Path) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|e| format!("readelf did not run: {e}"))?;
    if !out.status.success() {
        return Err(format!("readelf failed on {}", path.display()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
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
fn soname_is_short_name() -> Result<(), String> {
    let Some(lib) = require_shared_library()? else {
        return Ok(());
    };
    let dynamic = readelf_dynamic(&lib)?;
    let soname = dynamic
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .and_then(|l| l.split("Library soname: [").nth(1))
        .and_then(|rest| rest.split(']').next())
        .unwrap_or_default();
    if soname != SHORT {
        return Err(format!("SONAME of {} is {soname:?}", lib.display()));
    }
    Ok(())
}

#[test]
fn linked_program_needs_only_short_name() -> Result<(), String> {
    let Some(lib) = require_shared_library()? else {
        return Ok(());
    };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-link");
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let src = dir.join("main.c");
    // The program takes the address of one function, so the linker keeps the library as NEEDED.
    fs::write(
        &src,
        "#include \"ricemath_pauli.h\"\nint main(void) { void *p = (void *)rm_pauli_write_pauli; return p == 0; }\n",
    )
    .map_err(|e| format!("cannot write source: {e}"))?;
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
        .map_err(|e| format!("cc did not run: {e}"))?;
    if !status.success() {
        return Err("linking with the full path failed".to_owned());
    }
    let needed = needed_names(&readelf_dynamic(&exe)?);
    if !needed.iter().any(|n| n == SHORT) {
        return Err(format!("NEEDED is {needed:?}"));
    }
    if needed.iter().any(|n| n.contains('/')) {
        return Err(format!("NEEDED has a path: {needed:?}"));
    }
    Ok(())
}
