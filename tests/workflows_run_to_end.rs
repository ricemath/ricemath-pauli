//! Reads the release workflows and checks that each job installs what it calls.
//! The unpacked crate file has no `.github/`: then the test prints a message and passes.

use std::path::PathBuf;

fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_name = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_name {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

/// First line index (in the code lines of a job) that matches `pred`.
fn first(job: &str, pred: impl Fn(&str) -> bool) -> Option<usize> {
    job.lines().position(|l| !is_comment(l) && pred(l))
}

fn calls(line: &str, word: &str) -> bool {
    let t = line.trim_start();
    if t.starts_with("- name:") || t.starts_with("name:") {
        return false;
    }
    t.split(|c: char| c.is_whitespace() || c == ';' || c == '(' || c == '&' || c == '|')
        .any(|w| w == word)
}

fn lib_errors(file: &str, text: &str) -> Vec<String> {
    let mut used: Vec<String> = Vec::new();
    let mut defined: Vec<String> = Vec::new();
    for line in text.lines().filter(|l| !is_comment(l)) {
        let b = line.as_bytes();
        let mut i = 0;
        while let Some(p) = line[i..].find("LIB_") {
            let s = i + p;
            let mut e = s + 4;
            while e < b.len()
                && (b[e].is_ascii_uppercase() || b[e].is_ascii_digit() || b[e] == b'_')
            {
                e += 1;
            }
            let name = line[s..e].to_string();
            if line[e..].starts_with(':') && line[..s].trim().is_empty() {
                defined.push(name);
            } else if s > 0 && matches!(b[s - 1], b'$' | b'{' | b' ' | b'.') {
                used.push(name);
            }
            i = e;
        }
    }
    used.iter()
        .filter(|n| !defined.contains(n))
        .map(|n| format!("{file}: {n} is used but not defined"))
        .collect()
}

fn job_errors(file: &str, job: &str, body: &str) -> Vec<String> {
    let mut errs = Vec::new();
    if let Some(c) = first(body, |l| calls(l, "cpanm")) {
        let ok = first(body, |l| l.contains("install -y cpanminus"));
        let env = first(body, |l| {
            l.contains("PERL5LIB=") && l.contains("GITHUB_ENV")
        });
        if !matches!((ok, env), (Some(a), Some(b)) if a < c && b < c) {
            errs.push(format!(
                "{file}: job {job} calls cpanm without an earlier install with PERL5LIB"
            ));
        }
    }
    let py = first(body, |l| {
        !l.contains("pip install") && (calls(l, "pytest") || l.contains("-m pytest"))
    });
    if let Some(c) = py {
        let ok = first(body, |l| l.contains("pip install") && l.contains("pytest"));
        if !matches!(ok, Some(a) if a < c) {
            errs.push(format!(
                "{file}: job {job} calls pytest without an earlier install"
            ));
        }
    }
    let java = first(body, |l| {
        calls(l, "javac") || calls(l, "java") || calls(l, "mvn")
    });
    if let Some(c) = java {
        let ok = first(body, |l| l.contains("actions/setup-java@"));
        if !matches!(ok, Some(a) if a < c) {
            errs.push(format!(
                "{file}: job {job} uses Java without an earlier setup-java step"
            ));
        }
    }
    errs
}

fn check(file: &str, text: &str) -> Vec<String> {
    let mut errs = lib_errors(file, text);
    for (job, body) in jobs(text) {
        errs.extend(job_errors(file, &job, &body));
    }
    errs
}

#[test]
fn undefined_lib_name_and_missing_installs_are_found() {
    let bad = "env:\n  LIB_A: x\njobs:\n  t:\n    steps:\n      - run: echo \"$LIB_B\"\n      - run: cpanm --notest X\n      - run: python -m pytest\n      - run: mvn package\n";
    let e = check("bad.yml", bad).join("\n");
    assert!(e.contains("LIB_B"), "{e}");
    assert!(e.contains("cpanm"), "{e}");
    assert!(e.contains("pytest"), "{e}");
    assert!(e.contains("setup-java"), "{e}");
}

#[test]
fn release_workflows_install_what_they_call() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("no .github/workflows here (unpacked crate file): skipped");
        return;
    }
    let mut errs = Vec::new();
    let mut n = 0;
    for entry in std::fs::read_dir(&dir).expect("read workflows") {
        let p = entry.expect("entry").path();
        if p.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let text = std::fs::read_to_string(&p).expect("read workflow");
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        errs.extend(check(&name, &text));
        n += 1;
    }
    assert!(n > 0, "no workflow file found");
    assert!(errs.is_empty(), "{}", errs.join("\n"));
}
