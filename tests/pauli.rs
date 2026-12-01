//! Tests of the module `pauli` (seed): the replay of `paulis.tsv` and `sizes.tsv` (routes O, S
//! and M of the generator) and the properties of route P.

#[expect(
    dead_code,
    elided_lifetimes_in_paths,
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use common::{OwnedPauli, Table, function, pauli_text, replay};
use ricemath_pauli::pauli::{commutes, product, support, symplectic_inner_product, weight, words};
use ricemath_pauli::{Error, MAX_QUBITS, Pauli, Phase};

fn product_text(a: &OwnedPauli, b: &OwnedPauli) -> Result<String, Error> {
    let mut out = OwnedPauli::identity(a.n);
    let mut v = out.view_mut();
    product(&a.view(), &b.view(), &mut v)?;
    Ok(pauli_text(&v))
}

#[test]
fn product_replays() {
    let r = replay("paulis.tsv", function("product"), "o", |r| {
        product_text(&r.pauli("a"), &r.pauli("b"))
    });
    assert_eq!((r.rows, r.error_rows), (666, 3));
}

#[test]
fn commutes_replays() {
    let r = replay("paulis.tsv", function("commutes"), "o", |r| {
        commutes(&r.pauli("a").view(), &r.pauli("b").view()).map(|c| c.to_string())
    });
    assert_eq!((r.rows, r.error_rows), (666, 3));
}

#[test]
fn symplectic_inner_product_replays() {
    let r = replay(
        "paulis.tsv",
        function("symplectic_inner_product"),
        "o",
        |r| {
            symplectic_inner_product(&r.pauli("a").view(), &r.pauli("b").view())
                .map(|s| s.to_string())
        },
    );
    assert_eq!((r.rows, r.error_rows), (666, 3));
}

#[test]
fn weight_and_support_replay() {
    let r = replay("paulis.tsv", function("weight"), "o", |r| {
        Ok(weight(&r.pauli("a").view()).to_string())
    });
    assert_eq!((r.rows, r.error_rows), (733, 0));
    let r = replay("paulis.tsv", function("support"), "o", |r| {
        let p = r.pauli("a");
        let s: Vec<String> = support(&p.view()).map(|q| q.to_string()).collect();
        Ok(if s.is_empty() {
            "-".to_string()
        } else {
            s.join(",")
        })
    });
    assert_eq!((r.rows, r.error_rows), (733, 0));
}

#[test]
fn words_replays() {
    let r = replay("sizes.tsv", function("words"), "o", |r| {
        Ok(words(r.usize("n")).to_string())
    });
    assert_eq!((r.rows, r.error_rows), (13, 0));
}

/// Route P: `a b = (-1)^s b a` with `s` the symplectic inner product; `a a` is `+I` times
/// `i^(2k)` for `a = i^k P`; the product is associative over three strings of one length.
#[test]
fn group_laws() {
    let t = Table::read("paulis.tsv");
    let rows: Vec<(OwnedPauli, OwnedPauli)> = t
        .each()
        .filter(|r| r.get("function") == "product" && r.get("o") != common::ERROR)
        .map(|r| (r.pauli("a"), r.pauli("b")))
        .collect();
    for (i, (a, b)) in rows.iter().enumerate() {
        let ab = OwnedPauli::parse(&product_text(a, b).unwrap());
        let ba = OwnedPauli::parse(&product_text(b, a).unwrap());
        let s = symplectic_inner_product(&a.view(), &b.view()).unwrap();
        assert_eq!((ab.x == ba.x, ab.z == ba.z), (true, true));
        let sign = if s == 1 { Phase::MINUS_ONE } else { Phase::ONE };
        assert_eq!(ab.phase, ba.phase * sign, "{}", pauli_text(&a.view()));
        let aa = OwnedPauli::parse(&product_text(a, a).unwrap());
        assert_eq!(aa.phase, a.phase * a.phase);
        assert!(aa.x.iter().chain(&aa.z).all(|w| *w == 0));
        let c = &rows[(i * 7 + 3) % rows.len()].1;
        if c.n == a.n {
            let left = product_text(&ab, c).unwrap();
            let bc = OwnedPauli::parse(&product_text(b, c).unwrap());
            assert_eq!(left, product_text(a, &bc).unwrap());
        }
    }
}

/// Route P: the weight is the length of the support; a string commutes with itself.
#[test]
fn weight_is_support_length() {
    for r in Table::read("paulis.tsv").each() {
        if r.get("function") == "weight" {
            let p = r.pauli("a");
            assert_eq!(weight(&p.view()), support(&p.view()).count());
            assert_eq!(commutes(&p.view(), &p.view()), Ok(true));
        }
    }
}

#[test]
fn storage_rules() {
    assert!(Pauli::new(MAX_QUBITS, Phase::ONE, vec![0; 256], vec![0; 256]).is_ok());
    assert!(matches!(
        Pauli::new(MAX_QUBITS + 1, Phase::ONE, vec![0; 257], vec![0; 257]),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        Pauli::new(65, Phase::ONE, vec![0, 2], vec![0, 0]),
        Err(Error::InvalidInput { .. })
    ));
    let a = OwnedPauli::parse("+XX");
    let mut out = OwnedPauli::identity(3);
    assert!(matches!(
        product(&a.view(), &a.view(), &mut out.view_mut()),
        Err(Error::SizeMismatch { name: "out", .. })
    ));
}
