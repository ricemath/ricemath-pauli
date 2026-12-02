//! Exact circuit replay and conjugation properties for Pauli-to-Z synthesis.
use ricemath_pauli::synthesis::{pauli_to_z_bound, pauli_to_z_circuit};
use ricemath_pauli::{Error, Gate, Letter, Pauli, Phase, Tableau, words};

fn circuit_text(gates: &[Gate]) -> String {
    let text: Vec<_> = gates
        .iter()
        .map(|g| match g {
            Gate::H(q) => format!("H {q}"),
            Gate::SDag(q) => format!("SDG {q}"),
            Gate::X(q) => format!("X {q}"),
            Gate::Cx(a, b) => format!("CX {a} {b}"),
            _ => panic!("unexpected gate"),
        })
        .collect();
    if text.is_empty() {
        "-".into()
    } else {
        text.join(";")
    }
}

#[test]
fn reference_rows_and_route_p() {
    let mut routes = String::new();
    for line in include_str!("data/pauli_to_z.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let cells: Vec<_> = line.split('\t').collect();
        let [function, n, input, output, route] = cells.as_slice() else {
            panic!("bad row")
        };
        let n: usize = n.parse().unwrap();
        routes.push_str(route);
        if *function == "pauli_to_z_bound" {
            let result = pauli_to_z_bound(n);
            if *output == "ERROR" {
                assert!(matches!(result, Err(Error::InvalidInput { name: "n", .. })));
            } else {
                assert_eq!(result.unwrap().to_string(), *output);
            }
            continue;
        }
        assert_eq!(*function, "pauli_to_z_circuit");
        let (mut x, mut z) = (vec![0; words(n)], vec![0; words(n)]);
        let p = ricemath_pauli::parse_pauli(input, &mut x, &mut z).unwrap();
        let mut gates = vec![Gate::Y(0); pauli_to_z_bound(n).unwrap()];
        let result = pauli_to_z_circuit(&p, &mut gates);
        if *output == "ERROR" {
            assert!(matches!(result, Err(Error::InvalidInput { name: "p", .. })));
            assert!(gates.iter().all(|g| *g == Gate::Y(0)));
            continue;
        }
        let (m, target) = result.unwrap();
        assert_eq!(
            format!("{}|{target}", circuit_text(&gates[..m])),
            *output,
            "{line}"
        );
        assert!(m <= 3 * ricemath_pauli::weight(&p));
        assert_eq!(Some(target), ricemath_pauli::support(&p).next());
        assert!(gates[m..].iter().all(|g| *g == Gate::Y(0)));
        let mut t = Tableau::identity(
            n,
            vec![0; ricemath_pauli::tableau_bits_len(n).unwrap()],
            vec![0; ricemath_pauli::tableau_signs_len(n).unwrap()],
        )
        .unwrap();
        ricemath_pauli::apply_circuit(&mut t, &gates[..m]).unwrap();
        let mut out = Pauli::identity(n, vec![0; words(n)], vec![0; words(n)]).unwrap();
        ricemath_pauli::conjugate(&t, &p, &mut out).unwrap();
        assert_eq!(out.phase(), Phase::ONE);
        for q in 0..n {
            assert_eq!(
                out.letter(q).unwrap(),
                if q == target { Letter::Z } else { Letter::I }
            );
        }
        let needed = 3 * ricemath_pauli::weight(&p);
        let mut short = vec![Gate::Y(0); needed - 1];
        assert_eq!(
            pauli_to_z_circuit(&p, &mut short),
            Err(Error::BufferTooSmall {
                needed,
                found: needed - 1
            })
        );
        assert!(short.iter().all(|g| *g == Gate::Y(0)));
    }
    assert!(['O', 'S', 'M'].iter().all(|&r| routes.contains(r)));
}

#[test]
fn validation_precedes_buffer_check() {
    for phase in [Phase::ONE, Phase::MINUS_ONE, Phase::I, Phase::MINUS_I] {
        for x in [0, 1] {
            let p = Pauli::new(1, phase, [x], [0]).unwrap();
            let result = pauli_to_z_circuit(&p, &mut []);
            if x == 0 || phase.exponent() % 2 == 1 {
                assert!(matches!(result, Err(Error::InvalidInput { name: "p", .. })));
            } else {
                assert_eq!(
                    result,
                    Err(Error::BufferTooSmall {
                        needed: 3,
                        found: 0
                    })
                );
            }
        }
    }
}
