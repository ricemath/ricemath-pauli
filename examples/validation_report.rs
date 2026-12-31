//! Replays the validation fixtures and writes deterministic JSON to the first argument.

#[path = "../tests/common/mod.rs"]
mod common;

use common::{
    OwnedPauli, OwnedTableau, Report, Row, Table, all, function, pauli_text, replay, tableau_text,
};
use ricemath_pauli::circuit::{
    cancel_inverse_pairs, invert_circuit, propagate_pauli, propagate_pauli_back,
};
use ricemath_pauli::inverse::conjugate_inverse;
use ricemath_pauli::random::{random_pauli, random_pauli_nonidentity};
use ricemath_pauli::state::{
    self, Measurement, State, expectation, measure_pauli, measure_z, reset_z, state_work_len,
    zero_state,
};
use ricemath_pauli::synthesis::{pauli_to_z_bound, pauli_to_z_circuit};
use ricemath_pauli::{
    Error, Gate, Pauli, Phase, Tableau, apply_circuit, apply_cx, apply_cz, apply_gate, apply_h,
    apply_s, apply_s_dag, apply_swap, apply_x, apply_y, apply_z, commutes, compose, conjugate,
    inverse, is_symplectic, parse_pauli, parse_tableau, product, random_clifford, support,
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

mod data {
    use super::{
        Error, Gate, Measurement, Pauli, Phase, Report, State, Tableau, cancel_inverse_pairs,
        conjugate_inverse, entry, expectation, invert_circuit, measure_pauli, measure_z,
        parse_pauli, pauli_to_z_bound, pauli_to_z_circuit, propagate_pauli, propagate_pauli_back,
        random_pauli, random_pauli_nonidentity, reset_z, state, state_work_len, tableau_bits_len,
        tableau_signs_len, words, write_pauli, zero_state,
    };

    // Entries of the functions whose reference rows are in tests/data/. Each one repeats its test in
    // tests/: exact text comparison (no tolerance; the library has no floating point).

    fn stop(message: &str) -> ! {
        let _ = std::io::Write::write_fmt(&mut std::io::stderr(), format_args!("{message}\n"));
        std::process::exit(1)
    }

    /// Unwraps a value of a reference row or stops the report.
    trait Must<T> {
        fn must(self, what: &str) -> T;
    }

    impl<T, E: core::fmt::Debug> Must<T> for Result<T, E> {
        fn must(self, what: &str) -> T {
            self.unwrap_or_else(|e| stop(&format!("{what}: {e:?}")))
        }
    }

    impl<T> Must<T> for Option<T> {
        fn must(self, what: &str) -> T {
            self.unwrap_or_else(|| stop(what))
        }
    }

    /// The cells of one row.
    #[derive(Debug)]
    struct Cells(Vec<String>);

    impl core::ops::Index<usize> for Cells {
        type Output = String;
        fn index(&self, i: usize) -> &String {
            self.0.get(i).must("missing cell")
        }
    }

    fn at<'a>(v: &[&'a str], i: usize) -> &'a str {
        v.get(i).copied().must("missing field")
    }

    fn set_bit(v: &mut [u64], q: usize) {
        *v.get_mut(q / 64).must("bit word") |= 1 << (q % 64);
    }

    fn has_bit(v: &[u64], q: usize) -> bool {
        v.get(q / 64).must("bit word") & (1 << (q % 64)) != 0
    }

    fn count(r: &mut [Report], i: usize) -> &mut Report {
        r.get_mut(i).must("report index")
    }

    fn data_rows(file: &str, header: bool) -> Vec<Cells> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data")
            .join(file);
        let text = std::fs::read_to_string(path).must("reference data file");
        text.lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .skip(usize::from(header))
            .map(|l| Cells(l.split('\t').map(str::to_string).collect()))
            .collect()
    }

    fn gates_of(text: &str) -> Vec<Gate> {
        text.split(';')
            .filter(|s| *s != "-")
            .map(|s| {
                let f: Vec<_> = s.split_whitespace().collect();
                let a = at(&f, 1).parse().must("qubit");
                let b = || at(&f, 2).parse().must("qubit");
                match at(&f, 0) {
                    "H" => Gate::H(a),
                    "S" => Gate::S(a),
                    "SDG" => Gate::SDag(a),
                    "X" => Gate::X(a),
                    "Y" => Gate::Y(a),
                    "Z" => Gate::Z(a),
                    "CX" => Gate::Cx(a, b()),
                    "CZ" => Gate::Cz(a, b()),
                    "SWAP" => Gate::Swap(a, b()),
                    _ => stop("bad gate"),
                }
            })
            .collect()
    }

    fn gates_text(gates: &[Gate]) -> String {
        let text: Vec<_> = gates
            .iter()
            .map(|g| match g {
                Gate::H(q) => format!("H {q}"),
                Gate::S(q) => format!("S {q}"),
                Gate::SDag(q) => format!("SDG {q}"),
                Gate::X(q) => format!("X {q}"),
                Gate::Y(q) => format!("Y {q}"),
                Gate::Z(q) => format!("Z {q}"),
                Gate::Cx(a, b) => format!("CX {a} {b}"),
                Gate::Cz(a, b) => format!("CZ {a} {b}"),
                Gate::Swap(a, b) => format!("SWAP {a} {b}"),
                _ => stop("unexpected gate"),
            })
            .collect();
        if text.is_empty() {
            "-".into()
        } else {
            text.join(";")
        }
    }

    fn pauli_of(s: &str) -> Pauli<Vec<u64>> {
        let cut = s.find(['I', 'X', 'Y', 'Z']).must("letters");
        let k = ["+", "+i", "-", "-i"]
            .iter()
            .position(|v| *v == &s[..cut])
            .must("sign");
        let n = s.len() - cut;
        let (mut x, mut z) = (vec![0; n.div_ceil(64)], vec![0; n.div_ceil(64)]);
        for (q, c) in s[cut..].chars().enumerate() {
            if matches!(c, 'X' | 'Y') {
                set_bit(&mut x, q);
            }
            if matches!(c, 'Z' | 'Y') {
                set_bit(&mut z, q);
            }
        }
        Pauli::new(n, Phase::from_exponent(u32::try_from(k).must("sign")), x, z).must("pauli")
    }

    pub(super) fn circuit_ops_entries(entries: &mut Vec<String>) {
        let mut reports = [Report {
            rows: 0,
            error_rows: 0,
            not_possible: 0,
        }; 2];
        for f in data_rows("circuit_ops.tsv", true) {
            let n: usize = f[1].parse().must("n");
            let mut gates = gates_of(&f[2]);
            let before = gates.clone();
            let mut out = vec![Gate::Z(0); gates.len()];
            let invert = f[0] == "invert_circuit";
            let result = if invert {
                invert_circuit(n, &gates, &mut out).map(|()| out.clone())
            } else {
                cancel_inverse_pairs(n, &mut gates).map(|m| gates.get(..m).must("length").to_vec())
            };
            let r = count(&mut reports, usize::from(!invert));
            r.rows += 1;
            if f[3] == "ERROR" {
                r.error_rows += 1;
                assert_eq!(result.err(), before.iter().find_map(|g| g.check(n).err()));
                assert_eq!(gates, before);
                assert_eq!(out, vec![Gate::Z(0); before.len()]);
            } else {
                assert_eq!(result.must("circuit"), gates_of(&f[3]), "{f:?}");
            }
        }
        for (name, r) in ["invert_circuit", "cancel_inverse_pairs"]
            .iter()
            .zip(reports)
        {
            entries.push(entry(name, "circuit_ops.tsv", r, ""));
        }
    }

    pub(super) fn propagate_entries(entries: &mut Vec<String>) {
        let mut reports = [Report {
            rows: 0,
            error_rows: 0,
            not_possible: 0,
        }; 2];
        for f in data_rows("propagate.tsv", true) {
            let gates = gates_of(&f[2]);
            let forward = f[0] == "propagate_pauli";
            let r = count(&mut reports, usize::from(!forward));
            r.rows += 1;
            r.error_rows += usize::from(f[4] == "ERROR");
            for shift in 0..4 {
                let mut p = pauli_of(&f[3]);
                p.set_phase(Phase::from_exponent(
                    u32::from(p.phase().exponent()) + shift,
                ));
                let before = p.clone();
                let result = if forward {
                    propagate_pauli(&gates, &mut p)
                } else {
                    propagate_pauli_back(&gates, &mut p)
                };
                if f[4] == "ERROR" {
                    assert!(result.is_err());
                    assert_eq!(p, before);
                } else {
                    result.must("propagate");
                    let mut want = pauli_of(&f[4]);
                    want.set_phase(Phase::from_exponent(
                        u32::from(want.phase().exponent()) + shift,
                    ));
                    assert_eq!(p, want, "{f:?}");
                }
            }
        }
        for (name, r) in ["propagate_pauli", "propagate_pauli_back"]
            .iter()
            .zip(reports)
        {
            entries.push(entry(name, "propagate.tsv", r, ""));
        }
    }

    pub(super) fn conjugate_inverse_entry(entries: &mut Vec<String>) {
        let mut report = Report {
            rows: 0,
            error_rows: 0,
            not_possible: 0,
        };
        for f in data_rows("conjugate_inverse.tsv", true) {
            let n: usize = f[1].parse().must("n");
            let w = n.div_ceil(64);
            let rows: Vec<_> = f[2].split(',').map(pauli_of).collect();
            let mut bits = vec![0; 4 * n * w];
            let mut signs = vec![0; (2 * n).div_ceil(64)];
            for (r, p) in rows.iter().enumerate() {
                bits.get_mut(2 * w * r..2 * w * r + w)
                    .must("row")
                    .copy_from_slice(p.x());
                bits.get_mut(2 * w * r + w..2 * w * r + 2 * w)
                    .must("row")
                    .copy_from_slice(p.z());
                if p.phase() == Phase::MINUS_ONE {
                    set_bit(&mut signs, r);
                }
            }
            let t = Tableau::new(n, bits, signs).must("tableau");
            let p = pauli_of(&f[3]);
            let mut out = Pauli::identity(n, vec![0; w], vec![0; w]).must("identity");
            let before = out.clone();
            let mut work = vec![0; 2 * w];
            let result = conjugate_inverse(&t, &p, &mut out, &mut work);
            report.rows += 1;
            if f[4] == "ERROR" {
                report.error_rows += 1;
                assert!(result.is_err());
                assert_eq!(out, before);
            } else {
                result.must("conjugate_inverse");
                let mut text = String::new();
                write_pauli(&out, &mut text).must("text");
                assert_eq!(text, f[4], "{f:?}");
            }
        }
        entries.push(entry(
            "conjugate_inverse",
            "conjugate_inverse.tsv",
            report,
            "",
        ));
    }

    pub(super) fn pauli_to_z_entries(entries: &mut Vec<String>) {
        let mut reports = [Report {
            rows: 0,
            error_rows: 0,
            not_possible: 0,
        }; 2];
        for f in data_rows("pauli_to_z.tsv", true) {
            let n: usize = f[1].parse().must("n");
            let bound = f[0] == "pauli_to_z_bound";
            let r = count(&mut reports, usize::from(!bound));
            r.rows += 1;
            r.error_rows += usize::from(f[3] == "ERROR");
            if bound {
                let got = pauli_to_z_bound(n);
                if f[3] == "ERROR" {
                    assert!(got.is_err());
                } else {
                    assert_eq!(got.must("bound").to_string(), f[3]);
                }
                continue;
            }
            let (mut x, mut z) = (vec![0; words(n)], vec![0; words(n)]);
            let p = parse_pauli(&f[2], &mut x, &mut z).must("pauli");
            let mut gates = vec![Gate::Y(0); pauli_to_z_bound(n).unwrap_or(0)];
            let result = pauli_to_z_circuit(&p, &mut gates);
            if f[3] == "ERROR" {
                assert!(result.is_err());
                assert!(gates.iter().all(|g| *g == Gate::Y(0)));
            } else {
                let (m, target) = result.must("circuit");
                assert_eq!(
                    format!("{}|{target}", gates_text(gates.get(..m).must("length"))),
                    f[3]
                );
            }
        }
        for (name, r) in ["pauli_to_z_bound", "pauli_to_z_circuit"]
            .iter()
            .zip(reports)
        {
            entries.push(entry(name, "pauli_to_z.tsv", r, ""));
        }
    }

    pub(super) fn random_pauli_entries(entries: &mut Vec<String>) {
        let mut reports = [Report {
            rows: 0,
            error_rows: 0,
            not_possible: 0,
        }; 2];
        for f in data_rows("random_pauli.tsv", true) {
            let n: usize = f[1].parse().must("n");
            let mut stream: std::vec::IntoIter<u64> = if f[2] == "-" {
                Vec::new().into_iter()
            } else {
                f[2].split(',')
                    .map(|w| u64::from_str_radix(w, 16).must("hex word"))
                    .collect::<Vec<_>>()
                    .into_iter()
            };
            let mut x = vec![u64::MAX; words(n)];
            let mut z = vec![u64::MAX; words(n)];
            let mut p = Pauli::identity(n, &mut x[..], &mut z[..]).must("identity");
            let mut rng = || stream.next().must("fixture stream exhausted");
            let plain = f[0] == "random_pauli";
            let result = if plain {
                random_pauli(&mut p, &mut rng)
            } else {
                random_pauli_nonidentity(&mut p, &mut rng)
            };
            let mut text = String::from(if p.phase() == Phase::MINUS_ONE {
                "-"
            } else {
                "+"
            });
            for q in 0..n {
                let (xb, zb) = (has_bit(p.x(), q), has_bit(p.z(), q));
                text.push(match (xb, zb) {
                    (false, false) => 'I',
                    (true, false) => 'X',
                    (true, true) => 'Y',
                    (false, true) => 'Z',
                });
            }
            let r = count(&mut reports, usize::from(!plain));
            r.rows += 1;
            if let Some(identity) = f[3].strip_prefix("ERR|") {
                r.error_rows += 1;
                assert!(matches!(
                    result,
                    Err(Error::InvalidInput { name: "rng", .. })
                ));
                assert_eq!(text, identity);
            } else {
                result.must("sample");
                assert_eq!(text, f[3], "{f:?}");
            }
            assert!(stream.next().is_none(), "unused words: {f:?}");
        }
        for (name, r) in ["random_pauli", "random_pauli_nonidentity"]
            .iter()
            .zip(reports)
        {
            entries.push(entry(name, "random_pauli.tsv", r, ""));
        }
    }

    fn state_of<'a>(n: usize, b: &'a mut [u64], s: &'a mut [u64]) -> State<&'a mut [u64]> {
        State::from_tableau(Tableau::new(n, b, s).must("tableau"))
    }

    pub(super) fn state_entries(entries: &mut Vec<String>) {
        // Order: measure_z, reset_z, measure_pauli, expectation.
        let mut reports = [Report {
            rows: 0,
            error_rows: 0,
            not_possible: 0,
        }; 4];
        for f in data_rows("state_measure.tsv", false) {
            let n: usize = f[1].parse().must("n");
            let (mut bits, mut signs) = (
                vec![9; tableau_bits_len(n).must("len")],
                vec![9; tableau_signs_len(n).must("len")],
            );
            zero_state(n, &mut bits[..], &mut signs[..]).must("zero state");
            let mut work = vec![0u64; state_work_len(n).must("len")];
            state::apply_circuit(&mut state_of(n, &mut bits, &mut signs), &gates_of(&f[2]))
                .must("circuit");
            let want = Measurement {
                outcome: f[5] == "1",
                random: f[6] == "1",
            };
            let (kind, bit) = (f[0].as_str(), f[4] == "1");
            let index = match kind {
                "z" => 0,
                "reset" => 1,
                "pauli" => 2,
                "expect" => 3,
                _ => 4,
            };
            match kind {
                "z" | "reset" => {
                    let q: usize = if kind == "reset" {
                        f[3].parse().must("qubit")
                    } else {
                        f[3][1..].find('Z').must("Z letter")
                    };
                    let mut st = state_of(n, &mut bits, &mut signs);
                    let got = if kind == "z" {
                        measure_z(&mut st, q, bit, &mut work)
                    } else {
                        reset_z(&mut st, q, bit, &mut work)
                    };
                    assert_eq!(got.must("measure"), want, "{f:?}");
                }
                "pauli" => {
                    let p = pauli_of(&f[3]);
                    let got =
                        measure_pauli(&mut state_of(n, &mut bits, &mut signs), &p, bit, &mut work);
                    assert_eq!(got.must("measure"), want, "{f:?}");
                }
                "expect" => {
                    let p = pauli_of(&f[3]);
                    let st = State::from_tableau(Tableau::new(n, &bits[..], &signs[..]).must("t"));
                    let e = expectation(&st, &p, &mut work).must("expectation");
                    assert_eq!(i32::from(e), f[5].parse::<i32>().must("value"), "{f:?}");
                }
                _ => {}
            }
            if index < 4 {
                count(&mut reports, index).rows += 1;
            }
        }
        for (name, r) in ["measure_z", "reset_z", "measure_pauli", "expectation"]
            .iter()
            .zip(reports)
        {
            entries.push(entry(name, "state_measure.tsv", r, ""));
        }
    }
}

use data::{
    circuit_ops_entries, conjugate_inverse_entry, pauli_to_z_entries, propagate_entries,
    random_pauli_entries, state_entries,
};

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
    circuit_ops_entries(&mut entries);
    propagate_entries(&mut entries);
    conjugate_inverse_entry(&mut entries);
    pauli_to_z_entries(&mut entries);
    random_pauli_entries(&mut entries);
    state_entries(&mut entries);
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
