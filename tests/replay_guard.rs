//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that every fixture file can be replayed, for every function of the plan.

#[expect(
    dead_code,
    elided_lifetimes_in_paths,
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use common::{OwnedPauli, OwnedTableau, Table, all, function, pauli_text, replay, tableau_text};
use ricemath_pauli::pauli::{commutes, product};
use ricemath_pauli::tableau::is_symplectic;
use ricemath_pauli::{Error, Phase};

fn product_with(a: &OwnedPauli, b: &OwnedPauli, change: Phase) -> Result<String, Error> {
    let mut out = OwnedPauli::identity(a.n);
    let mut v = out.view_mut();
    product(&a.view(), &b.view(), &mut v)?;
    v.set_phase(v.phase() * change);
    Ok(pauli_text(&v))
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_phase() {
    replay("paulis.tsv", function("product"), "o", |r| {
        product_with(&r.pauli("a"), &r.pauli("b"), Phase::MINUS_ONE)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_conjugated_phase() {
    replay("paulis.tsv", function("product"), "o", |r| {
        let a = r.pauli("a");
        let b = r.pauli("b");
        let text = product_with(&a, &b, Phase::ONE)?;
        let mut p = OwnedPauli::parse(&text);
        p.phase = p.phase.conj();
        Ok(pauli_text(&p.view()))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_negated_commutation() {
    replay("paulis.tsv", function("commutes"), "o", |r| {
        commutes(&r.pauli("a").view(), &r.pauli("b").view()).map(|c| (!c).to_string())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_size_check() {
    replay("paulis.tsv", function("commutes"), "o", |r| {
        let (a, b) = (r.pauli("a"), r.pauli("b"));
        if a.n == b.n {
            commutes(&a.view(), &b.view()).map(|c| c.to_string())
        } else {
            Ok("true".to_string())
        }
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_check_that_ignores_the_signs_of_pairs() {
    replay("tableaux.tsv", all, "symplectic", |r| {
        let t = r.tableau("tableau");
        // Wrong: checks only that each row X_j anticommutes with row Z_j.
        let w = t.n.div_ceil(64);
        let ok = (0..t.n).all(|j| {
            let a = &t.bits[2 * w * j..2 * w * (j + 1)];
            let b = &t.bits[2 * w * (t.n + j)..2 * w * (t.n + j + 1)];
            let s: u32 = (0..w)
                .map(|i| ((a[i] & b[w + i]) ^ (a[w + i] & b[i])).count_ones())
                .sum();
            s % 2 == 1
        });
        Ok(ok.to_string())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_tableau_sign() {
    replay("tableaux.tsv", all, "tableau", |r| {
        let mut t = r.tableau("tableau");
        t.signs[0] ^= 1;
        Ok(match t.view() {
            Ok(v) => tableau_text(&v),
            Err(_) => r.get("tableau").to_string(),
        })
    });
}

/// Every file, every function: the helper accepts the fixture values, and the counts of rows
/// and error rows are those of the generator run.
#[test]
fn helper_accepts_the_oracle() {
    let echo = |column: &'static str| {
        move |r: &common::Row<'_>| -> Result<String, Error> {
            let v = r.get(column);
            if v == common::ERROR {
                Err(Error::NotSymplectic)
            } else {
                Ok(v.to_string())
            }
        }
    };
    let mut total = (0, 0);
    for (file, column) in [
        ("paulis.tsv", "o"),
        ("sizes.tsv", "o"),
        ("text.tsv", "o"),
        ("tableaux.tsv", "symplectic"),
        ("gates.tsv", "o"),
        ("ops.tsv", "o"),
    ] {
        let r = replay(file, all, column, echo(column));
        total = (total.0 + r.rows, total.1 + r.error_rows);
    }
    assert_eq!(total, (TOTAL_ROWS, TOTAL_ERROR_ROWS));
}

const TOTAL_ROWS: usize = 29757;
const TOTAL_ERROR_ROWS: usize = 56;

/// The parser and the writer of `tests/common/` agree on every Pauli string and every tableau
/// of the fixtures, and `is_symplectic` of the crate is not needed for that.
#[test]
fn helper_text_round_trip() {
    for r in Table::read("paulis.tsv").each() {
        for c in ["a", "b", "o"] {
            let v = r.get(c);
            if v.len() > 1 && v.starts_with(['+', '-']) {
                assert_eq!(pauli_text(&OwnedPauli::parse(v).view()), v);
            }
        }
    }
    let mut checked = 0;
    for file in ["tableaux.tsv", "gates.tsv", "ops.tsv"] {
        let t = Table::read(file);
        let columns: Vec<&str> = ["tableau", "a", "b", "o"]
            .into_iter()
            .filter(|c| t.columns.iter().any(|x| x == c))
            .collect();
        for r in t.each() {
            for c in &columns {
                let v = r.get(c);
                if v.contains(',') {
                    let t = OwnedTableau::parse(v);
                    if let Ok(view) = t.view() {
                        assert_eq!(tableau_text(&view), v);
                        assert!(is_symplectic(t.n, &t.bits).unwrap());
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 20000);
}
