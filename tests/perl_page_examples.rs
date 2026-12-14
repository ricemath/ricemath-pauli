//! Replay of the examples of docs/perl.md through the Rust crate. Each page example is read from the
//! page by its id; the printed result of the page must equal the result of the Rust call.
//! The ignored test `print_perl_page_results` prints all results, to write the page.
use core::fmt::Write;
use ricemath_pauli::text::{parse_pauli, write_pauli};
use ricemath_pauli::{Gate, parse_tableau, write_tableau};

macro_rules! tt {
    ($t:ident, $s:expr, $n:expr) => {
        let mut bits = [0u64; 12];
        let mut signs = [0u64; 1];
        let mut $t = parse_tableau($s, &mut bits[..4 * $n], &mut signs[..]).unwrap();
        let _ = &mut $t;
    };
}
macro_rules! pp {
    ($p:ident, $s:expr) => {
        let (mut xs, mut zs) = ([0u64; 1], [0u64; 1]);
        let $p = parse_pauli($s, &mut xs, &mut zs).unwrap();
    };
}
macro_rules! ppm {
    ($p:ident, $s:expr) => {
        let (mut xs, mut zs) = ([0u64; 1], [0u64; 1]);
        let mut $p = parse_pauli($s, &mut xs, &mut zs).unwrap();
    };
}

fn tw<S: AsRef<[u64]>>(t: &ricemath_pauli::Tableau<S>) -> String {
    let mut s = String::new();
    write_tableau(t, &mut s).unwrap();
    s
}

fn pw<S: AsRef<[u64]>>(p: &ricemath_pauli::Pauli<S>) -> String {
    let mut s = String::new();
    write_pauli(p, &mut s).unwrap();
    s
}

/// Gate list as `kind:first-qubit` words, the form that the Perl examples print.
fn gl(gates: &[Gate]) -> String {
    let v: Vec<String> = gates
        .iter()
        .map(|g| {
            let (k, a) = match *g {
                Gate::H(a) => (0, a),
                Gate::S(a) => (1, a),
                Gate::SDag(a) => (2, a),
                Gate::X(a) => (3, a),
                Gate::Y(a) => (4, a),
                Gate::Z(a) => (5, a),
                Gate::Cx(a, _) => (6, a),
                Gate::Cz(a, _) => (7, a),
                Gate::Swap(a, _) => (8, a),
                _ => (99, 0),
            };
            format!("{k}:{a}")
        })
        .collect();
    v.join(" ")
}

type Examples = Vec<(&'static str, String)>;

fn examples_0(all: &mut Examples) {
    all.push(("apply_h", {
        let mut o = String::new();
        tt!(t, "+X,+Z", 1);
        ricemath_pauli::single::apply_h(&mut t, 0).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_s", {
        let mut o = String::new();
        tt!(t, "+X,+Z", 1);
        ricemath_pauli::single::apply_s(&mut t, 0).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_s_dag", {
        let mut o = String::new();
        tt!(t, "+X,+Z", 1);
        ricemath_pauli::single::apply_s_dag(&mut t, 0).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_x", {
        let mut o = String::new();
        tt!(t, "+X,+Z", 1);
        ricemath_pauli::single::apply_x(&mut t, 0).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_y", {
        let mut o = String::new();
        tt!(t, "+X,+Z", 1);
        ricemath_pauli::single::apply_y(&mut t, 0).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_z", {
        let mut o = String::new();
        tt!(t, "+X,+Z", 1);
        ricemath_pauli::single::apply_z(&mut t, 0).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_sqrt_x", {
        let mut o = String::new();
        tt!(t, "+X,+Z", 1);
        ricemath_pauli::single::apply_sqrt_x(&mut t, 0).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_sqrt_x_dag", {
        let mut o = String::new();
        tt!(t, "+X,+Z", 1);
        ricemath_pauli::single::apply_sqrt_x_dag(&mut t, 0).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
}

fn examples_1(all: &mut Examples) {
    all.push(("apply_sqrt_y", {
        let mut o = String::new();
        tt!(t, "+X,+Z", 1);
        ricemath_pauli::single::apply_sqrt_y(&mut t, 0).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_sqrt_y_dag", {
        let mut o = String::new();
        tt!(t, "+X,+Z", 1);
        ricemath_pauli::single::apply_sqrt_y_dag(&mut t, 0).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_cx", {
        let mut o = String::new();
        tt!(t, "+XI,+IX,+ZI,+IZ", 2);
        ricemath_pauli::two::apply_cx(&mut t, 0, 1).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_cz", {
        let mut o = String::new();
        tt!(t, "+XI,+IX,+ZI,+IZ", 2);
        ricemath_pauli::two::apply_cz(&mut t, 0, 1).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_swap", {
        let mut o = String::new();
        tt!(t, "+XI,+IX,+ZI,+IZ", 2);
        ricemath_pauli::two::apply_swap(&mut t, 0, 1).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_cy", {
        let mut o = String::new();
        tt!(t, "+XI,+IX,+ZI,+IZ", 2);
        ricemath_pauli::two::apply_cy(&mut t, 0, 1).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_iswap", {
        let mut o = String::new();
        tt!(t, "+XI,+IX,+ZI,+IZ", 2);
        ricemath_pauli::two::apply_iswap(&mut t, 0, 1).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_iswap_dag", {
        let mut o = String::new();
        tt!(t, "+XI,+IX,+ZI,+IZ", 2);
        ricemath_pauli::two::apply_iswap_dag(&mut t, 0, 1).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
}

fn examples_2(all: &mut Examples) {
    all.push(("apply_sqrt_xx", {
        let mut o = String::new();
        tt!(t, "+XI,+IX,+ZI,+IZ", 2);
        ricemath_pauli::two::apply_sqrt_xx(&mut t, 0, 1).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_sqrt_xx_dag", {
        let mut o = String::new();
        tt!(t, "+XI,+IX,+ZI,+IZ", 2);
        ricemath_pauli::two::apply_sqrt_xx_dag(&mut t, 0, 1).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_sqrt_yy", {
        let mut o = String::new();
        tt!(t, "+XI,+IX,+ZI,+IZ", 2);
        ricemath_pauli::two::apply_sqrt_yy(&mut t, 0, 1).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_sqrt_yy_dag", {
        let mut o = String::new();
        tt!(t, "+XI,+IX,+ZI,+IZ", 2);
        ricemath_pauli::two::apply_sqrt_yy_dag(&mut t, 0, 1).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_sqrt_zz", {
        let mut o = String::new();
        tt!(t, "+XI,+IX,+ZI,+IZ", 2);
        ricemath_pauli::two::apply_sqrt_zz(&mut t, 0, 1).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_sqrt_zz_dag", {
        let mut o = String::new();
        tt!(t, "+XI,+IX,+ZI,+IZ", 2);
        ricemath_pauli::two::apply_sqrt_zz_dag(&mut t, 0, 1).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("words", {
        let mut o = String::new();
        writeln!(o, "{}", ricemath_pauli::words(130)).unwrap();
        o
    }));
    all.push(("tableau_bits_len", {
        let mut o = String::new();
        writeln!(
            o,
            "{}",
            ricemath_pauli::tableau::tableau_bits_len(3).unwrap()
        )
        .unwrap();
        o
    }));
    all.push(("tableau_signs_len", {
        let mut o = String::new();
        writeln!(
            o,
            "{}",
            ricemath_pauli::tableau::tableau_signs_len(3).unwrap()
        )
        .unwrap();
        o
    }));
}

fn examples_3(all: &mut Examples) {
    all.push(("synthesis_bound", {
        let mut o = String::new();
        writeln!(
            o,
            "{}",
            ricemath_pauli::synthesis::synthesis_bound(3).unwrap()
        )
        .unwrap();
        o
    }));
    all.push(("pauli_to_z_bound", {
        let mut o = String::new();
        writeln!(
            o,
            "{}",
            ricemath_pauli::synthesis::pauli_to_z_bound(3).unwrap()
        )
        .unwrap();
        o
    }));
    all.push(("is_symplectic", {
        let mut o = String::new();
        tt!(t, "+X,+Z", 1);
        writeln!(
            o,
            "{}",
            u8::from(ricemath_pauli::is_symplectic(1, t.bits()).unwrap())
        )
        .unwrap();
        o
    }));
    all.push(("weight", {
        let mut o = String::new();
        pp!(p, "+XZI");
        writeln!(o, "{}", ricemath_pauli::weight(&p)).unwrap();
        o
    }));
    all.push(("support", {
        let mut o = String::new();
        pp!(p, "+XZI");
        let v: Vec<String> = ricemath_pauli::support(&p).map(|q| q.to_string()).collect();
        o += &v.join(" ");
        o += "\n";
        o
    }));
    all.push(("product", {
        let mut o = String::new();
        pp!(a, "+XZ");
        pp!(b, "+ZZ");
        ppm!(out, "+II");
        ricemath_pauli::product(&a, &b, &mut out).unwrap();
        o += &pw(&out);
        o += "\n";
        o
    }));
    all.push(("commutes", {
        let mut o = String::new();
        pp!(a, "+XZ");
        pp!(b, "+ZX");
        writeln!(o, "{}", u8::from(ricemath_pauli::commutes(&a, &b).unwrap())).unwrap();
        o
    }));
    all.push(("symplectic_inner_product", {
        let mut o = String::new();
        pp!(a, "+XZ");
        pp!(b, "+ZX");
        writeln!(
            o,
            "{}",
            ricemath_pauli::symplectic_inner_product(&a, &b).unwrap()
        )
        .unwrap();
        o
    }));
}

fn examples_4(all: &mut Examples) {
    all.push(("parse_pauli", {
        let mut o = String::new();
        pp!(p, "-iXYZ");
        writeln!(
            o,
            "{} {} {} {}",
            p.n(),
            p.phase().exponent(),
            p.x()[0],
            p.z()[0]
        )
        .unwrap();
        o
    }));
    all.push(("write_pauli", {
        let mut o = String::new();
        pp!(p, "+iXYZI");
        o += &pw(&p);
        o += "\n";
        o
    }));
    all.push(("parse_pauli_sparse", {
        let mut o = String::new();
        let (mut x, mut z) = ([0u64; 2], [0u64; 2]);
        let p = ricemath_pauli::text::parse_pauli_sparse("-iX0*Y64", 65, &mut x, &mut z).unwrap();
        writeln!(
            o,
            "{} {} {} {} {}",
            p.n(),
            p.phase().exponent(),
            p.x()[0],
            p.x()[1],
            p.z()[1]
        )
        .unwrap();
        o
    }));
    all.push(("write_pauli_sparse", {
        let mut o = String::new();
        pp!(p, "+iXIZ");
        let mut s = String::new();
        ricemath_pauli::text::write_pauli_sparse(&p, &mut s).unwrap();
        o += &s;
        o += "\n";
        o
    }));
    all.push(("parse_pauli_reversed", {
        let mut o = String::new();
        let (mut x, mut z) = ([0u64; 1], [0u64; 1]);
        let p = ricemath_pauli::text::parse_pauli_reversed("-XZI", &mut x, &mut z).unwrap();
        o += &pw(&p);
        o += "\n";
        o
    }));
    all.push(("write_pauli_reversed", {
        let mut o = String::new();
        pp!(p, "-XZI");
        let mut s = String::new();
        ricemath_pauli::text::write_pauli_reversed(&p, &mut s).unwrap();
        o += &s;
        o += "\n";
        o
    }));
    all.push(("parse_tableau", {
        let mut o = String::new();
        tt!(t, "+Z,+X", 1);
        writeln!(o, "{} {}", t.n(), tw(&t)).unwrap();
        o
    }));
}

fn examples_5(all: &mut Examples) {
    all.push(("write_tableau", {
        let mut o = String::new();
        tt!(t, "+XI,+IX,+ZI,+IZ", 2);
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_gate", {
        let mut o = String::new();
        tt!(t, "+X,+Z", 1);
        ricemath_pauli::apply_gate(&mut t, Gate::H(0)).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("apply_circuit", {
        let mut o = String::new();
        tt!(t, "+XI,+IX,+ZI,+IZ", 2);
        ricemath_pauli::apply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)]).unwrap();
        o += &tw(&t);
        o += "\n";
        o
    }));
    all.push(("conjugate", {
        let mut o = String::new();
        tt!(t, "+Z,+X", 1);
        pp!(p, "+X");
        ppm!(out, "+I");
        ricemath_pauli::conjugate(&t, &p, &mut out).unwrap();
        o += &pw(&out);
        o += "\n";
        o
    }));
    all.push(("compose", {
        let mut o = String::new();
        tt!(f, "+Z,+X", 1);
        tt!(s, "+Y,+Z", 1);
        tt!(out, "+X,+Z", 1);
        ricemath_pauli::compose(&f, &s, &mut out).unwrap();
        o += &tw(&out);
        o += "\n";
        o
    }));
    all.push(("inverse", {
        let mut o = String::new();
        tt!(t, "+Y,+Z", 1);
        tt!(out, "+X,+Z", 1);
        ricemath_pauli::inverse(&t, &mut out).unwrap();
        o += &tw(&out);
        o += "\n";
        o
    }));
    all.push(("conjugate_inverse", {
        let mut o = String::new();
        tt!(t, "+Y,+Z", 1);
        pp!(p, "+X");
        ppm!(out, "+I");
        let mut work = [0u64; 2];
        ricemath_pauli::inverse::conjugate_inverse(&t, &p, &mut out, &mut work).unwrap();
        o += &pw(&out);
        o += "\n";
        o
    }));
}

fn examples_6(all: &mut Examples) {
    all.push(("random_clifford", {
        let mut o = String::new();
        // xorshift64: the Perl page example uses the same three shifts.
        let mut s = 88_172_645_463_325_252u64;
        let mut rng = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        tt!(out, "+X,+Z", 1);
        ricemath_pauli::random_clifford(&mut out, &mut rng).unwrap();
        o += &tw(&out);
        o += "\n";
        o
    }));
    all.push(("random_pauli", {
        let mut o = String::new();
        // xorshift64: the Perl page example uses the same three shifts.
        let mut s = 88_172_645_463_325_252u64;
        let mut rng = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        ppm!(out, "+III");
        ricemath_pauli::random::random_pauli(&mut out, &mut rng).unwrap();
        o += &pw(&out);
        o += "\n";
        o
    }));
    all.push(("random_pauli_nonidentity", {
        let mut o = String::new();
        // xorshift64: the Perl page example uses the same three shifts.
        let mut s = 88_172_645_463_325_252u64;
        let mut rng = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        ppm!(out, "+III");
        ricemath_pauli::random::random_pauli_nonidentity(&mut out, &mut rng).unwrap();
        o += &pw(&out);
        o += "\n";
        o
    }));
    all.push(("invert_circuit", {
        let mut o = String::new();
        let g = [Gate::S(0), Gate::Cx(0, 1)];
        let mut out = [Gate::H(0); 2];
        ricemath_pauli::circuit::invert_circuit(2, &g, &mut out).unwrap();
        o += &gl(&out);
        o += "\n";
        o
    }));
    all.push(("cancel_inverse_pairs", {
        let mut o = String::new();
        let mut g = [Gate::H(0), Gate::H(0), Gate::S(0)];
        let c = ricemath_pauli::circuit::cancel_inverse_pairs(1, &mut g).unwrap();
        writeln!(o, "{} {}", c, gl(&g[..c])).unwrap();
        o
    }));
}

fn examples_7(all: &mut Examples) {
    all.push(("propagate_pauli", {
        let mut o = String::new();
        ppm!(p, "+X");
        ricemath_pauli::circuit::propagate_pauli(&[Gate::H(0)], &mut p).unwrap();
        o += &pw(&p);
        o += "\n";
        o
    }));
    all.push(("propagate_pauli_back", {
        let mut o = String::new();
        ppm!(p, "+X");
        ricemath_pauli::circuit::propagate_pauli_back(&[Gate::H(0)], &mut p).unwrap();
        o += &pw(&p);
        o += "\n";
        o
    }));
    all.push(("synthesize", {
        let mut o = String::new();
        tt!(t, "+Z,+X", 1);
        tt!(work, "+X,+Z", 1);
        let mut g = [Gate::H(0); 6];
        let c = ricemath_pauli::synthesize(&t, &mut work, &mut g).unwrap();
        writeln!(o, "{} {}", c, gl(&g[..c])).unwrap();
        o
    }));
    all.push(("pauli_to_z_circuit", {
        let mut o = String::new();
        pp!(p, "+XZ");
        let mut g = [Gate::H(0); 16];
        let (c, tg) = ricemath_pauli::synthesis::pauli_to_z_circuit(&p, &mut g).unwrap();
        writeln!(o, "{} {} {}", c, tg, gl(&g[..c])).unwrap();
        o
    }));
}

fn examples() -> Examples {
    let mut all = Vec::new();
    examples_0(&mut all);
    examples_1(&mut all);
    examples_2(&mut all);
    examples_3(&mut all);
    examples_4(&mut all);
    examples_5(&mut all);
    examples_6(&mut all);
    examples_7(&mut all);
    all
}

/// Return the printed block that follows the example marker of `id`.
fn page_output<'a>(page: &'a str, id: &str) -> &'a str {
    let marker = format!("<!-- example: {id} -->\n\n```perl\n");
    let at = page
        .find(&marker)
        .unwrap_or_else(|| panic!("no example {id} in docs/perl.md"));
    let rest = &page[at + marker.len()..];
    let (_, after) = rest
        .split_once("```\n\n```text\n")
        .unwrap_or_else(|| panic!("no output block for {id}"));
    after.split_once("```").unwrap().0
}

#[test]
fn every_perl_page_example_matches_the_crate() {
    // Given each example id of docs/perl.md, when the call is replayed through the crate,
    // then the printed block of the page equals the result.
    let all = examples();
    let page = std::fs::read_to_string("docs/perl.md").unwrap();
    for (id, o) in &all {
        assert_eq!(page_output(&page, id), o, "example {id}");
    }
}

#[test]
#[ignore = "prints the results of all examples, to write the page"]
fn print_perl_page_results() {
    for (id, o) in examples() {
        print!("=== {id}\n{o}");
    }
}

#[test]
fn perl_page_has_a_section_for_every_replayed_function() {
    // Given the replay table, when the page is read, then each id has a function section.
    let page = std::fs::read_to_string("docs/perl.md").unwrap();
    for (id, _) in examples() {
        assert!(
            page.contains(&format!("\n### `{id}`\n")),
            "no section for {id}"
        );
    }
}
