//! Replay every fixture through the C ABI against separate Rust core calls.
use core::{ffi::c_void, ptr::null_mut};
use ricemath_pauli::{self as r, Error, Gate, Pauli, Tableau};
use ricemath_pauli_capi::*;
use std::io::Write;
type TestResult<T = ()> = Result<T, Box<dyn core::error::Error>>;
macro_rules! c { ($call:expr) => {{
    // SAFETY: Test descriptors own live, disjoint vectors; scalar and detail outputs are exclusive.
    unsafe { $call }
}}; }
#[derive(Debug)]
struct Row {
    names: Vec<&'static str>,
    cells: Vec<&'static str>,
}
#[rustfmt::skip]
impl Row { fn get(&self, name: &str) -> &'static str { self.names.iter().position(|s| *s == name)
    .and_then(|i| self.cells.get(i).copied()).unwrap_or_default() } }
#[rustfmt::skip]
fn rows(text: &'static str) -> Vec<Row> { let mut lines = text.lines().filter(|s| !s.starts_with('#'));
    let names: Vec<_> = lines.next().unwrap_or_default().split('\t').collect();
    lines.map(|s| Row { names: names.clone(), cells: s.split('\t').collect() }).collect() }
#[rustfmt::skip]
fn dirty() -> RmPauliErrorDetail { RmPauliErrorDetail { code: -1, set: u32::MAX, expected: 91, found: 92,
    index: 93, expected_value: 94.0, found_value: 95.0, field: [1; 32], reason: [2; 128] } }
#[rustfmt::skip]
fn zero() -> RmPauliErrorDetail { RmPauliErrorDetail { code: 0, set: 0, expected: 0, found: 0,
    index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] } }
#[rustfmt::skip]
fn check<T>(want: &Result<T, Error>, names: &[&str], mut call: impl FnMut(*mut RmPauliErrorDetail) -> i32) -> bool {
    let mut d = dirty(); let code = call(&raw mut d);
    let expected = want.as_ref().err().map_or(0, |e| error_code(e, names));
    let detail = want.as_ref().err().map_or_else(zero, |e| fault_of(e, names).detail());
    let retry = if want.is_err() { call(null_mut()) == expected } else { true };
    code == expected && d == detail && retry }
#[derive(Debug)]
struct P {
    x: Vec<u64>,
    z: Vec<u64>,
    d: RmPauliString,
}
#[rustfmt::skip]
impl P {
    fn new(n: usize) -> Self { let mut x = vec![0; r::words(n).max(1)]; let mut z = x.clone();
        let d = RmPauliString { n, x: x.as_mut_ptr(), z: z.as_mut_ptr(), phase: 3 }; Self { x, z, d } }
    fn parse(s: &str) -> Self { let mut p = Self::new(s.len());
        assert_eq!(c!(rm_pauli_parse_pauli(s.as_ptr().cast(), s.len(), &raw mut p.d, p.x.len(), null_mut())), 0);
        p }
    fn text(&self) -> TestResult<String> { assert_eq!(self.x.len(),self.z.len()); let mut buf = vec![0u8; self.d.n + 3]; let mut len = usize::MAX;
        assert_eq!(c!(rm_pauli_write_pauli(&raw const self.d, buf.as_mut_ptr().cast(), buf.len(), &raw mut len, null_mut())), 0);
        assert_eq!(buf.get(len), Some(&0)); Ok(String::from_utf8(buf.get(..len).ok_or("Pauli length")?.to_vec())?) }
}
#[derive(Debug)]
struct T {
    bits: Vec<u64>,
    signs: Vec<u64>,
    d: RmPauliTableau,
}
#[rustfmt::skip]
impl T {
    fn new(n: usize) -> TestResult<Self> { let mut bits = vec![0; r::tableau_bits_len(n)?]; let mut signs = vec![0; r::tableau_signs_len(n)?];
        let d = RmPauliTableau { n, bits: bits.as_mut_ptr(), signs: signs.as_mut_ptr() }; Ok(Self { bits, signs, d }) }
    fn parse(s: &str) -> TestResult<Self> { let mut t = Self::new(tableau_n(s).max(1))?;
        assert_eq!(c!(rm_pauli_parse_tableau(s.as_ptr().cast(), s.len(), &raw mut t.d, t.bits.len(), t.signs.len(), null_mut())), 0); Ok(t) }
    fn fresh(&mut self, bits: &[u64], signs: &[u64]) { self.bits = bits.to_vec(); self.signs = signs.to_vec();
        self.d.bits = self.bits.as_mut_ptr(); self.d.signs = self.signs.as_mut_ptr(); }
    fn text(&self) -> TestResult<String> { let mut buf = vec![0u8; 2 * self.d.n * (self.d.n + 2)]; let mut len = usize::MAX;
        assert_eq!(c!(rm_pauli_write_tableau(&raw const self.d, buf.as_mut_ptr().cast(), buf.len(), &raw mut len, null_mut())), 0);
        assert_eq!(buf.get(len), Some(&0)); Ok(String::from_utf8(buf.get(..len).ok_or("tableau length")?.to_vec())?) }
}
#[rustfmt::skip]
fn tableau_n(s: &str) -> usize { s.split(',').next().unwrap_or_default().trim_start_matches(['+', '-']).len() }
#[rustfmt::skip]
fn core_p(s: &str) -> Result<Pauli<Vec<u64>>, Error> { let mut x = vec![0; r::words(s.len()).max(1)]; let mut z = x.clone();
    let p = r::parse_pauli(s, &mut x, &mut z)?; Pauli::new(p.n(), p.phase(), p.x().to_vec(), p.z().to_vec()) }
#[rustfmt::skip]
fn core_t(s: &str) -> Result<Tableau<Vec<u64>>, Error> { let n = tableau_n(s).max(1);
    let mut bits = vec![0; 4 * n * r::words(n)]; let mut signs = vec![0; r::words(2 * n)];
    let t = r::parse_tableau(s, &mut bits, &mut signs)?; Tableau::new(t.n(), t.bits().to_vec(), t.signs().to_vec()) }
#[rustfmt::skip]
fn pt<S: AsRef<[u64]>>(p: &Pauli<S>) -> TestResult<String> { let mut s = String::new(); r::write_pauli(p, &mut s)?; Ok(s) }
#[rustfmt::skip]
fn tt<S: AsRef<[u64]>>(t: &Tableau<S>) -> TestResult<String> { let mut s = String::new(); r::write_tableau(t, &mut s)?; Ok(s) }
#[rustfmt::skip]
fn gate(s: &str) -> TestResult<(Gate, RmPauliGate)> { let mut f = s.split_whitespace(); let name = f.next().ok_or("gate name")?;
    let a = f.next().ok_or("gate qubit")?.parse()?; let b = f.next().unwrap_or("0").parse()?;
    let (kind, g) = match name { "H" => (0, Gate::H(a)), "S" => (1, Gate::S(a)), "SDG" => (2, Gate::SDag(a)),
        "X" => (3, Gate::X(a)), "Y" => (4, Gate::Y(a)), "Z" => (5, Gate::Z(a)), "CX" => (6, Gate::Cx(a,b)),
        "CZ" => (7, Gate::Cz(a,b)), "SWAP" => (8, Gate::Swap(a,b)), _ => return Err("gate name".into()) };
    Ok((g, RmPauliGate { kind, a, b })) }
#[rustfmt::skip]
fn export(g: Gate) -> TestResult<RmPauliGate> { let s = match g { Gate::H(a) => format!("H {a}"), Gate::S(a) => format!("S {a}"),
    Gate::SDag(a) => format!("SDG {a}"), Gate::X(a) => format!("X {a}"), Gate::Y(a) => format!("Y {a}"), Gate::Z(a) => format!("Z {a}"),
    Gate::Cx(a,b) => format!("CX {a} {b}"), Gate::Cz(a,b) => format!("CZ {a} {b}"), Gate::Swap(a,b) => format!("SWAP {a} {b}"),
    _ => return Err("core gate".into()) }; Ok(gate(&s)?.1) }
#[rustfmt::skip]
fn named(t: &mut RmPauliTableau, g: RmPauliGate, d: *mut RmPauliErrorDetail) -> i32 { match g.kind {
    0 => c!(rm_pauli_apply_h(t,g.a,d)), 1 => c!(rm_pauli_apply_s(t,g.a,d)), 2 => c!(rm_pauli_apply_s_dag(t,g.a,d)),
    3 => c!(rm_pauli_apply_x(t,g.a,d)), 4 => c!(rm_pauli_apply_y(t,g.a,d)), 5 => c!(rm_pauli_apply_z(t,g.a,d)),
    6 => c!(rm_pauli_apply_cx(t,g.a,g.b,d)), 7 => c!(rm_pauli_apply_cz(t,g.a,g.b,d)), _ => c!(rm_pauli_apply_swap(t,g.a,g.b,d)) } }
/// `false` when a number of the row is larger than `usize::MAX` on this system.
fn fits(row: &Row) -> bool {
    row.cells.iter().all(|c| {
        c.split(|ch: char| !ch.is_ascii_digit())
            .filter(|d| !d.is_empty())
            .all(|d| d.parse::<usize>().is_ok())
    })
}
#[rustfmt::skip]
fn replay_row(file: &str, row: &Row) -> TestResult<bool> {
    let f = row.get("function"); let a = row.get("a"); let b = row.get("b");
    if file == "sizes" { let n = row.get("n").parse()?; let mut out = usize::MAX;
        let want = match f { "words" => Ok(r::words(n)), "tableau_bits_len" => r::tableau_bits_len(n),
            "tableau_signs_len" => r::tableau_signs_len(n), _ => r::synthesis_bound(n) };
        let ok = check(&want, &["n","out"], |d| match f { "words" => c!(rm_pauli_words(n,&raw mut out,d)),
            "tableau_bits_len" => c!(rm_pauli_tableau_bits_len(n,&raw mut out,d)),
            "tableau_signs_len" => c!(rm_pauli_tableau_signs_len(n,&raw mut out,d)), _ => c!(rm_pauli_synthesis_bound(n,&raw mut out,d)) });
        return Ok(ok && out == *want.as_ref().unwrap_or(&usize::MAX) && (row.get("o") == "ERROR") == want.is_err()); }
    if file == "text" || file == "tableaux" { let s = if file == "text" { row.get("input") } else { row.get("tableau") };
        if f == "parse_pauli" { let want = core_p(s); let mut p = P::new(s.len()); let n = p.d.n;
            let ok = check(&want, &["s","s_len","out","words_len"], |d| { p = P::new(s.len());
                c!(rm_pauli_parse_pauli(s.as_ptr().cast(),s.len(),&raw mut p.d,p.x.len(),d)) });
            return Ok(ok && (row.get("o") == "ERROR") == want.is_err() && match want { Ok(w) => p.text()? == pt(&w)?, Err(_) => p.d.n == n && p.d.phase == 3 }); }
        let want = core_t(s); let mut t = T::new(tableau_n(s).max(1))?; let initial_n = t.d.n; let blank_bits = t.bits.clone(); let blank_signs = t.signs.clone();
        let ok = check(&want, &["s","s_len","out","bits_len","signs_len"], |d| {
            t.fresh(&blank_bits,&blank_signs); t.d.n = initial_n;
            c!(rm_pauli_parse_tableau(s.as_ptr().cast(),s.len(),&raw mut t.d,t.bits.len(),t.signs.len(),d)) });
        if file == "text" { return Ok(ok && (row.get("o") == "ERROR") == want.is_err() && match want { Ok(w) => t.text()? == tt(&w)?, Err(_) => t.d.n == initial_n }); }
        let valid = row.get("symplectic") == "true"; let mut sym = -1;
        let symwant = r::is_symplectic(initial_n, &t.bits);
        let symok = check(&symwant, &["n","bits","bits_len","out"], |d|
            c!(rm_pauli_is_symplectic(initial_n,t.bits.as_ptr(),t.bits.len(),&raw mut sym,d)));
        if !valid { return Ok(ok && symok && want.is_err() && sym == 0); }
        let w = want?; let n = w.n(); let mut wk = T::new(n)?; let mut count = usize::MAX;
        let bound = r::synthesis_bound(n)?; let mut gates = vec![gate("H 0")?.1; bound]; let mut cg = vec![Gate::H(0); bound];
        let mut work = Tableau::identity(n, vec![0; r::tableau_bits_len(n)?], vec![0; r::tableau_signs_len(n)?])?;
        let synthesis = r::synthesize(&w,&mut work,&mut cg);
        let synthesis_ok = check(&synthesis, &["t","work","gates","gates_len","count"], |d|
            c!(rm_pauli_synthesize(&raw const t.d,&raw mut wk.d,gates.as_mut_ptr(),bound,&raw mut count,d)));
        let m = synthesis?; let expected: Vec<_> = cg.iter().take(m).copied().map(export).collect::<TestResult<_>>()?;
        let mut circuit_ok = true;
        if row.get("id").starts_with('c') { let list: Vec<_> = row.get("circuit").split(';').filter(|s| *s != "-").map(gate).collect::<TestResult<_>>()?;
            let rg: Vec<_> = list.iter().map(|g| g.0).collect(); let gg: Vec<_> = list.iter().map(|g| g.1).collect();
            let mut ct = T::new(n)?; let mut rt = Tableau::identity(n,vec![0; r::tableau_bits_len(n)?],vec![0; r::tableau_signs_len(n)?])?;
            let result = r::apply_circuit(&mut rt,&rg);
            circuit_ok = check(&result, &["t","gates","gates_len"], |d| {
                ct.fresh(&vec![0;ct.bits.len()],&vec![0;ct.signs.len()]);
                assert_eq!(c!(rm_pauli_tableau_identity(&raw mut ct.d,null_mut())),0);
                c!(rm_pauli_apply_circuit(&raw mut ct.d,gg.as_ptr(),gg.len(),d)) }) && ct.text()? == tt(&rt)?; }
        return Ok(ok && symok && sym == 1 && synthesis_ok && count == m && gates.get(..count) == Some(expected.as_slice()) && circuit_ok && t.text()? == tt(&w)?); }
    if file == "gates" { let s = row.get("tableau"); let (g,cg) = gate(row.get("gate"))?; let mut rt = core_t(s)?;
        let want = r::apply_gate(&mut rt,g); let mut t = T::parse(s)?;
        let original_bits = t.bits.clone(); let original_signs = t.signs.clone();
        let ok = check(&want, &["t","gate"], |d| { t.fresh(&original_bits,&original_signs);
            c!(rm_pauli_apply_gate(&raw mut t.d,&raw const cg,d)) });
        let mut nt = T::parse(s)?; let names: &[&str] = match cg.kind { 0..=5 => &["t","q"], 6 => &["t","control","target"], _ => &["t","a","b"] };
        let nok = check(&want,names,|d| { nt.fresh(&original_bits,&original_signs); named(&mut nt.d,cg,d) });
        return Ok(ok && nok && (row.get("o") == "ERROR") == want.is_err() && (want.is_err() || (t.text()? == tt(&rt)? && nt.text()? == tt(&rt)?))); }
    if file == "paulis" { let pa = core_p(a)?; let ca = P::parse(a); let mut out = P::new(pa.n());
        if f == "weight" { let want: Result<_,Error> = Ok(r::weight(&pa)); let mut value = usize::MAX;
            return Ok(check(&want,&["p","out"],|d| c!(rm_pauli_weight(&raw const ca.d,&raw mut value,d))) && value == r::weight(&pa)); }
        if f == "support" { let want: Vec<_> = r::support(&pa).collect(); let mut values = vec![usize::MAX; pa.n()]; let mut count = usize::MAX;
            return Ok(check(&Ok::<_,Error>(()),&["p","out","out_len","count"],|d|
                c!(rm_pauli_support(&raw const ca.d,values.as_mut_ptr(),values.len(),&raw mut count,d))) && count == want.len() && values.get(..count) == Some(want.as_slice())); }
        let pb = core_p(b)?; let cb = P::parse(b);
        if f == "product" { let mut rp = Pauli::identity(pa.n(),vec![0;r::words(pa.n())],vec![0;r::words(pa.n())])?;
            let want = r::product(&pa,&pb,&mut rp); let ok = check(&want,&["a","b","out"],|d| c!(rm_pauli_product(&raw const ca.d,&raw const cb.d,&raw mut out.d,d)));
            return Ok(ok && (row.get("o") == "ERROR") == want.is_err() && if want.is_ok() { out.text()? == pt(&rp)? } else { out.d.phase == 3 }); }
        if f == "commutes" { let want = r::commutes(&pa,&pb); let mut value = -1;
            let ok = check(&want,&["a","b","out"],|d| c!(rm_pauli_commutes(&raw const ca.d,&raw const cb.d,&raw mut value,d)));
            return Ok(ok && (row.get("o") == "ERROR") == want.is_err() && value == want.map_or(-1,i32::from)); }
        let want = r::symplectic_inner_product(&pa,&pb); let mut value = u8::MAX;
        return Ok((row.get("o") == "ERROR") == want.is_err() && check(&want,&["a","b","out"],|d| c!(rm_pauli_symplectic_inner_product(&raw const ca.d,&raw const cb.d,&raw mut value,d))) && value == want.unwrap_or(u8::MAX)); }
    let ra = core_t(a)?; let ca = T::parse(a)?;
    if f == "conjugate" { let rb = core_p(b)?; let cb = P::parse(b); let mut out = P::new(rb.n());
        let mut rp = Pauli::identity(rb.n(),vec![0;r::words(rb.n())],vec![0;r::words(rb.n())])?;
        let want = r::conjugate(&ra,&rb,&mut rp); let ok = check(&want,&["t","p","out"],|d| c!(rm_pauli_conjugate(&raw const ca.d,&raw const cb.d,&raw mut out.d,d)));
        return Ok(ok && (row.get("o") == "ERROR") == want.is_err() && if want.is_ok() { out.text()? == pt(&rp)? } else { out.d.phase == 3 }); }
    let n = ra.n(); let mut out = T::new(n)?; let mut rt = Tableau::identity(n,vec![0;r::tableau_bits_len(n)?],vec![0;r::tableau_signs_len(n)?])?;
    let (want,ok) = if f == "compose" { let rb = core_t(b)?; let cb = T::parse(b)?; let want = r::compose(&ra,&rb,&mut rt);
        let ok = check(&want,&["first","second","out"],|d| c!(rm_pauli_compose(&raw const ca.d,&raw const cb.d,&raw mut out.d,d))); (want,ok)
    } else { let want = r::inverse(&ra,&mut rt); let ok = check(&want,&["t","out"],|d| c!(rm_pauli_inverse(&raw const ca.d,&raw mut out.d,d))); (want,ok) };
    Ok(ok && (row.get("o") == "ERROR") == want.is_err() && (want.is_err() || out.text()? == tt(&rt)?))
}
#[rustfmt::skip]
fn splitmix(state: &mut u64) -> u64 { *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15); let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9); z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb); z ^ (z >> 31) }
unsafe extern "C" fn rng(ctx: *mut c_void) -> u64 {
    // SAFETY: Every callback context is an exclusive live u64 for the duration of the call.
    splitmix(unsafe { &mut *ctx.cast::<u64>() })
}
/// Counts of a tableau row: `[valid, invalid, circuit]`.
fn tableau_tally(row: &Row) -> [usize; 3] {
    let valid = row.get("symplectic") == "true";
    [
        usize::from(valid),
        usize::from(!valid),
        usize::from(row.get("id").starts_with('c')),
    ]
}
/// Keeps the first 20 failure lines, each cut to 300 bytes.
fn record_failure(failures: &mut Vec<String>, file: &str, row: &Row) {
    if failures.len() >= 20 {
        return;
    }
    let mut line = format!("{file}.tsv {} {:?}", row.get("function"), row.cells);
    line.truncate(line.len().min(300));
    failures.push(line);
}
/// Checks the row and error counts of each operation in the fixtures.
#[rustfmt::skip]
fn check_counts(counts: &std::collections::BTreeMap<(&str, &str), (usize, usize)>) {
    for (f,n,e) in [("words",13,0),("tableau_bits_len",10,2),("tableau_signs_len",10,2),("synthesis_bound",10,2)] { assert_eq!(counts.get(&("sizes",f)),Some(&(n,e))); }
    for (f,n,e) in [("product",666,3),("commutes",666,3),("symplectic_inner_product",666,3),("weight",733,0),("support",733,0)] { assert_eq!(counts.get(&("paulis",f)),Some(&(n,e))); }
    for (f,n,e) in [("parse_pauli",51,18),("parse_tableau",58,13)] { assert_eq!(counts.get(&("text",f)),Some(&(n,e))); }
    for (f,n,e) in [("conjugate",1300,1),("compose",1490,1),("inverse",839,0)] { assert_eq!(counts.get(&("ops",f)),Some(&(n,e))); }
}
#[test]
#[rustfmt::skip]
fn replay() -> TestResult {
    let files = [("sizes",include_str!("../../tests/fixtures/sizes.tsv"),43), ("paulis",include_str!("../../tests/fixtures/paulis.tsv"),3464),
        ("text",include_str!("../../tests/fixtures/text.tsv"),109), ("gates",include_str!("../../tests/fixtures/gates.tsv"),21476),
        ("ops",include_str!("../../tests/fixtures/ops.tsv"),3629), ("tableaux",include_str!("../../tests/fixtures/tableaux.tsv"),12256)];
    let mut skipped = 0; let mut failures = Vec::new(); let mut valid_count = 0; let mut invalid_count = 0; let mut circuit_count = 0; let mut counts = std::collections::BTreeMap::new();
    for (file,text,count) in files { let rows = rows(text); assert_eq!(rows.len(),count);
        // Write directly: the repository denies print macros, including in tests.
        writeln!(std::io::stdout(), "replay {file}.tsv: {} rows", rows.len())?;
        for row in rows {
            if !fits(&row) { skipped += 1; continue; }
            if file == "tableaux" { let t = tableau_tally(&row); valid_count += t[0]; invalid_count += t[1]; circuit_count += t[2]; }
            let key = (file,row.get("function")); let entry = counts.entry(key).or_insert((0,0)); entry.0 += 1;
            entry.1 += usize::from(row.get("o") == "ERROR");
            if !replay_row(file,&row)? { record_failure(&mut failures, file, &row); }
        }
    }
    writeln!(std::io::stdout(),"operation counts (rows, errors): {counts:?}")?;
    assert_eq!((valid_count,invalid_count,circuit_count),(12124,132,12112));
    writeln!(std::io::stdout(),"tableaux: {valid_count} valid, {invalid_count} invalid, {circuit_count} circuits")?;
    check_counts(&counts);
    // A number larger than `usize::MAX` is not possible on this system: such a row is skipped and
    // counted apart. On 64-bit systems every row runs.
    let gate_rows: usize = counts.iter().filter(|((f,_),_)| *f == "gates").map(|(_,(n,_))| n).sum();
    let gate_errors: usize = counts.iter().filter(|((f,_),_)| *f == "gates").map(|(_,(_,e))| e).sum();
    assert_eq!(gate_rows + skipped, 21476); assert!(gate_errors <= 8);
    if usize::BITS == 64 { assert_eq!((gate_rows, gate_errors, skipped), (21476, 8, 0)); }
    random_replay()?;
    assert!(failures.is_empty(),"{}",failures.join("\n")); Ok(())
}

#[rustfmt::skip]
fn random_replay() -> TestResult {
    for n in 1..=4 { for seed in 0..10 { let mut state = seed; let mut core_state = seed; let mut t = T::new(n)?;
        let mut rt = Tableau::identity(n,vec![0;r::tableau_bits_len(n)?],vec![0;r::tableau_signs_len(n)?])?;
        let want = r::random_clifford(&mut rt,&mut || splitmix(&mut core_state));
        assert!(check(&want,&["out","rng","ctx"],|d| c!(rm_pauli_random_clifford(&raw mut t.d,Some(rng),(&raw mut state).cast(),d))));
        assert_eq!(t.text()?,tt(&rt)?); assert_eq!(state,core_state); } }
    Ok(())
}
