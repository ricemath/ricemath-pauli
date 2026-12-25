//! Coverage of the C header by the Excel XLL (`excel-xll/`) and COBOL (`cobol/`) folders.
//! Each function of `capi/include/ricemath_pauli.h` must be in each folder, or be in a short list of
//! exceptions that gives a reason. The test reads the files in place and changes nothing.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Names `x` of the declarations `... rm_pauli_x(` in the header (without the prefix).
fn header_names(header: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in header
        .lines()
        .filter(|l| !l.trim_start().starts_with("typedef") && !l.trim_start().starts_with('#'))
    {
        let mut rest = line;
        while let Some(at) = rest.find("rm_pauli_") {
            let tail = &rest[at + 9..];
            let end = tail.find(|c: char| !is_ident(c)).unwrap_or(tail.len());
            if tail[end..].starts_with('(') && end > 0 {
                names.insert(tail[..end].to_string());
            }
            rest = &tail[end..];
        }
    }
    names
}

/// Names that the XLL registers: the first argument of each `UDF(` line.
fn udf_names(list: &str) -> BTreeSet<String> {
    list.lines()
        .filter_map(|l| l.strip_prefix("UDF("))
        .filter_map(|l| l.split(',').next())
        .map(|n| n.trim().to_string())
        .collect()
}

/// Names `x` of each `rm_pauli_x` token in a text (COBOL source and page).
fn token_names(text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut rest = text;
    while let Some(at) = rest.find("rm_pauli_") {
        let tail = &rest[at + 9..];
        let end = tail.find(|c: char| !is_ident(c)).unwrap_or(tail.len());
        names.insert(tail[..end].to_string());
        rest = &tail[end..];
    }
    names
}

/// The functions of `wanted` that are not in `have` and have no exception.
fn missing(
    wanted: &BTreeSet<String>,
    have: &BTreeSet<String>,
    exceptions: &[(&str, &str)],
) -> Vec<String> {
    wanted
        .iter()
        .filter(|n| !have.contains(*n) && !exceptions.iter().any(|(e, _)| e == n))
        .cloned()
        .collect()
}

/// Functions the XLL does not offer, each with its reason.
const XLL_EXCEPTIONS: [(&str, &str); 6] = [
    (
        "version",
        "describes the library; Excel has no use for a version string call",
    ),
    (
        "error_kind",
        "Excel shows the error kind as #NUM! or #VALUE!",
    ),
    (
        "error_kind_name",
        "Excel shows the error kind as #NUM! or #VALUE!",
    ),
    (
        "random_clifford",
        "takes a random source callback; a worksheet function cannot pass one",
    ),
    (
        "random_pauli",
        "takes a random source callback; a worksheet function cannot pass one",
    ),
    (
        "random_pauli_nonidentity",
        "takes a random source callback; a worksheet function cannot pass one",
    ),
];

/// COBOL has no exception: every function is called from a test program or has a page section.
const COBOL_EXCEPTIONS: [(&str, &str); 0] = [];

fn cobol_text() -> String {
    let mut text = read("cobol/README.md");
    for dir in ["cobol/tests", "cobol/example"] {
        let mut files: Vec<_> = fs::read_dir(root().join(dir))
            .expect("cobol folder")
            .flatten()
            .map(|e| e.path())
            .collect();
        files.sort();
        for f in files
            .iter()
            .filter(|f| f.extension().is_some_and(|e| e == "cob"))
        {
            text.push_str(&fs::read_to_string(f).expect("cobol source"));
        }
    }
    text
}

#[test]
fn every_header_function_is_in_the_xll() {
    let wanted = header_names(&read("capi/include/ricemath_pauli.h"));
    assert!(
        wanted.len() > 60,
        "the header parse found {} names",
        wanted.len()
    );
    let missing = missing(
        &wanted,
        &udf_names(&read("excel-xll/src/udf_list.h")),
        &XLL_EXCEPTIONS,
    );
    assert!(
        missing.is_empty(),
        "functions not in excel-xll/src/udf_list.h: {missing:?}"
    );
}

#[test]
fn every_header_function_is_in_cobol() {
    let wanted = header_names(&read("capi/include/ricemath_pauli.h"));
    let missing = missing(&wanted, &token_names(&cobol_text()), &COBOL_EXCEPTIONS);
    assert!(missing.is_empty(), "functions not in cobol/: {missing:?}");
}

#[test]
fn each_exception_has_a_reason_and_is_a_header_function() {
    let wanted = header_names(&read("capi/include/ricemath_pauli.h"));
    let have = udf_names(&read("excel-xll/src/udf_list.h"));
    for (name, reason) in XLL_EXCEPTIONS.iter().chain(COBOL_EXCEPTIONS.iter()) {
        assert!(wanted.contains(*name), "{name} is not in the header");
        assert!(
            reason.len() > 15 && !reason.contains("not written"),
            "{name}: reason"
        );
    }
    for (name, _) in XLL_EXCEPTIONS {
        assert!(
            !have.contains(name),
            "{name} is in the XLL: take it out of the exceptions"
        );
    }
}

/// Given a copy of the folder without one new function, the check fails and names it.
#[test]
fn a_folder_without_a_new_function_fails_and_names_it() {
    let wanted = header_names(&read("capi/include/ricemath_pauli.h"));
    let list = read("excel-xll/src/udf_list.h");
    let cobol = cobol_text();
    for name in [
        "expectation",
        "measure_pauli",
        "measure_z",
        "reset_z",
        "set_letter",
        "stabilizer_canonical_form",
        "states_equal",
        "tableau_identity",
        "tableau_row",
    ] {
        let cut: String = list
            .lines()
            .filter(|l| !l.starts_with(&format!("UDF({name},")))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(
            missing(&wanted, &udf_names(&cut), &XLL_EXCEPTIONS),
            vec![name.to_string()],
            "xll {name}"
        );
    }
    for name in ["expectation", "stabilizer_canonical_form", "states_equal"] {
        let cut = cobol.replace(&format!("rm_pauli_{name}"), "rm_pauli_x");
        assert_eq!(
            missing(&wanted, &token_names(&cut), &COBOL_EXCEPTIONS),
            vec![name.to_string()],
            "cobol {name}"
        );
    }
}
