//! Says whether this processor has an x86-64 level. Usage: `cpu <baseline|x86-64-v3|x86-64-v4>`.
//! Exit code 0: the processor has the level. Exit code 3: it has not. Exit code 2: bad argument.

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has(level: &str) -> Option<bool> {
    use std::arch::is_x86_feature_detected as d;
    let v3 = d!("avx")
        && d!("avx2")
        && d!("bmi1")
        && d!("bmi2")
        && d!("f16c")
        && d!("fma")
        && d!("lzcnt")
        && d!("movbe");
    match level {
        "baseline" => Some(true),
        "x86-64-v3" => Some(v3),
        "x86-64-v4" => Some(
            v3 && d!("avx512f")
                && d!("avx512bw")
                && d!("avx512cd")
                && d!("avx512dq")
                && d!("avx512vl"),
        ),
        _ => None,
    }
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has(level: &str) -> Option<bool> {
    // Only the baseline exists outside x86.
    if level == "baseline" {
        Some(true)
    } else {
        Some(false)
    }
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    match has(&level) {
        Some(true) => println!("{level}: yes"),
        Some(false) => {
            println!("{level}: no");
            std::process::exit(3);
        }
        None => {
            eprintln!("unknown level {level}");
            std::process::exit(2);
        }
    }
}
