//! Uniformity and properties of `random_clifford` (routes O, S and P).

#[expect(
    dead_code,
    elided_lifetimes_in_paths,
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use std::collections::HashMap;

use common::{OwnedTableau, Table, tableau_text};
use ricemath_pauli::random::random_clifford;
use ricemath_pauli::{Error, Tableau, tableau_bits_len, tableau_signs_len};

/// Splitmix64. The state update is wrapping, as the task requires.
fn splitmix(mut s: u64) -> impl FnMut() -> u64 {
    move || {
        s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

fn tableau_index(prefix: &str) -> HashMap<String, usize> {
    let table = Table::read("tableaux.tsv");
    let mut map = HashMap::new();
    for row in table.each() {
        if row.get("id").starts_with(prefix) {
            let text = row.get("tableau").to_string();
            let next = map.len();
            assert!(
                map.insert(text, next).is_none(),
                "duplicate {prefix} tableau"
            );
        }
    }
    map
}

fn chi_squared(counts: &[u32]) -> f64 {
    let samples: u32 = counts.iter().sum();
    let bins = u32::try_from(counts.len()).expect("bin count");
    let expected = f64::from(samples) / f64::from(bins);
    counts
        .iter()
        .map(|&count| {
            let delta = f64::from(count) - expected;
            delta * delta / expected
        })
        .sum()
}

fn fill_counts(n: usize, samples: usize, seed: u64, index: &HashMap<String, usize>) -> Vec<u32> {
    let mut counts = vec![0; index.len()];
    let mut rng = splitmix(seed);
    let mut bits = vec![0; tableau_bits_len(n).expect("n")];
    let mut signs = vec![0; tableau_signs_len(n).expect("n")];
    let mut tableau = Tableau::identity(n, &mut bits[..], &mut signs[..]).expect("identity");
    for _ in 0..samples {
        random_clifford(&mut tableau, &mut rng).expect("draw");
        let text = tableau_text(&tableau);
        let slot = *index
            .get(&text)
            .unwrap_or_else(|| panic!("not a fixture tableau: {text}"));
        counts[slot] += 1;
    }
    counts
}

fn assert_uniform(
    prefix: &str,
    expect_bins: usize,
    n: usize,
    samples: usize,
    seed: u64,
    limit: f64,
) {
    let index = tableau_index(prefix);
    assert_eq!(index.len(), expect_bins, "{prefix} tableaux");
    let counts = fill_counts(n, samples, seed, &index);
    assert!(
        counts.iter().all(|&count| count > 0),
        "{prefix}: a tableau was missed"
    );
    let chi = chi_squared(&counts);
    let min = counts.iter().copied().min().unwrap_or(0);
    let max = counts.iter().copied().max().unwrap_or(0);
    assert!(
        chi < limit,
        "{prefix}: chi-squared {chi} (min {min}, max {max}), limit {limit}"
    );
}

/// Route O and route S: 24000 draws, each one of the 24 tableaux, chi-squared below 60.
#[test]
fn uniform_one_qubit() {
    assert_uniform("c1-", 24, 1, 24_000, 1, 60.0);
}

/// Route O and route S: 1152000 draws, each one of the 11520 tableaux, chi-squared below 12430.
#[test]
fn uniform_two_qubits() {
    assert_uniform("c2-", 11_520, 2, 1_152_000, 2, 12_430.0);
}

fn draw_owned(n: usize, rng: &mut impl FnMut() -> u64) -> OwnedTableau {
    let mut bits = vec![0; tableau_bits_len(n).expect("n")];
    let mut signs = vec![0; tableau_signs_len(n).expect("n")];
    let mut tableau = Tableau::identity(n, &mut bits[..], &mut signs[..]).expect("identity");
    random_clifford(&mut tableau, rng).expect("draw");
    OwnedTableau {
        n,
        bits: tableau.bits().to_vec(),
        signs: tableau.signs().to_vec(),
    }
}

fn draw_text(n: usize, seed: u64) -> String {
    let mut rng = splitmix(seed);
    let owned = draw_owned(n, &mut rng);
    tableau_text(&owned.view().expect("symplectic"))
}

/// Route P: n = 3, 10 and 65, 20 draws, each accepted by `OwnedTableau::view`.
#[test]
fn larger_n_are_symplectic() {
    for &n in &[3usize, 10, 65] {
        let mut rng = splitmix(0x5100_0000 + u64::try_from(n).expect("n"));
        for sample in 0..20 {
            let owned = draw_owned(n, &mut rng);
            owned
                .view()
                .unwrap_or_else(|err| panic!("n={n} sample {sample}: {err}"));
        }
    }
}

/// Two generators with the same seed write the same text.
#[test]
fn same_seed_same_text() {
    for &(n, seed) in &[(1usize, 11u64), (2, 22), (3, 33), (10, 1010), (65, 6565)] {
        assert_eq!(draw_text(n, seed), draw_text(n, seed), "n={n}");
    }
}

/// A source of zeros fails after 1000 draws and leaves the identity text.
#[test]
fn zero_rng_resets_to_identity() {
    for &n in &[1usize, 3, 65] {
        let mut bits = vec![0; tableau_bits_len(n).expect("n")];
        let mut signs = vec![0; tableau_signs_len(n).expect("n")];
        let mut tableau = Tableau::identity(n, &mut bits[..], &mut signs[..]).expect("identity");
        let mut rng = || 0u64;
        let err = random_clifford(&mut tableau, &mut rng).expect_err("zero source");
        assert!(matches!(err, Error::InvalidInput { name: "rng", .. }));
        let owned = OwnedTableau {
            n,
            bits: tableau.bits().to_vec(),
            signs: tableau.signs().to_vec(),
        };
        let got = tableau_text(&owned.view().expect("identity"));
        let identity = tableau_text(&OwnedTableau::identity(n).view().expect("identity"));
        assert_eq!(got, identity, "n={n}");
    }
}

/// A zero vector, and a vector orthogonal to `X_j`, are drawn again. High bits are cleared.
#[test]
fn redraws_a_rejected_row() {
    let mut bits = [0u64; 4];
    let mut signs = [0u64; 1];
    let mut tableau = Tableau::identity(1, &mut bits[..], &mut signs[..]).expect("identity");
    let mut words = [0u64, 0, 0b1011, 0b1100, 0b10, 0b11, 0b101].into_iter();
    let mut rng = || words.next().expect("word");
    random_clifford(&mut tableau, &mut rng).expect("draw");
    assert_eq!(
        (tableau.bits(), tableau.signs()),
        (&[1, 0, 0, 1][..], &[1][..])
    );
    assert!(words.next().is_none());

    let mut bits = [0u64; 4];
    let mut signs = [0u64; 1];
    let mut tableau = Tableau::identity(1, &mut bits[..], &mut signs[..]).expect("identity");
    // X = (1, 0), a Z candidate equal to X (product 0), then Z = (0, 1), signs 0.
    let mut words = [1u64, 0, 1, 0, 0, 1, 0].into_iter();
    let mut rng = || words.next().expect("word");
    random_clifford(&mut tableau, &mut rng).expect("draw");
    assert_eq!(
        (tableau.bits(), tableau.signs()),
        (&[1, 0, 0, 1][..], &[0][..])
    );
    assert!(words.next().is_none());
}
