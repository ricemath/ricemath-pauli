//! Each function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason. A name in both places is an error.

/// Documented names that the report does not hold, each with the reason. A page does not call
/// these functions checked against reference values.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    ("Pauli::new", "constructor; no reference rows"),
    ("Pauli::identity", "constructor; no reference rows"),
    (
        "zero_state",
        "no reference rows of its own; it only makes the start of each state row; checked by properties in tests/state.rs",
    ),
    ("state_work_len", "size helper; no reference rows"),
    (
        "stabilizer_canonical_form",
        "no reference rows; checked by group membership and properties in tests/state.rs",
    ),
    ("canonical_rows_len", "size helper; no reference rows"),
    (
        "states_equal",
        "checked only by properties in tests/state.rs; no reference rows",
    ),
    ("error_kind", "no reference rows; checked by unit tests"),
    (
        "error_kind_name",
        "no reference rows; checked by unit tests",
    ),
    ("version", "no reference rows; returns the crate version"),
];

fn report_names() -> Vec<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = std::fs::read_to_string(root.join("docs/validation-report.json")).unwrap();
    report
        .lines()
        .filter_map(|l| l.strip_prefix("{\"name\":\""))
        .map(|s| s.split('"').next().unwrap().to_string())
        .collect()
}

fn documented_names() -> Vec<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(root.join("docs/pages/functions.md")).unwrap();
    let mut names = Vec::new();
    for heading in page.lines().filter_map(|l| l.strip_prefix("### ")) {
        let heading = heading.split(" (").next().unwrap();
        names.extend(heading.split(" and ").map(|s| s.trim().to_string()));
    }
    names
}

#[test]
fn every_documented_function_is_in_the_report_or_listed_with_a_reason() {
    let report = report_names();
    let documented = documented_names();
    assert!(documented.len() > 40, "page not read: {documented:?}");
    for name in &documented {
        let listed = NOT_IN_REPORT.iter().find(|(n, _)| n == name);
        match (report.contains(name), listed) {
            (true, None) => {}
            (false, Some((_, reason))) => assert!(!reason.is_empty(), "{name}: empty reason"),
            (false, None) => panic!("{name}: neither in the report nor in NOT_IN_REPORT"),
            (true, Some(_)) => panic!("{name}: in the report and in NOT_IN_REPORT"),
        }
    }
}

#[test]
fn not_in_report_names_are_documented_and_not_duplicated() {
    let documented = documented_names();
    for (i, (name, reason)) in NOT_IN_REPORT.iter().enumerate() {
        assert!(documented.iter().any(|d| d == name), "{name}: no section");
        assert_ne!(*reason, "");
        assert!(
            NOT_IN_REPORT[..i].iter().all(|(n, _)| n != name),
            "{name}: twice"
        );
    }
}

#[test]
fn report_names_are_unique() {
    let mut names = report_names();
    let len = names.len();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), len);
}
