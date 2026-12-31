//! The fixture reader and the replay helpers, shared by every test file (`mod common;`).
//!
//! - [`Table`] and [`Row`]: a fixture file of `tests/fixtures/` and one of its data rows.
//! - [`OwnedPauli`], [`OwnedTableau`]: test storage made from the text form of the fixtures by
//!   a parser of this file (it does not call the parse functions of the crate), and
//!   [`pauli_text`], [`tableau_text`]: the text form of a result, written here.
//! - [`parse_gate`], [`parse_circuit`]: the gate text of the fixtures.
//! - [`replay`]: runs a function on the selected rows of a fixture file and compares its text
//!   result with a column; `ERROR` in that column means the function must return an `Err`.
//!   It collects every failed row and panics at the end with the text `failed rows` and the
//!   list. `tests/replay_guard.rs` proves that it rejects wrong results.
//!
//! The values of the fixtures are exact: the comparison is the equality of the text forms.
//! Items here are used by some test files and not by others. The module test exercises the
//! shared helpers even when the including test uses only a subset.

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use ricemath_pauli::{Error, Gate, Pauli, Phase, Tableau};

// Test failures stay catchable by replay_guard; the report executable reports errors and exits.
fn fail(message: &str) -> ! {
    #[cfg(test)]
    std::panic::panic_any(message.to_owned());
    #[cfg(not(test))]
    {
        let _ = writeln!(std::io::stderr(), "{message}");
        std::process::exit(1);
    }
}

/// The marker of a row whose function must return an error.
pub(crate) const ERROR: &str = "ERROR";

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/<name>`.
    pub(crate) fn read(name: &str) -> Self {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text =
            fs::read_to_string(&path).unwrap_or_else(|e| fail(&format!("{}: {e}", path.display())));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| fail(&format!("{name}: no column line")))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| fail(&format!("{}: no column {column}", self.name)))
    }

    /// The rows as [`Row`] values.
    pub(crate) fn each(&self) -> impl Iterator<Item = Row<'_>> {
        self.rows.iter().map(|cells| Row { table: self, cells })
    }
}

/// One data row of a [`Table`].
pub(crate) struct Row<'a> {
    table: &'a Table,
    cells: &'a [String],
}

impl<'a> Row<'a> {
    /// The text of a column.
    pub(crate) fn get(&self, column: &str) -> &'a str {
        self.cells
            .get(self.table.col(column))
            .unwrap_or_else(|| fail(&format!("{}: missing cell for {column}", self.table.name)))
    }

    /// A column as an unsigned integer.
    pub(crate) fn usize(&self, column: &str) -> usize {
        let v = self.get(column);
        v.parse().unwrap_or_else(|_| {
            fail(&format!(
                "{}: {column} = {v:?} is not a number",
                self.table.name
            ))
        })
    }

    /// A column as a Pauli string.
    pub(crate) fn pauli(&self, column: &str) -> OwnedPauli {
        OwnedPauli::parse(self.get(column))
    }

    /// A column as a tableau (not checked: the rows of `symplectic = false` are kept as they are).
    pub(crate) fn tableau(&self, column: &str) -> OwnedTableau {
        OwnedTableau::parse(self.get(column))
    }

    /// A column as one gate.
    pub(crate) fn gate(&self, column: &str) -> Gate {
        parse_gate(self.get(column))
    }

    /// A column as a gate list (`-` is empty).
    pub(crate) fn circuit(&self, column: &str) -> Vec<Gate> {
        parse_circuit(self.get(column))
    }

    /// `false` when a number of the row is larger than `usize::MAX` on this system: such a row
    /// is not possible here and the replay counts it as not possible.
    pub(crate) fn fits(&self) -> bool {
        self.cells.iter().all(|cell| {
            cell.split(|c: char| !c.is_ascii_digit())
                .filter(|run| !run.is_empty())
                .all(|run| run.parse::<usize>().is_ok())
        })
    }

    /// The whole row, for a failure message.
    pub(crate) fn line(&self) -> String {
        let mut s = self.cells.join(" | ");
        if s.len() > 300 {
            s.truncate(300);
            s.push_str(" ...");
        }
        s
    }
}

/// The phase of a sign text.
fn phase_of(sign: &str) -> Phase {
    match sign {
        "+" => Phase::ONE,
        "+i" => Phase::I,
        "-" => Phase::MINUS_ONE,
        "-i" => Phase::MINUS_I,
        _ => fail(&format!("bad sign {sign:?}")),
    }
}

/// The sign text of a phase.
fn sign_of(p: Phase) -> &'static str {
    match p.exponent() {
        0 => "+",
        1 => "+i",
        2 => "-",
        _ => "-i",
    }
}

/// A Pauli string on vectors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OwnedPauli {
    pub n: usize,
    pub phase: Phase,
    pub x: Vec<u64>,
    pub z: Vec<u64>,
}

impl OwnedPauli {
    /// From the fixture text: a sign `+`, `-`, `+i` or `-i`, then the letters, qubit 0 first.
    pub(crate) fn parse(text: &str) -> Self {
        let cut = text
            .find(|c: char| "IXYZ".contains(c))
            .unwrap_or_else(|| fail(&format!("no letter in {text:?}")));
        let (sign, letters) = text.split_at(cut);
        let n = letters.len();
        let mut p = Self::identity(n);
        p.phase = phase_of(sign);
        for (q, c) in letters.chars().enumerate() {
            let (x, z) = match c {
                'I' => (0, 0),
                'X' => (1, 0),
                'Y' => (1, 1),
                'Z' => (0, 1),
                _ => fail(&format!("bad letter in {text:?}")),
            };
            *p.x.get_mut(q / 64)
                .unwrap_or_else(|| fail("missing x word")) |= x << (q % 64);
            *p.z.get_mut(q / 64)
                .unwrap_or_else(|| fail("missing z word")) |= z << (q % 64);
        }
        p
    }

    /// The identity `+I...I` of `n` qubits.
    pub(crate) fn identity(n: usize) -> Self {
        let w = n.div_ceil(64);
        Self {
            n,
            phase: Phase::ONE,
            x: vec![0; w],
            z: vec![0; w],
        }
    }

    /// A view for a function of the crate.
    pub(crate) fn view(&self) -> Pauli<&[u64]> {
        Pauli::new(self.n, self.phase, &self.x[..], &self.z[..])
            .unwrap_or_else(|e| fail(&format!("valid test Pauli: {e}")))
    }

    /// A view to write to.
    pub(crate) fn view_mut(&mut self) -> Pauli<&mut [u64]> {
        Pauli::new(self.n, self.phase, &mut self.x[..], &mut self.z[..])
            .unwrap_or_else(|e| fail(&format!("valid test Pauli: {e}")))
    }
}

/// The fixture text of a Pauli string (written here from its words, not by the crate).
pub(crate) fn pauli_text<S: AsRef<[u64]>>(p: &Pauli<S>) -> String {
    let mut s = String::from(sign_of(p.phase()));
    for q in 0..p.n() {
        let x = (p.x().get(q / 64).unwrap_or_else(|| fail("missing x word")) >> (q % 64)) & 1;
        let z = (p.z().get(q / 64).unwrap_or_else(|| fail("missing z word")) >> (q % 64)) & 1;
        let letter = usize::try_from(x + 2 * z)
            .ok()
            .and_then(|i| ['I', 'X', 'Z', 'Y'].get(i).copied())
            .unwrap_or_else(|| fail("invalid letter bits"));
        s.push(letter);
    }
    s
}

/// A tableau on vectors (the storage layout of `src/tableau.rs`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OwnedTableau {
    pub n: usize,
    pub bits: Vec<u64>,
    pub signs: Vec<u64>,
}

impl OwnedTableau {
    /// From the fixture text: `2n` rows separated by `,`, each a sign `+` or `-` and `n` letters.
    pub(crate) fn parse(text: &str) -> Self {
        let rows: Vec<OwnedPauli> = text.split(',').map(OwnedPauli::parse).collect();
        let n = rows.first().unwrap_or_else(|| fail("empty tableau")).n;
        assert_eq!(rows.len(), 2 * n, "{text:?}: not 2n rows");
        let w = n.div_ceil(64);
        let mut t = Self {
            n,
            bits: vec![0; 4 * n * w],
            signs: vec![0; (2 * n).div_ceil(64)],
        };
        for (r, p) in rows.iter().enumerate() {
            assert_eq!(p.n, n, "{text:?}: rows of different lengths");
            t.bits
                .get_mut(2 * w * r..2 * w * r + w)
                .unwrap_or_else(|| fail("missing tableau x words"))
                .copy_from_slice(&p.x);
            t.bits
                .get_mut(2 * w * r + w..2 * w * (r + 1))
                .unwrap_or_else(|| fail("missing tableau z words"))
                .copy_from_slice(&p.z);
            let minus = match p.phase.exponent() {
                0 => 0,
                2 => 1,
                _ => fail(&format!("{text:?}: a row with phase +-i")),
            };
            *t.signs
                .get_mut(r / 64)
                .unwrap_or_else(|| fail("missing sign word")) |= minus << (r % 64);
        }
        t
    }

    /// The identity tableau of `n` qubits, built here.
    pub(crate) fn identity(n: usize) -> Self {
        let rows: Vec<String> = (0..2 * n)
            .map(|r| {
                let letter = if r < n { 'X' } else { 'Z' };
                let mut s = String::from("+");
                s.extend((0..n).map(|q| if q == r % n { letter } else { 'I' }));
                s
            })
            .collect();
        Self::parse(&rows.join(","))
    }

    /// A view for a function of the crate (`Tableau::new`: checks the symplectic rule).
    pub(crate) fn view(&self) -> Result<Tableau<&[u64]>, Error> {
        Tableau::new(self.n, &self.bits[..], &self.signs[..])
    }

    /// A view to write to.
    pub(crate) fn view_mut(&mut self) -> Result<Tableau<&mut [u64]>, Error> {
        Tableau::new(self.n, &mut self.bits[..], &mut self.signs[..])
    }
}

/// The fixture text of a tableau (written here from its rows).
pub(crate) fn tableau_text<S: AsRef<[u64]>>(t: &Tableau<S>) -> String {
    let rows: Vec<String> = (0..2 * t.n())
        .map(|r| {
            pauli_text(
                &t.row(r)
                    .unwrap_or_else(|e| fail(&format!("row index: {e}"))),
            )
        })
        .collect();
    rows.join(",")
}

/// One gate from its text: `H 0`, `S 0`, `SDG 0`, `X 0`, `Y 0`, `Z 0`, `CX 0 1`, `CZ 0 1`,
/// `SWAP 0 1`.
pub(crate) fn parse_gate(text: &str) -> Gate {
    let f: Vec<&str> = text.split(' ').collect();
    let q = |i: usize| -> usize {
        f.get(i)
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| fail(&format!("bad gate {text:?}")))
    };
    match f.first().copied().unwrap_or("") {
        "H" => Gate::H(q(1)),
        "S" => Gate::S(q(1)),
        "SDG" => Gate::SDag(q(1)),
        "X" => Gate::X(q(1)),
        "Y" => Gate::Y(q(1)),
        "Z" => Gate::Z(q(1)),
        "CX" => Gate::Cx(q(1), q(2)),
        "CZ" => Gate::Cz(q(1), q(2)),
        "SWAP" => Gate::Swap(q(1), q(2)),
        _ => fail(&format!("bad gate {text:?}")),
    }
}

/// A gate list from its text: gates separated by `;`, `-` for an empty list.
pub(crate) fn parse_circuit(text: &str) -> Vec<Gate> {
    if text == "-" {
        Vec::new()
    } else {
        text.split(';').map(parse_gate).collect()
    }
}

/// The selector of the rows whose column `function` is `name`.
pub(crate) fn function(name: &str) -> impl Fn(&Row<'_>) -> bool + '_ {
    move |r| r.get("function") == name
}

/// The selector of the rows of `gates.tsv` whose gate name is one of `names`.
pub(crate) fn gate_named<'a>(names: &'a [&'a str]) -> impl Fn(&Row<'_>) -> bool + 'a {
    move |r| names.contains(&r.get("gate").split(' ').next().unwrap_or(""))
}

/// The selector of every row.
pub(crate) fn all(_: &Row<'_>) -> bool {
    true
}

/// The counts of a replay: the selected rows and the rows that expect an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Report {
    pub rows: usize,
    pub error_rows: usize,
    /// Rows with a number larger than `usize::MAX` on this system (not run, not counted in `rows`).
    pub not_possible: usize,
}

/// Runs `f` on each row of `tests/fixtures/<file>` that `keep` selects and compares its result
/// with the column `expected`: `Ok(text)` must equal the column, and an `ERROR` column needs an
/// `Err`. Panics with `failed rows` and the list when a row fails, and when no row is selected.
pub(crate) fn replay<K, F>(file: &str, keep: K, expected: &str, mut f: F) -> Report
where
    K: Fn(&Row<'_>) -> bool,
    F: FnMut(&Row<'_>) -> Result<String, Error>,
{
    let t = Table::read(file);
    let mut report = Report {
        rows: 0,
        error_rows: 0,
        not_possible: 0,
    };
    let mut failed = Vec::new();
    for row in t.each().filter(|r| keep(r)) {
        if !row.fits() {
            report.not_possible += 1;
            continue;
        }
        report.rows += 1;
        let want = row.get(expected);
        let got = f(&row);
        let ok = if want == ERROR {
            report.error_rows += 1;
            got.is_err()
        } else {
            got.as_deref() == Ok(want)
        };
        if !ok {
            let mut g = format!("{got:?}");
            g.truncate(200);
            failed.push(format!("{} => {g}", row.line()));
        }
    }
    assert!(report.rows > 0, "{file}: no row selected");
    let _ = writeln!(
        std::io::stderr(),
        "replay {file}: {} rows, {} error rows, {} failed",
        report.rows,
        report.error_rows,
        failed.len()
    );
    if !failed.is_empty() {
        let n = failed.len();
        failed.truncate(20);
        fail(&format!(
            "{file}: failed rows: {n} of {}\n{}",
            report.rows,
            failed.join("\n")
        ));
    }
    report
}

#[test]
fn fixture_helpers_round_trip_and_select_rows() {
    let p = OwnedPauli::parse("-iXYZI");
    assert_eq!(pauli_text(&p.view()), "-iXYZI");
    let mut copy = p.clone();
    assert_eq!(pauli_text(&copy.view_mut()), "-iXYZI");
    let mut t = OwnedTableau::identity(1);
    assert_eq!(tableau_text(&t.view().unwrap()), "+X,+Z");
    assert_eq!(tableau_text(&t.view_mut().unwrap()), "+X,+Z");
    let gates = Table::read("gates.tsv");
    let row = gates.each().find(gate_named(&["H"])).unwrap();
    assert!(all(&row));
    assert!(matches!(row.gate("gate"), Gate::H(_)));
    let _ = row.tableau("tableau");
    assert_ne!(row.line(), "");
    let circuits = Table::read("tableaux.tsv");
    let row = circuits
        .each()
        .find(|r| r.get("id").starts_with('c'))
        .unwrap();
    assert!(row.usize("n") > 0);
    let _ = row.circuit("circuit");
    let paulis = Table::read("paulis.tsv");
    let row = paulis.each().find(function("product")).unwrap();
    let _ = row.pauli("a");
    let report = replay("sizes.tsv", function("words"), "o", |r| {
        Ok(r.usize("n").div_ceil(64).to_string())
    });
    assert!(report.rows > 0);
    assert_eq!(report.error_rows, 0);
    assert_eq!(parse_circuit("-"), []);
}
