//! Replays the validation fixtures and writes deterministic JSON to the first argument.

#[path = "../tests/common/mod.rs"]
mod common;

use common::{
    OwnedPauli, OwnedTableau, Report, Row, Table, all, function, pauli_text, replay, tableau_text,
};
use ricemath_pauli::{
    Error, Gate, Tableau, apply_circuit, apply_cx, apply_cz, apply_gate, apply_h, apply_s,
    apply_s_dag, apply_swap, apply_x, apply_y, apply_z, commutes, compose, conjugate, inverse,
    is_symplectic, parse_pauli, parse_tableau, product, random_clifford, support,
    symplectic_inner_product, synthesis_bound, synthesize, tableau_bits_len, tableau_signs_len,
    weight, words, write_pauli, write_tableau,
};
use std::collections::{BTreeMap, HashMap};

fn entry(name: &str, fixture: &str, r: Report, extra: &str) -> String {
    format!(
        "{{\"name\":\"{name}\",\"fixture\":\"{fixture}\",\"rows\":{},\"error_rows\":{}{extra}}}",
        r.rows, r.error_rows
    )
}

fn splitmix(mut s: u64) -> impl FnMut() -> u64 {
    move || {
        s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

// The same bins, samples, seeds and limits as tests/random.rs. Integer arithmetic
// rounds the exact chi-squared sum, avoiding platform-dependent floating point.
fn uniformity() -> Result<String, Box<dyn core::error::Error>> {
    let table = Table::read("tableaux.tsv");
    let mut measurements = Vec::new();
    for (n, bins, samples, seed, limit) in
        [(1, 24, 24_000u64, 1, 60), (2, 11_520, 1_152_000, 2, 12_430)]
    {
        let prefix = format!("c{n}-");
        let mut index = HashMap::new();
        for r in table.each().filter(|r| r.get("id").starts_with(&prefix)) {
            let next = index.len();
            assert!(index.insert(r.get("tableau").to_string(), next).is_none());
        }
        assert_eq!(index.len(), bins);
        let mut counts = vec![0u64; bins];
        let mut rng = splitmix(seed);
        let mut bits = vec![0; tableau_bits_len(n)?];
        let mut signs = vec![0; tableau_signs_len(n)?];
        let mut t = Tableau::identity(n, &mut bits[..], &mut signs[..])?;
        for _ in 0..samples {
            random_clifford(&mut t, &mut rng)?;
            let bin = index
                .get(&tableau_text(&t))
                .ok_or("unknown random tableau")?;
            *counts.get_mut(*bin).ok_or("invalid random tableau bin")? += 1;
        }
        assert!(counts.iter().all(|&c| c > 0));
        let expected = samples / bins as u64;
        assert_eq!(samples % bins as u64, 0);
        let sum: u64 = counts.iter().map(|&c| c.abs_diff(expected).pow(2)).sum();
        assert!(sum < limit * expected);
        let chi = (sum + expected / 2) / expected;
        measurements.push(format!(
            "{{\"n\":{n},\"seed\":{seed},\"samples\":{samples},\"chi_squared\":{chi}}}"
        ));
    }
    Ok(format!(
        "{{\"name\":\"random_clifford\",\"fixture\":\"tableaux.tsv\",\"uniformity\":[{}]}}",
        measurements.join(",")
    ))
}

macro_rules! record {
    ($entries:ident, $name:ident, $file:expr, $run:expr) => {
        record!(
            $entries,
            stringify!($name),
            $file,
            function(stringify!($name)),
            "o",
            $run
        );
    };
    ($entries:ident, $name:expr, $file:expr, $keep:expr, $column:expr, $run:expr) => {
        $entries.push(entry($name, $file, replay($file, $keep, $column, $run), ""));
    };
}

fn invalid_fixture() -> Error {
    Error::InvalidInput {
        name: "fixture",
        reason: "invalid validation fixture",
    }
}

fn circuit_entries(entries: &mut Vec<String>) {
    // Module order follows src/lib.rs; each closure follows its integration test.
    record!(entries, "apply_gate", "gates.tsv", all, "o", |r| {
        let mut t = r.tableau("tableau");
        let mut v = t.view_mut()?;
        apply_gate(&mut v, r.gate("gate"))?;
        Ok(tableau_text(&v))
    });
    record!(
        entries,
        "apply_circuit",
        "tableaux.tsv",
        |r: &Row<'_>| r.get("id").starts_with('c'),
        "tableau",
        |r| {
            let mut t = OwnedTableau::identity(r.usize("n"));
            let mut v = t.view_mut()?;
            apply_circuit(&mut v, &r.circuit("circuit"))?;
            Ok(tableau_text(&v))
        }
    );
    record!(entries, conjugate, "ops.tsv", |r| {
        let t = r.tableau("a");
        let p = r.pauli("b");
        let mut out = OwnedPauli::identity(t.n);
        let mut v = out.view_mut();
        conjugate(&t.view()?, &p.view(), &mut v)?;
        Ok(pauli_text(&v))
    });
    record!(entries, compose, "ops.tsv", |r| {
        let a = r.tableau("a");
        let b = r.tableau("b");
        let mut out = OwnedTableau::identity(a.n);
        let mut v = out.view_mut()?;
        compose(&a.view()?, &b.view()?, &mut v)?;
        Ok(tableau_text(&v))
    });
    record!(entries, inverse, "ops.tsv", |r| {
        let a = r.tableau("a");
        let mut out = OwnedTableau::identity(a.n);
        let mut v = out.view_mut()?;
        inverse(&a.view()?, &mut v)?;
        Ok(tableau_text(&v))
    });
}

fn pauli_entries(entries: &mut Vec<String>) {
    record!(entries, words, "sizes.tsv", |r| Ok(
        words(r.usize("n")).to_string()
    ));
    record!(entries, weight, "paulis.tsv", |r| Ok(weight(
        &r.pauli("a").view()
    )
    .to_string()));
    record!(entries, support, "paulis.tsv", |r| {
        let p = r.pauli("a");
        let s: Vec<String> = support(&p.view()).map(|q| q.to_string()).collect();
        Ok(if s.is_empty() {
            "-".to_string()
        } else {
            s.join(",")
        })
    });
    record!(entries, product, "paulis.tsv", |r| {
        let a = r.pauli("a");
        let b = r.pauli("b");
        let mut out = OwnedPauli::identity(a.n);
        let mut v = out.view_mut();
        product(&a.view(), &b.view(), &mut v)?;
        Ok(pauli_text(&v))
    });
    record!(entries, commutes, "paulis.tsv", |r| {
        commutes(&r.pauli("a").view(), &r.pauli("b").view()).map(|c| c.to_string())
    });
    record!(entries, symplectic_inner_product, "paulis.tsv", |r| {
        symplectic_inner_product(&r.pauli("a").view(), &r.pauli("b").view()).map(|s| s.to_string())
    });
}

fn single_entries(entries: &mut Vec<String>) {
    for (name, gate) in [
        ("apply_h", "H"),
        ("apply_s", "S"),
        ("apply_s_dag", "SDG"),
        ("apply_x", "X"),
        ("apply_y", "Y"),
        ("apply_z", "Z"),
    ] {
        record!(
            entries,
            name,
            "gates.tsv",
            common::gate_named(&[gate]),
            "o",
            |r| {
                let mut t = r.tableau("tableau");
                let mut v = t.view_mut()?;
                let (Gate::H(q)
                | Gate::S(q)
                | Gate::SDag(q)
                | Gate::X(q)
                | Gate::Y(q)
                | Gate::Z(q)) = r.gate("gate")
                else {
                    return Err(invalid_fixture());
                };
                match gate {
                    "H" => apply_h(&mut v, q),
                    "S" => apply_s(&mut v, q),
                    "SDG" => apply_s_dag(&mut v, q),
                    "X" => apply_x(&mut v, q),
                    "Y" => apply_y(&mut v, q),
                    "Z" => apply_z(&mut v, q),
                    _ => return Err(invalid_fixture()),
                }?;
                Ok(tableau_text(&v))
            }
        );
    }
}

fn synthesis_entries(entries: &mut Vec<String>) {
    record!(entries, synthesis_bound, "sizes.tsv", |r| {
        synthesis_bound(r.usize("n")).map(|v| v.to_string())
    });
    let mut maxima = BTreeMap::<usize, usize>::new();
    let r = replay(
        "tableaux.tsv",
        |r| r.get("id").starts_with('c'),
        "tableau",
        |r| {
            let n = r.usize("n");
            let src = r.tableau("tableau");
            let t = src.view()?;
            let mut work = OwnedTableau::identity(n);
            let mut w = work.view_mut()?;
            let bound = synthesis_bound(n)?;
            let mut gates = vec![Gate::H(0); bound];
            let m = synthesize(&t, &mut w, &mut gates)?;
            assert!(m <= bound);
            assert!(
                gates
                    .get(m..)
                    .ok_or_else(invalid_fixture)?
                    .iter()
                    .all(|g| *g == Gate::H(0))
            );
            assert_eq!(tableau_text(&t), r.get("tableau"));
            let ident = OwnedTableau::identity(n);
            assert_eq!(w.bits(), ident.bits.as_slice());
            assert_eq!(w.signs(), ident.signs.as_slice());
            maxima
                .entry(n)
                .and_modify(|v| *v = (*v).max(m))
                .or_insert(m);
            let mut rebuilt = OwnedTableau::identity(n);
            let mut v = rebuilt.view_mut()?;
            apply_circuit(&mut v, gates.get(..m).ok_or_else(invalid_fixture)?)?;
            Ok(tableau_text(&v))
        },
    );
    let counts: Vec<String> = maxima
        .iter()
        .map(|(n, m)| format!("{{\"n\":{n},\"max_gates\":{m}}}"))
        .collect();
    entries.push(entry(
        "synthesize",
        "tableaux.tsv",
        r,
        &format!(",\"gate_counts\":[{}]", counts.join(",")),
    ));
}

fn tableau_entries(entries: &mut Vec<String>) {
    let bits_len: fn(usize) -> _ = tableau_bits_len;
    for (name, size) in [
        ("tableau_bits_len", bits_len),
        ("tableau_signs_len", tableau_signs_len),
    ] {
        record!(entries, name, "sizes.tsv", function(name), "o", |r| {
            size(r.usize("n")).map(|v| v.to_string())
        });
    }
    record!(
        entries,
        "is_symplectic",
        "tableaux.tsv",
        all,
        "symplectic",
        |r| {
            let t = r.tableau("tableau");
            is_symplectic(t.n, &t.bits).map(|s| s.to_string())
        }
    );
}

fn text_entries(entries: &mut Vec<String>) {
    record!(entries, parse_tableau, "text.tsv", |r| {
        let mut bits = vec![0; 1024];
        let mut signs = vec![0; 8];
        parse_tableau(r.get("input"), &mut bits, &mut signs).map(|t| tableau_text(&t))
    });
    record!(
        entries,
        "write_tableau",
        "tableaux.tsv",
        |r: &Row<'_>| r.get("symplectic") == "true",
        "tableau",
        |r| {
            let owned = r.tableau("tableau");
            let t = owned.view()?;
            let mut text = String::new();
            write_tableau(&t, &mut text).map_err(|_| invalid_fixture())?;
            Ok(text)
        }
    );
    record!(entries, parse_pauli, "text.tsv", |r| {
        let mut x = vec![0; 257];
        let mut z = vec![0; 257];
        parse_pauli(r.get("input"), &mut x, &mut z).map(|p| pauli_text(&p))
    });
    record!(
        entries,
        "write_pauli",
        "text.tsv",
        |r: &Row<'_>| r.get("function") == "parse_pauli" && r.get("o") != common::ERROR,
        "o",
        |r| {
            let mut x = vec![0; 257];
            let mut z = vec![0; 257];
            let p = parse_pauli(r.get("input"), &mut x, &mut z)?;
            let mut text = String::new();
            write_pauli(&p, &mut text).map_err(|_| invalid_fixture())?;
            Ok(text)
        }
    );
}

fn two_entries(entries: &mut Vec<String>) {
    for (name, gate) in [
        ("apply_cx", "CX"),
        ("apply_cz", "CZ"),
        ("apply_swap", "SWAP"),
    ] {
        record!(
            entries,
            name,
            "gates.tsv",
            common::gate_named(&[gate]),
            "o",
            |r| {
                let mut t = r.tableau("tableau");
                let mut v = t.view_mut()?;
                match r.gate("gate") {
                    Gate::Cx(a, b) => apply_cx(&mut v, a, b),
                    Gate::Cz(a, b) => apply_cz(&mut v, a, b),
                    Gate::Swap(a, b) => apply_swap(&mut v, a, b),
                    _ => return Err(invalid_fixture()),
                }?;
                Ok(tableau_text(&v))
            }
        );
    }
}

fn report() -> Result<String, Box<dyn core::error::Error>> {
    let mut entries = Vec::new();
    circuit_entries(&mut entries);
    pauli_entries(&mut entries);
    entries.push(uniformity()?);
    single_entries(&mut entries);
    synthesis_entries(&mut entries);
    tableau_entries(&mut entries);
    text_entries(&mut entries);
    two_entries(&mut entries);
    Ok(format!("[\n{}\n]\n", entries.join(",\n")))
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected output path as first argument")?;
    // Finish every validation before replacing the destination.
    let json = report()?;
    std::fs::write(path, json)?;
    Ok(())
}

#[test]
fn committed_report_covers_every_spec_function_once() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut expected = Vec::new();
    for path in std::fs::read_dir(root.join("spec")).unwrap() {
        let spec = std::fs::read_to_string(path.unwrap().path()).unwrap();
        let functions = spec
            .lines()
            .find_map(|s| s.strip_prefix("functions: ["))
            .unwrap();
        expected.extend(
            functions
                .trim_end_matches(']')
                .split(", ")
                .map(str::to_string),
        );
    }
    let report = std::fs::read_to_string(root.join("docs/validation-report.json")).unwrap();
    let mut actual: Vec<_> = report
        .lines()
        .filter_map(|s| {
            s.strip_prefix("{\"name\":\"")
                .map(|s| s.split('"').next().unwrap().to_string())
        })
        .collect();
    assert_eq!(actual.len(), 30);
    expected.sort();
    actual.sort();
    assert_eq!(actual, expected);
}
