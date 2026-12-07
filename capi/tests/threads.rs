//! Concurrent ABI calls reproduce single-thread codes, text and error details.
use core::{ffi::c_void, ptr::null_mut};
use ricemath_pauli as r;
use ricemath_pauli_capi::*;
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
    fn text(&self) -> TestResult<String> { let mut buf = vec![0u8; 2 * self.d.n * (self.d.n + 2)]; let mut len = usize::MAX;
        assert_eq!(c!(rm_pauli_write_tableau(&raw const self.d, buf.as_mut_ptr().cast(), buf.len(), &raw mut len, null_mut())), 0);
        assert_eq!(buf.get(len), Some(&0)); Ok(String::from_utf8(buf.get(..len).ok_or("tableau length")?.to_vec())?) }
}
#[rustfmt::skip]
fn tableau_n(s: &str) -> usize { s.split(',').next().unwrap_or_default().trim_start_matches(['+', '-']).len() }
#[rustfmt::skip]
fn gate(s: &str) -> TestResult<RmPauliGate> { let mut f = s.split_whitespace(); let name = f.next().ok_or("gate name")?;
    let a = f.next().ok_or("gate qubit")?.parse()?; let b = f.next().unwrap_or("0").parse()?;
    let kind = ["H","S","SDG","X","Y","Z","CX","CZ","SWAP"].iter().position(|v| *v == name).ok_or("gate name")?;
    Ok(RmPauliGate { kind: i32::try_from(kind)?, a, b }) }
#[rustfmt::skip]
fn splitmix(state: &mut u64) -> u64 { *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15); let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9); z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb); z ^ (z >> 31) }
unsafe extern "C" fn rng(ctx: *mut c_void) -> u64 {
    // SAFETY: Every callback context is an exclusive live u64 for the duration of the call.
    splitmix(unsafe { &mut *ctx.cast::<u64>() })
}
#[derive(Debug, PartialEq)]
struct Outcome {
    code: i32,
    text: String,
    detail: RmPauliErrorDetail,
}
#[rustfmt::skip]
fn run(row: &Row) -> TestResult<Outcome> {
    let mut detail = dirty(); let a = row.get("a"); let b = row.get("b"); let f = row.get("function");
    let (code,text) = if row.get("gate").is_empty() { let t = T::parse(a)?;
        if f == "conjugate" { let p = P::parse(b); let mut out = P::new(p.d.n);
            let code = c!(rm_pauli_conjugate(&raw const t.d,&raw const p.d,&raw mut out.d,&raw mut detail)); (code,out.text()?)
        } else { let mut out = T::new(t.d.n)?;
            let code = if f == "compose" { let second = T::parse(b)?;
                c!(rm_pauli_compose(&raw const t.d,&raw const second.d,&raw mut out.d,&raw mut detail))
            } else { c!(rm_pauli_inverse(&raw const t.d,&raw mut out.d,&raw mut detail)) }; (code,out.text()?) }
    } else { let mut t = T::parse(row.get("tableau"))?; let g = gate(row.get("gate"))?;
        let code = c!(rm_pauli_apply_gate(&raw mut t.d,&raw const g,&raw mut detail)); (code,t.text()?) };
    Ok(Outcome { code,text,detail })
}
#[rustfmt::skip]
fn random(seed: u64) -> TestResult<Outcome> { let mut state = seed; let mut t = T::new(4)?; let mut detail = dirty();
    let code = c!(rm_pauli_random_clifford(&raw mut t.d,Some(rng),(&raw mut state).cast(),&raw mut detail));
    Ok(Outcome { code,text: t.text()?,detail }) }
#[test]
#[rustfmt::skip]
fn threads() -> TestResult {
    let mut rows = rows(include_str!("../../tests/fixtures/gates.tsv")); rows.extend(self::rows(include_str!("../../tests/fixtures/ops.tsv")));
    assert_eq!(rows.len(),21476+3629); let baseline = rows.iter().map(run).collect::<TestResult<Vec<_>>>()?;
    assert_eq!(baseline.iter().filter(|o| o.code != 0).count(),10);
    let random_baseline = (0..12).map(random).collect::<TestResult<Vec<_>>>()?;
    std::thread::scope(|scope| { let mut handles = Vec::new();
        for thread in 0..4 { let rows = &rows; let expected = &baseline; let random_expected = &random_baseline;
            handles.push(scope.spawn(move || -> Result<(),String> { for round in 0..3 {
                for offset in 0..rows.len() { let i = (offset + thread * (rows.len()/4)) % rows.len();
                    let row = rows.get(i).ok_or("thread row")?; let got = run(row).map_err(|e| e.to_string())?;
                    assert_eq!(Some(&got),expected.get(i),"thread {thread} round {round} row {i}: {:?}",row.cells); }
                let seed = thread*3+round; let got = random(u64::try_from(seed).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
                assert_eq!(Some(&got),random_expected.get(seed),"thread {thread} round {round} random");
            } Ok(()) })); }
        for h in handles { h.join().map_err(|_| "thread panicked")??; } Ok::<_,Box<dyn core::error::Error>>(()) })
}
