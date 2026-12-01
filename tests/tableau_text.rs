//! Replay and property tests for tableau text parsing and writing.
#[expect(
    dead_code,
    elided_lifetimes_in_paths,
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use common::{Table, function, replay};
use ricemath_pauli::tableau_text::{parse_tableau, write_tableau};
use ricemath_pauli::{Error, tableau_bits_len, tableau_signs_len};

#[test]
fn parse_tableau_replays() {
    let r = replay("text.tsv", function("parse_tableau"), "o", |r| {
        let mut bits = vec![0; 1024];
        let mut signs = vec![0; 8];
        parse_tableau(r.get("input"), &mut bits, &mut signs).map(|t| common::tableau_text(&t))
    });
    assert_eq!((r.rows, r.error_rows), (58, 13));
}

#[test]
fn write_display_and_round_trip() {
    let mut count = 0;
    for r in Table::read("tableaux.tsv").each() {
        if r.get("symplectic") != "true" {
            continue;
        }
        let expected = r.tableau("tableau");
        let t = expected.view().unwrap();
        let mut text = String::new();
        write_tableau(&t, &mut text).unwrap();
        assert_eq!(text, r.get("tableau"));
        assert_eq!(format!("{t}"), text);
        let mut bits = vec![u64::MAX; tableau_bits_len(t.n()).unwrap()];
        let mut signs = vec![u64::MAX; tableau_signs_len(t.n()).unwrap()];
        let parsed = parse_tableau(&text, &mut bits, &mut signs).unwrap();
        assert_eq!(parsed.bits(), expected.bits);
        assert_eq!(parsed.signs(), expected.signs);
        count += 1;
    }
    assert_eq!(count, 12124);
}

#[test]
fn errors_and_check_order() {
    let mut bits = [7; 4];
    let mut signs = [7; 1];
    assert_eq!(
        parse_tableau("+X,+X", &mut bits, &mut signs),
        Err(Error::NotSymplectic)
    );
    for text in ["+iX,+Z", "-iX,+Z", "iX,+Z", "+X"] {
        assert!(matches!(
            parse_tableau(text, &mut bits, &mut signs),
            Err(Error::Parse { .. })
        ));
    }
    assert_eq!(
        parse_tableau("+X,+Z", &mut [0; 3], &mut [0]),
        Err(Error::BufferTooSmall {
            needed: 4,
            found: 3
        })
    );
    assert_eq!(
        parse_tableau("+X,+Z", &mut bits, &mut []),
        Err(Error::BufferTooSmall {
            needed: 1,
            found: 0
        })
    );
    assert_eq!(
        parse_tableau("+X,+X", &mut [], &mut []),
        Err(Error::BufferTooSmall {
            needed: 4,
            found: 0
        })
    );
    for (text, position) in [
        ("", 0),
        ("+", 1),
        (",+Z", 0),
        ("+X,", 3),
        ("+X,,+Z", 3),
        ("+X,+ZZ", 5),
        ("+XX,+Z", 6),
        ("+X, Z", 3),
        ("+X,+é", 4),
        ("+X", 2),
    ] {
        let mut bits = [7; 4];
        let mut signs = [7; 1];
        assert!(
            matches!(
                parse_tableau(text, &mut bits, &mut signs),
                Err(Error::Parse { position: p, .. }) if p == position
            ),
            "{text:?}"
        );
        assert_eq!(bits, [7; 4]);
        assert_eq!(signs, [7; 1]);
        assert!(matches!(
            parse_tableau(text, &mut [], &mut []),
            Err(Error::Parse { .. })
        ));
    }
}

#[test]
fn optional_signs_and_storage_prefixes() {
    let mut bits = [u64::MAX; 7];
    let mut signs = [u64::MAX; 3];
    let t = parse_tableau("Z,-X", &mut bits, &mut signs).unwrap();
    assert_eq!(t.n(), 1);
    assert_eq!(t.bits(), &[0, 1, 1, 0]);
    assert_eq!(t.signs(), &[2]);
    assert_eq!(format!("{t}"), "+Z,-X");
    assert_eq!(&bits[4..], &[u64::MAX; 3]);
    assert_eq!(&signs[1..], &[u64::MAX; 2]);
}

#[test]
fn writer_propagates_sink_errors() {
    struct FailsAfter(usize);
    impl core::fmt::Write for FailsAfter {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            self.0 = self.0.checked_sub(s.len()).ok_or(core::fmt::Error)?;
            Ok(())
        }
    }
    let mut bits = [0; 4];
    let mut signs = [0; 1];
    let t = parse_tableau("+Z,+X", &mut bits, &mut signs).unwrap();
    for limit in 0..5 {
        assert_eq!(
            write_tableau(&t, &mut FailsAfter(limit)),
            Err(core::fmt::Error)
        );
    }
    assert_eq!(write_tableau(&t, &mut FailsAfter(5)), Ok(()));
}
