//! Exact rows and distribution checks for random Pauli strings.

use std::collections::HashMap;

use ricemath_pauli::random::{random_pauli, random_pauli_nonidentity};
use ricemath_pauli::{Error, Pauli, Phase, words};

const DATA: &str = include_str!("data/random_pauli.tsv");

fn fields() -> impl Iterator<Item = Vec<&'static str>> {
    DATA.lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .skip(1)
        .map(|line| line.split('\t').collect())
}

fn render<S: AsRef<[u64]>>(p: &Pauli<S>) -> String {
    let mut out = match p.phase() {
        Phase::ONE => String::from("+"),
        Phase::MINUS_ONE => String::from("-"),
        _ => panic!("random Hermitian phase must be real"),
    };
    for q in 0..p.n() {
        let bit = 1u64 << (q % 64);
        let x = p.x()[q / 64] & bit != 0;
        let z = p.z()[q / 64] & bit != 0;
        out.push(match (x, z) {
            (false, false) => 'I',
            (true, false) => 'X',
            (true, true) => 'Y',
            (false, true) => 'Z',
        });
    }
    out
}

fn parse_words(text: &str) -> Vec<u64> {
    if text == "-" {
        Vec::new()
    } else {
        text.split(',')
            .map(|word| u64::from_str_radix(word, 16).expect("hex word"))
            .collect()
    }
}

#[test]
fn reference_rows_and_failure_reset() {
    for cells in fields() {
        let [function, n, stream, expected] = cells.as_slice() else {
            panic!("bad fixture row: {cells:?}");
        };
        let n: usize = n.parse().expect("n");
        let mut stream = parse_words(stream).into_iter();
        let mut x = vec![u64::MAX; words(n)];
        let mut z = vec![u64::MAX; words(n)];
        let mut p = Pauli::identity(n, &mut x[..], &mut z[..]).expect("identity");
        let mut rng = || {
            stream
                .next()
                .unwrap_or_else(|| panic!("fixture stream exhausted: {function}, n={n}"))
        };
        let result = match *function {
            "random_pauli" => random_pauli(&mut p, &mut rng),
            "random_pauli_nonidentity" => random_pauli_nonidentity(&mut p, &mut rng),
            other => panic!("unknown function {other}"),
        };
        if let Some(identity) = expected.strip_prefix("ERR|") {
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "rng", .. })
            ));
            assert_eq!(render(&p), identity, "{cells:?}");
        } else {
            result.expect("sample");
            assert_eq!(render(&p), *expected, "{cells:?}");
        }
        assert!(stream.next().is_none(), "unused words: {cells:?}");
    }
}

fn splitmix(seed: u64) -> impl FnMut() -> u64 {
    let mut state = seed;
    move || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

fn chi_squared(counts: &[u32]) -> f64 {
    let bins = u32::try_from(counts.len()).expect("bin count");
    let expected = f64::from(counts.iter().sum::<u32>()) / f64::from(bins);
    counts
        .iter()
        .map(|&count| {
            let delta = f64::from(count) - expected;
            delta * delta / expected
        })
        .sum()
}

fn uniformity(n: usize, samples: usize, nonidentity: bool, df: usize) {
    let outcomes = 4usize.pow(u32::try_from(n).expect("small n"));
    let bins = if nonidentity {
        2 * (outcomes - 1)
    } else {
        2 * outcomes
    };
    let mut counts = vec![0u32; bins];
    let mut x = vec![0u64; words(n)];
    let mut z = vec![0u64; words(n)];
    let mut p = Pauli::identity(n, &mut x[..], &mut z[..]).expect("identity");
    let mut rng = splitmix(0x5041_554c_4900_0000 + n as u64 + u64::from(nonidentity));
    for _ in 0..samples {
        if nonidentity {
            random_pauli_nonidentity(&mut p, &mut rng).expect("sample");
        } else {
            random_pauli(&mut p, &mut rng).expect("sample");
        }
        assert!(p.phase().is_real());
        let mut index = 0usize;
        for q in 0..n {
            let mask = 1u64 << (q % 64);
            let xbit = usize::from(p.x()[q / 64] & mask != 0);
            let zbit = usize::from(p.z()[q / 64] & mask != 0);
            index |= (xbit | (zbit << 1)) << (2 * q);
        }
        index = 2 * index + usize::from(p.phase() == Phase::MINUS_ONE);
        if nonidentity {
            // Remove the two identity phase bins while keeping every other outcome unique.
            let identity = index / 2 == 0;
            assert!(!identity);
            index -= 2;
        }
        counts[index] += 1;
    }
    let key = format!("{n}-{}", if nonidentity { "nonidentity" } else { "all" });
    let quantile = DATA
        .lines()
        .find_map(|line| {
            let fields: Vec<_> = line.strip_prefix("# quantile\t")?.split('\t').collect();
            (fields[0] == df.to_string()).then(|| fields[1].parse::<f64>().expect("quantile"))
        })
        .unwrap_or_else(|| panic!("missing quantile for df={df}, case={key}"));
    assert!(
        chi_squared(&counts) < quantile,
        "{key}: chi-squared {}, limit {quantile}",
        chi_squared(&counts)
    );
}

#[test]
fn splitmix_samples_pass_chi_squared_limits() {
    for (n, samples) in [(1, 8_000), (2, 32_000)] {
        let outcomes = 4usize.pow(u32::try_from(n).expect("small n"));
        uniformity(n, samples, false, 2 * outcomes - 1);
        uniformity(n, samples, true, 2 * (outcomes - 1) - 1);
    }
}

#[test]
fn fixture_contains_each_size_and_both_modes() {
    let mut seen = HashMap::new();
    for cells in fields() {
        *seen
            .entry((cells[0].to_string(), cells[1].to_string()))
            .or_insert(0usize) += 1;
    }
    for n in [1, 2, 3, 63, 64, 65, 129] {
        assert!(seen.contains_key(&("random_pauli".into(), n.to_string())));
        assert!(seen.contains_key(&("random_pauli_nonidentity".into(), n.to_string())));
    }
}
