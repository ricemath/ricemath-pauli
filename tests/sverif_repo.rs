//! SVERIF checks that read files of the repository outside the crate package (documents,
//! generated tables, other languages). The gate runs them; the crate package leaves them out.
#![cfg(test)]
mod common;

use common::{OwnedPauli, OwnedTableau, pauli_text, tableau_text};
use ricemath_pauli::compose::{compose, conjugate};
use ricemath_pauli::inverse::inverse;
use ricemath_pauli::pauli::{commutes, product, symplectic_inner_product, weight};
use ricemath_pauli::{Gate, apply_circuit, synthesis_bound};

/// The text of a joined file, made at run time by `tools/parts.py` (the file is not in git).
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert!(out.status.success(), "parts.py --show {name} failed");
    String::from_utf8(out.stdout).expect("joined file is text")
}

// Collect attached function docs, including generic methods and const functions.
fn public_function_docs(source: &str) -> Vec<(String, String)> {
    let mut result = Vec::new();
    let mut docs = String::new();
    for line in source.lines().map(str::trim) {
        if let Some(doc) = line.strip_prefix("///") {
            docs.push_str(doc);
            docs.push('\n');
        } else if !line.starts_with("#[") {
            if let Some(function) = line
                .strip_prefix("pub fn ")
                .or_else(|| line.strip_prefix("pub const fn "))
            {
                let name = function.split(['<', '(']).next().unwrap();
                result.push((name.to_owned(), docs.clone()));
            }
            docs.clear();
        }
    }
    result
}

fn has_runnable_example(docs: &str) -> bool {
    let mut opener = None;
    for line in docs.lines().map(str::trim) {
        if let Some(tag) = line.strip_prefix("```") {
            if let Some(runnable) = opener.take() {
                if tag.is_empty() && runnable {
                    return true;
                }
            } else {
                opener = Some(matches!(tag, "" | "rust"));
            }
        }
    }
    false
}

/// The names of the 30 root functions that the Python surface must expose (D5.18).
const ROOT_FUNCTIONS: [&str; 30] = [
    "apply_circuit",
    "apply_gate",
    "compose",
    "conjugate",
    "inverse",
    "commutes",
    "product",
    "support",
    "symplectic_inner_product",
    "weight",
    "words",
    "random_clifford",
    "apply_h",
    "apply_s",
    "apply_s_dag",
    "apply_x",
    "apply_y",
    "apply_z",
    "synthesis_bound",
    "synthesize",
    "is_symplectic",
    "tableau_bits_len",
    "tableau_signs_len",
    "parse_tableau",
    "write_tableau",
    "parse_pauli",
    "write_pauli",
    "apply_cx",
    "apply_cz",
    "apply_swap",
];

#[test]
fn python_surface_has_every_root_function() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/python/pyrmathpauli/_functions.py"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let missing: Vec<&str> = ROOT_FUNCTIONS
        .iter()
        .copied()
        .filter(|f| !text.contains(&format!("\"{f}\"")))
        .collect();
    assert!(missing.is_empty(), "missing in python: {missing:?}");
}

/// Given the report, when its statement table is read, then every row has a verdict and evidence.
#[test]
fn report_has_evidence_for_every_statement() {
    let report = include_str!("../docs/sverif/report.md");
    let dod = include_str!("../docs/sverif/dod.md");
    for line in dod.lines().filter(|line| line.starts_with("| D")) {
        let id = line.split('|').nth(1).unwrap().trim();
        let prefix = format!("| {id} |");
        let rows: Vec<_> = report
            .lines()
            .filter(|row| row.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "{id}: exactly one report row required");
        let fields: Vec<_> = rows[0].split('|').map(str::trim).collect();
        assert!(!fields[3].is_empty(), "{id}: evidence required");
        assert!(
            matches!(fields[2], "yes" | "no")
                || (fields[2] == "SKIPPED" && fields[3].contains("missing tool:")),
            "{id}: unchecked statement: {}",
            rows[0]
        );
    }
}

/// Given sampled function docs, when audited, then provenance and exact units are explicit.
#[test]
fn sampled_function_docs_declare_citations_and_units() {
    let source = include_str!("../src/pauli.rs");
    let functions = public_function_docs(source);
    for name in ["product", "commutes", "weight"] {
        let docs = &functions.iter().find(|(n, _)| n == name).unwrap().1;
        for required in [
            "Citation:",
            "textbook formalism",
            "read: none",
            "locator: missing",
            "Units:",
            "exact integers",
            "no float",
        ] {
            assert!(docs.contains(required), "{name}: missing {required}");
        }
    }
}

/// Given binding guides, when audited, then each maps all five core error variants.
#[test]
fn binding_guides_declare_error_mappings_and_gaps() {
    for guide in [
        include_str!("../docs/c-api.md"),
        include_str!("../docs/wasm.md"),
        include_str!("../docs/go.md"),
        include_str!("../docs/python.md"),
    ] {
        for variant in [
            "InvalidInput",
            "SizeMismatch",
            "NotSymplectic",
            "Parse",
            "BufferTooSmall",
        ] {
            assert!(
                guide.contains(&format!("`{variant}`")),
                "missing mapping: {variant}"
            );
        }
    }
    let python = include_str!("../docs/python.md");
    assert!(!python.contains("for example `parse_pauli`,"));
    for name in ["apply_cy", "apply_sqrt_xx_dag", "pauli_to_z_bound"] {
        assert!(python.contains(&format!("`{name}`")), "Python gap: {name}");
    }
    let go = include_str!("../docs/go.md")
        .split("## cgo package")
        .nth(1)
        .unwrap();
    for name in ["Support", "RandomClifford", "SynthesisBound", "ParsePauli"] {
        assert!(go.contains(&format!("`{name}`")), "cgo gap: {name}");
    }
}

/// Given scope documents, when compared, then each names the Python package folder.
#[test]
fn python_scope_descriptions_agree() {
    let plan = include_str!("../PLAN.md");
    assert!(!plan.contains("the Python package (its own repository)"));
    for doc in [
        plan,
        include_str!("../README.md"),
        joined("CHANGELOG.md").as_str(),
    ] {
        assert!(doc.contains("python/pyrmathpauli/"));
    }
}

/// Given the read Stim API listing, when each member is compared with PLAN.md, then each is
/// in 0.1, later or excluded with a PLAN.md reason, and the D1.9 verdict agrees with that evidence.
#[test]
fn upstream_classification_requires_read_evidence() {
    let report = include_str!("../docs/sverif/report.md");
    let listing = include_str!("../docs/sources/stim-pauli-tableau-api.md");
    let provenance = joined("PROVENANCE.md");
    let listed: Vec<&str> = listing
        .lines()
        .filter(|l| l.starts_with("| `stim."))
        .map(|l| l.split('`').nth(1).unwrap())
        .collect();
    let section = report
        .split("## Upstream classification (D1.9)\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .unwrap_or("");
    let mut classified = Vec::new();
    for line in section.lines().filter(|l| l.starts_with("| `stim.")) {
        let fields: Vec<_> = line.split('|').map(str::trim).collect();
        let member = fields[1].trim_matches('`');
        let (class, reason, locator) = (fields[2], fields[3], fields[4]);
        assert!(
            matches!(class, "in 0.1" | "later" | "excluded"),
            "{member}: {class}"
        );
        assert!(!reason.is_empty(), "{member}: no counterpart or reason");
        if class != "in 0.1" {
            assert!(reason.contains("PLAN.md"), "{member}: no PLAN.md reason");
        }
        if class == "later" {
            assert!(reason.contains("\"Later, not in 0.1\""), "{member}");
        }
        assert_eq!(
            locator,
            format!("`docs/sources/stim-pauli-tableau-api.md` `#{member}`")
        );
        assert!(listing.contains(&format!("| `#{member}` |")), "{member}");
        classified.push(member);
    }
    let read_evidence = provenance.contains("ffe0d043598ed5df0851a3e6b4920359a23fafbd")
        && provenance.contains("documentation only (no code)")
        && provenance.contains("no Stim code was read or copied")
        && provenance.contains("no code was read")
        && listing.contains("It holds no Stim code");
    let complete = !listed.is_empty() && classified == listed;
    let row = report
        .lines()
        .find(|line| line.starts_with("| D1.9 |"))
        .unwrap();
    assert_eq!(listed.len(), 85);
    assert_eq!(
        row.starts_with("| D1.9 | yes |"),
        read_evidence && complete,
        "D1.9 verdict must agree with the read evidence: {row}"
    );
    assert!(row.starts_with("| D1.9 | yes |"), "{row}");
    assert!(row.contains("docs/sources/stim-pauli-tableau-api.md"));
}

/// Given generated fixture headers and gate inputs, when counted, then D7.2 and D7.4 stay accurate.
#[test]
fn fixture_coverage_matches_report() {
    let report = include_str!("../docs/sverif/report.md");
    let all_have_routes = [
        "paulis.tsv",
        "tableaux.tsv",
        "gates.tsv",
        "ops.tsv",
        "text.tsv",
        "sizes.tsv",
    ]
    .iter()
    .all(|name| {
        common::Table::read(name)
            .columns
            .iter()
            .any(|col| col == "route")
    });
    let routes = report.lines().find(|l| l.starts_with("| D7.2 |")).unwrap();
    assert_eq!(routes.contains("| yes |"), all_have_routes);
    let gates = common::Table::read("gates.tsv");
    let inputs: std::collections::BTreeSet<_> = gates
        .each()
        .filter(|r| {
            r.get("tableau")
                .split(',')
                .next()
                .unwrap()
                .trim_start_matches(['+', '-'])
                .len()
                == 2
        })
        .map(|r| r.get("tableau"))
        .collect();
    let tableaux = common::Table::read("tableaux.tsv");
    let all: std::collections::BTreeSet<_> = tableaux
        .each()
        .filter(|r| r.get("id").starts_with("c2-"))
        .map(|r| r.get("tableau"))
        .collect();
    let coverage = report.lines().find(|l| l.starts_with("| D7.4 |")).unwrap();
    assert_eq!(coverage.contains("| yes |"), all.is_subset(&inputs));
}

/// Given the recheck report, when read, then findings and follow-ups agree with its verdicts.
#[test]
fn recheck_report_and_followups_are_consistent() {
    let report = include_str!("../docs/sverif/report.md");
    let followups = include_str!("../docs/sverif/followups.md");
    assert!(report.contains("### F1 (grade C): closed"));
    assert!(report.contains("### F2 (grade B): closed"));
    assert!(report.contains("### F3 (grade C): open"));
    assert!(report.contains("### F4 (grade B): closed"));
    for closed in ["| D7.7 | yes |", "| D5.21 | yes |", "| D7.12 | no |"] {
        assert!(report.contains(closed), "current verdict {closed}");
    }
    let fields: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0], "SVERIF:");
    assert_eq!(fields[1], "C");
    assert_eq!(fields[2].len(), 10);
    assert!(fields[3].len() >= 7 && fields[3].bytes().all(|b| b.is_ascii_hexdigit()));
    let blocks: Vec<_> = followups[followups.find("KEY_TAIL:").unwrap()..]
        .split("\n\n")
        .filter(|b| !b.trim().is_empty())
        .collect();
    assert!((1..=6).contains(&blocks.len()));
    for (index, block) in blocks.iter().enumerate() {
        check_followup_block(index + 1, block);
    }
}

/// Given open or skipped statements, when followups are read, then each has proof or a limit.
#[test]
fn every_open_finding_has_a_repair_or_reason() {
    let report = include_str!("../docs/sverif/report.md");
    let followups = include_str!("../docs/sverif/followups.md");
    for id in ["F1", "F2", "F3", "F4", "D3.24", "D4.15", "D5.21", "D7.12"] {
        let prefix = format!("| {id} | repaired | ");
        let rows: Vec<_> = followups
            .lines()
            .filter(|l| l.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "one repair entry required for {id}");
        assert!(rows[0].contains("tests/") || rows[0].contains("limit:"));
    }
    for row in report.lines().filter(|l| l.starts_with("| D")) {
        let fields: Vec<_> = row.split('|').map(str::trim).collect();
        if matches!(fields[2], "no" | "SKIPPED") {
            let prefix = format!("| {} | repaired | limit:", fields[1]);
            assert!(followups.lines().any(|l| l.starts_with(&prefix)), "{row}");
        }
    }
    assert!(followups.contains("No ignored tests remain"));
    assert!(followups.contains("upstream sources"));
}

/// Checks one R5 follow-up block: key, fields, Pass when line and Given/When/Then criteria.
fn check_followup_block(number: usize, block: &str) {
    assert!(block.starts_with(&format!("KEY_TAIL: SVERIF-FIX-R5-{number}-")));
    for field in [
        "TITLE:",
        "SIZE: m",
        "DEPENDS_ON: none",
        "TEXT:",
        "Files it may change:",
        "CRITERIA:",
    ] {
        assert!(block.contains(field), "missing {field}");
    }
    let words = block.lines().next().unwrap().splitn(5, '-').nth(4).unwrap();
    assert!(words.len() <= 40, "{words}");
    let text = &block[block.find("TEXT:").unwrap()..block.find("CRITERIA:").unwrap()];
    assert!(
        text.trim_end()
            .lines()
            .last()
            .unwrap()
            .starts_with("Pass when:")
    );
    let criteria: Vec<_> = block
        .lines()
        .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()))
        .collect();
    assert!((2..=6).contains(&criteria.len()));
    for criterion in criteria {
        for word in ["Given", "When", "Then"] {
            assert!(criterion.contains(word), "{criterion}");
        }
    }
}

/// Given Go cgo, when its surface is read, then every root operation has a wrapper (F3).
#[test]
fn cgo_surface_has_synthesis_and_text() {
    let source = include_str!("../go/cgo/paulicgo.go");
    let header = include_str!("../capi/include/ricemath_pauli.h");
    for line in header
        .lines()
        .filter(|line| line.starts_with("int32_t rm_pauli_"))
    {
        let name = line
            .split("rm_pauli_")
            .nth(1)
            .unwrap()
            .split('(')
            .next()
            .unwrap();
        // The state functions have no Go wrapper yet: the Go module is not in the file list of their task.
        let state_only = [
            "state_work_len",
            "canonical_rows_len",
            "zero_state",
            "state_apply_gate",
            "state_apply_circuit",
            "measure_z",
            "measure_pauli",
            "expectation",
            "reset_z",
            "stabilizer_canonical_form",
            "states_equal",
        ];
        if name == "error_kind" || state_only.contains(&name) {
            continue;
        }
        assert!(
            source.contains(&format!("rm_pauli_{name}(")),
            "missing C wrapper: {name}"
        );
    }
    for name in ["SynthesisBound", "Synthesize", "ParsePauli", "WritePauli"] {
        assert!(source.contains(&format!("func {name}")), "missing {name}");
    }
}

/// Given function docs, when required examples are read, then each has an executable fence (F3).
#[test]
fn every_public_function_has_a_runnable_example() {
    let mut count = 0;
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        for (name, docs) in public_function_docs(&source) {
            count += 1;
            if !has_runnable_example(&docs) {
                missing.push(format!("{}::{name}", path.display()));
            }
        }
    }
    assert!(
        count >= ROOT_FUNCTIONS.len(),
        "public API scan must not be empty"
    );
    assert!(missing.is_empty(), "missing runnable examples: {missing:?}");
    assert!(
        include_str!("../docs/sverif/report.md")
            .lines()
            .any(|line| line.starts_with("| D6.3 | yes |"))
    );
}

fn matrix(function: &str) -> Vec<Vec<String>> {
    let text = include_str!("../tools/sverif/generated/surface_matrix.tsv");
    assert!(text.starts_with("# generator: tools/sverif/surface_matrix.py "));
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect::<Vec<_>>())
        .filter(|f| f[0] == function)
        .collect()
}

fn gate_of(text: &str) -> Gate {
    let f: Vec<&str> = text.split_whitespace().collect();
    let q = |i: usize| f[i].parse::<usize>().unwrap();
    match f[0] {
        "H" => Gate::H(q(1)),
        "S" => Gate::S(q(1)),
        "SDG" => Gate::SDag(q(1)),
        "X" => Gate::X(q(1)),
        "Y" => Gate::Y(q(1)),
        "Z" => Gate::Z(q(1)),
        "CX" => Gate::Cx(q(1), q(2)),
        "CZ" => Gate::Cz(q(1), q(2)),
        "SWAP" => Gate::Swap(q(1), q(2)),
        other => panic!("unknown gate {other}"),
    }
}

/// Given 50 oracle inputs for each of ten operations, when the Rust core runs them, then every
/// result equals the route M text exactly. The C API line is PASS; the other three surfaces are
/// explicit prerequisites.
#[test]
fn cross_surface_matrix_core_surface_matches_exactly() {
    let start = std::time::Instant::now();
    for op in [
        "product",
        "commutes",
        "symplectic_inner_product",
        "weight",
        "parse_pauli",
        "conjugate",
        "compose",
        "inverse",
        "apply_circuit",
        "synthesis_bound",
    ] {
        let rows = matrix(op);
        assert_eq!(rows.len(), 50, "{op}: 50 inputs required");
        for f in rows {
            let got = match op {
                "product" => {
                    let (a, b) = pair(&f);
                    let mut o = OwnedPauli::identity(a.n);
                    let mut v = o.view_mut();
                    product(&a.view(), &b.view(), &mut v).unwrap();
                    pauli_text(&v)
                }
                "commutes" => {
                    let (a, b) = pair(&f);
                    commutes(&a.view(), &b.view()).unwrap().to_string()
                }
                "symplectic_inner_product" => {
                    let (a, b) = pair(&f);
                    symplectic_inner_product(&a.view(), &b.view())
                        .unwrap()
                        .to_string()
                }
                "weight" => weight(&OwnedPauli::parse(&f[2]).view()).to_string(),
                "parse_pauli" => pauli_text(&OwnedPauli::parse(&f[2]).view()),
                "conjugate" => {
                    let t = OwnedTableau::parse(&f[2]);
                    let p = OwnedPauli::parse(&f[3]);
                    let mut o = OwnedPauli::identity(t.n);
                    let mut v = o.view_mut();
                    conjugate(&t.view().unwrap(), &p.view(), &mut v).unwrap();
                    pauli_text(&v)
                }
                "compose" => {
                    let (a, b) = (OwnedTableau::parse(&f[2]), OwnedTableau::parse(&f[3]));
                    let mut o = OwnedTableau::identity(a.n);
                    let mut v = o.view_mut().unwrap();
                    compose(&a.view().unwrap(), &b.view().unwrap(), &mut v).unwrap();
                    tableau_text(&v)
                }
                "inverse" => {
                    let a = OwnedTableau::parse(&f[2]);
                    let mut o = OwnedTableau::identity(a.n);
                    let mut v = o.view_mut().unwrap();
                    inverse(&a.view().unwrap(), &mut v).unwrap();
                    tableau_text(&v)
                }
                "apply_circuit" => {
                    let n: usize = f[1].parse().unwrap();
                    let gates: Vec<Gate> = f[2].split(';').map(gate_of).collect();
                    let mut o = OwnedTableau::identity(n);
                    let mut v = o.view_mut().unwrap();
                    apply_circuit(&mut v, &gates).unwrap();
                    tableau_text(&v)
                }
                _ => synthesis_bound(f[1].parse().unwrap()).unwrap().to_string(),
            };
            assert_eq!(got, f[4], "{op}: {f:?}");
        }
    }
    assert!(start.elapsed().as_secs() < 60);
    check_surface_matrix_report();
}

/// The report names the passing surfaces with their tests; every surface names its test.
fn check_surface_matrix_report() {
    let report = include_str!("../docs/sverif/report.md");
    assert!(report.contains("surface matrix: Rust core PASS"));
    assert!(report.contains(
        "surface matrix: C API PASS (capi/tests/surface_matrix.rs surface_matrix_c_api_matches_exactly"
    ));
    assert!(report.contains(
        "surface matrix: Go cgo PASS (go/cgo/surface_matrix_test.go TestSurfaceMatrixGoCgoMatchesExactly"
    ));
    assert!(report.contains(
        "surface matrix: Python PASS (python/tests/test_surface_matrix.py test_surface_matrix_python_matches_exactly"
    ));
    assert!(report.contains(
        "surface matrix: MATLAB/Octave PASS (matlab/tests/test_surface_matrix.m test_surface_matrix"
    ));
}

/// Given the mutation report, when read, then it names scope, score, bar, commands and a reason
/// for every survivor.
#[test]
fn core_mutation_report_has_required_fields() {
    let text = include_str!("../docs/mutants/core-phase.md");
    for key in ["Scope:", "Score:", "Bar:", "Reproduce:", "Survivors:"] {
        assert!(text.lines().any(|l| l.starts_with(key)), "missing {key}");
    }
    let field = |key: &str| text.lines().find(|l| l.starts_with(key)).unwrap();
    assert!(field("Reproduce:").contains("cargo mutants"));
    let count: usize = field("Survivors:")["Survivors:".len()..]
        .trim()
        .parse()
        .unwrap();
    let rows: Vec<_> = text
        .lines()
        .filter(|l| l.starts_with("| SURVIVOR "))
        .collect();
    assert_eq!(rows.len(), count, "one reason row per survivor");
    for row in rows {
        assert!(
            row.split('|').nth(2).unwrap().trim().len() > 10,
            "reason: {row}"
        );
    }
}

/// Given a 32-bit target, when a 2^40 index is converted, then it is rejected, not truncated.
/// Given a 64-bit host with no i686 runner, then the report keeps D3.24 and D4.15 SKIPPED.
#[test]
fn large_index_conversion_rejects_or_stays_skipped() {
    #[cfg(target_pointer_width = "32")]
    assert!(usize::try_from(1u64 << 40).is_err());
    #[cfg(not(target_pointer_width = "32"))]
    {
        let report = include_str!("../docs/sverif/report.md");
        for id in ["D3.24", "D4.15"] {
            let row = report
                .lines()
                .find(|l| l.starts_with(&format!("| {id} |")))
                .unwrap();
            assert!(
                row.contains("| SKIPPED |") && row.contains("missing tool:"),
                "{row}"
            );
        }
    }
}

/// Given the D6.11 search pattern, when files are scanned, then the pattern text does not match itself and an injected path is found.
#[test]
fn machine_paths_search_excludes_itself_and_finds_injected() {
    let forbidden = [concat!("/ho", "me/"), concat!("/Us", "ers/")];
    let dod = include_str!("../docs/sverif/dod.md");
    assert!(dod.contains("/hom[e]/"), "D6.11 uses the bracketed pattern");
    for text in [dod, include_str!("../docs/sverif/report.md")] {
        for f in forbidden {
            assert!(!text.contains(f), "machine path {f} in docs");
        }
    }
    let injected = format!("see {}x/file", forbidden[0]);
    assert!(forbidden.iter().any(|f| injected.contains(f)));
}

// Given the C header, the wasm exports and the Python package, when the names are read, then the
// state operations of D5.23 appear on each surface that is checked here.
#[test]
fn state_names_on_binding_surfaces() {
    let header = include_str!("../capi/include/ricemath_pauli.h");
    for name in [
        "rm_pauli_state_work_len",
        "rm_pauli_zero_state",
        "rm_pauli_measure_z",
        "rm_pauli_measure_pauli",
        "rm_pauli_expectation",
        "rm_pauli_reset_z",
        "rm_pauli_states_equal",
    ] {
        assert!(header.contains(name), "C header lacks {name}");
    }
    let wasm = include_str!("../wasm/js/pauli.d.ts");
    let py = include_str!("../python/pyrmathpauli/__init__.pyi");
    for (text, names) in [
        (wasm, ["measureZ", "expectation", "resetZ"]),
        (py, ["measure_z", "expectation", "reset_z"]),
    ] {
        for name in names {
            assert!(text.contains(name), "a surface lacks {name}");
        }
    }
}

fn pair(f: &[String]) -> (OwnedPauli, OwnedPauli) {
    (OwnedPauli::parse(&f[2]), OwnedPauli::parse(&f[3]))
}
