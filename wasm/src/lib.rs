//! WebAssembly module of `ricemath-pauli` with a plain C ABI: one numbered call over lists of `f64`.
//! An integer wider than 53 bits travels as its bit pattern in an f64 slot (`f64::from_bits`).
//! A Pauli string is `n, phase, x words, z words`; a tableau is `n, bit words, sign words`.
#![cfg_attr(rustfmt, rustfmt::skip)]
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_pauli::{self as c, Error, Gate, Pauli, Phase, Tableau};
use ricemath_pauli_capi::{Fault as CoreFault, RmPauliErrorDetail, fault_of};

/// Status of a call that the module refuses before it reaches the core.
pub const RM_PAULI_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;
/// Names of the first 61 functions (numbers 0 to 60).
const BASE_FUNCTION_NAMES: [&CStr; 61] = [
    c"words", c"tableau_bits_len", c"tableau_signs_len", c"synthesis_bound", c"identity", c"letter",
    c"set_letter", c"weight", c"support", c"product", c"symplectic_inner_product", c"commutes",
    c"apply_h", c"apply_s", c"apply_s_dag", c"apply_x", c"apply_y", c"apply_z", c"apply_cx",
    c"apply_cz", c"apply_swap", c"tableau_identity", c"is_symplectic", c"tableau_row", c"apply_gate",
    c"apply_circuit", c"conjugate", c"compose", c"inverse", c"random_clifford", c"synthesize",
    c"parse_pauli", c"write_pauli", c"parse_tableau", c"write_tableau", c"apply_sqrt_x",
    c"apply_sqrt_x_dag", c"apply_sqrt_y", c"apply_sqrt_y_dag", c"conjugate_inverse", c"random_pauli",
    c"random_pauli_nonidentity", c"apply_cy", c"apply_iswap", c"apply_iswap_dag", c"apply_sqrt_xx",
    c"invert_circuit", c"cancel_inverse_pairs", c"propagate_pauli", c"propagate_pauli_back",
    c"pauli_to_z_bound", c"pauli_to_z_circuit", c"parse_pauli_sparse", c"write_pauli_sparse",
    c"parse_pauli_reversed", c"write_pauli_reversed", c"apply_sqrt_xx_dag", c"apply_sqrt_yy",
    c"apply_sqrt_yy_dag", c"apply_sqrt_zz", c"apply_sqrt_zz_dag",
];
/// Names of the state and measurement functions (numbers 61 to 71).
const STATE_FUNCTION_NAMES: [&CStr; 11] = [
    c"zero_state", c"state_work_len", c"canonical_rows_len", c"state_apply_gate", c"state_apply_circuit",
    c"measure_z", c"measure_pauli", c"expectation", c"reset_z", c"stabilizer_canonical_form", c"states_equal",
];
/// Copy `src` to the front of `dst`.
const fn copy_names<'a>(mut src: &[&'a CStr], mut dst: &mut [&'a CStr]) {
    while let ([s, st @ ..], [d, dt @ ..]) = (src, dst) {
        *d = *s;
        src = st;
        dst = dt;
    }
}
/// Names of the functions; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 72] = {
    let mut all = [c""; 72];
    let (first, second) = all.split_at_mut(61);
    copy_names(&BASE_FUNCTION_NAMES, first);
    copy_names(&STATE_FUNCTION_NAMES, second);
    all
};

/// Why a call failed: the module refused it (`BadCall`), or the core gave an error with the C detail.
#[derive(Clone, Copy, Debug)]
pub enum Fault { /** Refused by the module. */ BadCall(&'static str), /** Error of the core. */ Core(CoreFault) }

const BAD_COUNT: Fault = Fault::BadCall("wrong number of values");
type Names = &'static [&'static str];

fn count_of(v: f64) -> Result<usize, Fault> {
    if !((0.0..=16_777_216.0).contains(&v) && v.fract() <= 0.0) { return Err(BAD_COUNT); }
    if v == 0.0 { return Ok(0); }
    // A positive whole number here is normal: v = significand * 2^(exponent - 1075).
    // The biased exponent is 1023..=1047, so the right shift is 28..=52.
    let bits = v.to_bits();
    let exponent = bits >> 52;
    let significand = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
    usize::try_from(significand >> (1075 - exponent)).map_err(|_| BAD_COUNT)
}
fn float(v: usize) -> f64 { f64::from(u32::try_from(v).unwrap_or(u32::MAX)) }
fn flag(v: bool) -> f64 { f64::from(u8::from(v)) }
fn core(names: Names) -> impl Fn(Error) -> Fault + Copy { move |e| Fault::Core(fault_of(&e, names)) }

struct Reader<'a> { list: &'a [f64], at: usize, names: Names }

impl Reader<'_> {
    fn num(&mut self) -> Result<usize, Fault> {
        self.at += 1;
        count_of(*self.list.get(self.at - 1).ok_or(BAD_COUNT)?)
    }
    fn take(&mut self, len: usize) -> Result<&[f64], Fault> {
        let end = self.at.checked_add(len).filter(|e| *e <= self.list.len()).ok_or(BAD_COUNT)?;
        let part = self.list.get(self.at..end).unwrap_or_default();
        self.at = end;
        Ok(part)
    }
    fn words(&mut self, len: usize) -> Result<Vec<u64>, Fault> { Ok(self.take(len)?.iter().map(|v| v.to_bits()).collect()) }
    fn text(&mut self) -> Result<String, Fault> {
        let len = self.num()?;
        let bytes = self.take(len)?.iter().map(|v| count_of(*v).and_then(|b| u8::try_from(b).map_err(|_| BAD_COUNT)));
        String::from_utf8(bytes.collect::<Result<Vec<u8>, Fault>>()?).map_err(|_| Fault::BadCall("text is not UTF-8"))
    }
    fn pauli(&mut self) -> Result<Pauli<Vec<u64>>, Fault> {
        let (n, phase) = (self.num()?, self.num()?);
        let phase = u32::try_from(phase).ok().filter(|p| *p < 4).ok_or(Fault::BadCall("phase above 3"))?;
        let (x, z) = (self.words(c::words(n))?, self.words(c::words(n))?);
        Pauli::new(n, Phase::from_exponent(phase), x, z).map_err(core(self.names))
    }
    fn tableau(&mut self) -> Result<Tableau<Vec<u64>>, Fault> {
        let n = self.num()?;
        let (bl, sl) = self.sizes(n)?;
        let (bits, signs) = (self.words(bl)?, self.words(sl)?);
        Tableau::new(n, bits, signs).map_err(core(self.names))
    }
    fn sizes(&self, n: usize) -> Result<(usize, usize), Fault> {
        let m = core(self.names);
        Ok((c::tableau_bits_len(n).map_err(m)?, c::tableau_signs_len(n).map_err(m)?))
    }
    fn gate(&mut self) -> Result<Gate, Fault> {
        let (kind, a, b) = (self.num()?, self.num()?, self.num()?);
        Ok(match kind {
            0 => Gate::H(a), 1 => Gate::S(a), 2 => Gate::SDag(a), 3 => Gate::X(a), 4 => Gate::Y(a), 5 => Gate::Z(a),
            6 => Gate::Cx(a, b), 7 => Gate::Cz(a, b), 8 => Gate::Swap(a, b),
            _ => return Err(Fault::BadCall("unknown gate kind")),
        })
    }
    fn gates(&mut self) -> Result<Vec<Gate>, Fault> {
        let count = self.num()?;
        if count > self.list.len() { return Err(BAD_COUNT); }
        (0..count).map(|_| self.gate()).collect()
    }
    fn done(&self) -> Result<(), Fault> { if self.at == self.list.len() { Ok(()) } else { Err(BAD_COUNT) } }
    fn blank_pauli(&self, n: usize) -> Result<Pauli<Vec<u64>>, Fault> {
        Pauli::identity(n, vec![0; c::words(n)], vec![0; c::words(n)]).map_err(core(self.names))
    }
    fn blank_tableau(&self, n: usize) -> Result<Tableau<Vec<u64>>, Fault> {
        let (bl, sl) = self.sizes(n)?;
        Tableau::identity(n, vec![0; bl], vec![0; sl]).map_err(core(self.names))
    }
}

fn put_pauli<S: AsRef<[u64]>>(out: &mut Vec<f64>, p: &Pauli<S>) {
    out.extend([float(p.n()), f64::from(p.phase().exponent())]);
    out.extend(p.x().iter().chain(p.z()).map(|w| f64::from_bits(*w)));
}
fn put_gates(out: &mut Vec<f64>, gates: &[Gate]) {
    for g in gates {
        let (kind, a, b) = match *g {
            Gate::H(q) => (0, q, 0), Gate::S(q) => (1, q, 0), Gate::SDag(q) => (2, q, 0), Gate::X(q) => (3, q, 0),
            Gate::Y(q) => (4, q, 0), Gate::Z(q) => (5, q, 0), Gate::Cx(a, b) => (6, a, b), Gate::Cz(a, b) => (7, a, b),
            Gate::Swap(a, b) => (8, a, b), _ => (9, 0, 0),
        };
        out.extend([f64::from(kind), float(a), float(b)]);
    }
}
fn put_tableau<S: AsRef<[u64]>>(out: &mut Vec<f64>, t: &Tableau<S>) {
    out.push(float(t.n()));
    out.extend(t.bits().iter().chain(t.signs()).map(|w| f64::from_bits(*w)));
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" { fn rm_pauli_host_call(slot: u32, x: f64) -> f64; }
#[cfg(target_arch = "wasm32")]
fn host(slot: u32, x: f64) -> f64 {
    // SAFETY: The host import takes two numbers and returns one; it keeps no pointer.
    unsafe { rm_pauli_host_call(slot, x) }
}
/// Without a host, native tests get a fixed word stream from the slot and the draw number.
#[cfg(not(target_arch = "wasm32"))]
fn host(slot: u32, x: f64) -> f64 {
    let mut z = (u64::from(slot) << 40) ^ x.to_bits();
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    f64::from_bits(z ^ (z >> 31))
}
fn rng(slot: usize) -> impl FnMut() -> u64 {
    let (slot, mut draw) = (u32::try_from(slot).unwrap_or(u32::MAX), 0_u32);
    move || { draw = draw.wrapping_add(1); host(slot, f64::from(draw)).to_bits() }
}

fn names_of(function: u32) -> Result<Names, Fault> {
    Ok(match function {
        0..=3 | 50 | 61..=63 => &["n"], 7 | 8 => &["p"], 9 => &["a", "b", "out"], 10 | 11 => &["a", "b"],
        12..=17 | 35..=38 => &["t", "q"], 22 => &["n", "bits"], 26 => &["t", "p", "out"],
        27 => &["first", "second", "out"], 28 => &["t", "out"], 29 | 40 | 41 => &["out", "rng"],
        33 => &["s", "bits", "signs"], 34 => &["t", "w"], 39 => &["t", "p", "out", "work"],
        18..=20 | 42..=45 | 56..=60 => &["t", "a", "b"], 24 | 64 => &["t", "gate"], 25 | 65 => &["t", "gates"],
        30 => &["t", "work", "gates"], 31 | 54 => &["s", "x", "z"], 52 => &["s", "n", "x", "z"], 32 | 53 | 55 => &["p", "w"],
        46 => &["n", "gates", "out"], 47 => &["n", "gates"], 48 | 49 => &["gates", "p"], 51 => &["p", "gates"],
        66 | 69 => &["t", "qubit", "random_bit", "work"],
        67 => &["t", "pauli", "random_bit", "work"], 68 => &["t", "pauli", "work"], 70 => &["t", "rows", "signs"],
        71 => &["a", "b", "work"],
        _ => return Err(Fault::BadCall("unknown function number")),
    })
}

type Gate1 = fn(&mut Tableau<Vec<u64>>, usize) -> Result<(), Error>;
const GATES: [(u32, Gate1); 10] = [
    (12, c::apply_h), (13, c::apply_s), (14, c::apply_s_dag), (15, c::apply_x), (16, c::apply_y),
    (17, c::apply_z), (35, c::single::apply_sqrt_x), (36, c::single::apply_sqrt_x_dag),
    (37, c::single::apply_sqrt_y), (38, c::single::apply_sqrt_y_dag),
];

type Gate2 = fn(&mut Tableau<Vec<u64>>, usize, usize) -> Result<(), Error>;
const TWOS: [(u32, Gate2); 12] = [
    (18, c::two::apply_cx), (19, c::two::apply_cz), (20, c::two::apply_swap), (42, c::two::apply_cy),
    (43, c::two::apply_iswap), (44, c::two::apply_iswap_dag), (45, c::two::apply_sqrt_xx), (56, c::two::apply_sqrt_xx_dag),
    (57, c::two::apply_sqrt_yy), (58, c::two::apply_sqrt_yy_dag), (59, c::two::apply_sqrt_zz), (60, c::two::apply_sqrt_zz_dag),
];

fn text_call(f: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let m = core(r.names);
    match f {
        31 | 52 | 54 => {
            let s = r.text()?;
            let n = if f == 52 { r.num()? } else { 0 };
            let len = r.num()?;
            r.done()?;
            if len > 1 << 22 { return Err(Fault::BadCall("storage above the limit")); }
            let (mut x, mut z) = (vec![0; len], vec![0; len]);
            let p = match f {
                31 => c::parse_pauli(&s, &mut x, &mut z),
                52 => c::text::parse_pauli_sparse(&s, n, &mut x, &mut z),
                _ => c::text::parse_pauli_reversed(&s, &mut x, &mut z),
            }
            .map_err(m)?;
            put_pauli(out, &p);
        }
        _ => {
            let p = r.pauli()?;
            r.done()?;
            let mut s = String::new();
            match f { 32 => c::write_pauli(&p, &mut s), 53 => c::text::write_pauli_sparse(&p, &mut s), _ => c::text::write_pauli_reversed(&p, &mut s) }
                .map_err(|_| Fault::BadCall("write failed"))?;
            out.extend(s.bytes().map(f64::from));
        }
    }
    Ok(())
}

fn circuit_call(f: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let m = core(r.names);
    match f {
        3 | 50 => {
            let n = r.num()?;
            r.done()?;
            out.push(float(if f == 3 { c::synthesis_bound(n) } else { c::synthesis::pauli_to_z_bound(n) }.map_err(m)?));
        }
        18..=20 | 42..=45 | 56..=60 => {
            let (mut t, a, b) = (r.tableau()?, r.num()?, r.num()?);
            r.done()?;
            (TWOS.iter().find(|g| g.0 == f).map_or(TWOS[0].1, |g| g.1))(&mut t, a, b).map_err(m)?;
            put_tableau(out, &t);
        }
        24 | 25 => {
            let mut t = r.tableau()?;
            if f == 24 { let g = r.gate()?; r.done()?; c::apply_gate(&mut t, g) } else { let g = r.gates()?; r.done()?; c::apply_circuit(&mut t, &g) }.map_err(m)?;
            put_tableau(out, &t);
        }
        46 | 47 => {
            let (n, mut g) = (r.num()?, Vec::new());
            g.extend(r.gates()?);
            r.done()?;
            if f == 46 {
                let mut o = vec![Gate::H(0); g.len()];
                c::circuit::invert_circuit(n, &g, &mut o).map_err(m)?;
                put_gates(out, &o);
            } else {
                let kept = c::circuit::cancel_inverse_pairs(n, &mut g).map_err(m)?;
                out.push(float(kept));
                put_gates(out, g.get(..kept).unwrap_or_default());
            }
        }
        48 | 49 => {
            let g = r.gates()?;
            let mut p = r.pauli()?;
            r.done()?;
            if f == 48 { c::circuit::propagate_pauli(&g, &mut p) } else { c::circuit::propagate_pauli_back(&g, &mut p) }.map_err(m)?;
            put_pauli(out, &p);
        }
        30 => {
            let t = r.tableau()?;
            r.done()?;
            let mut work = r.blank_tableau(t.n())?;
            let mut g = vec![Gate::H(0); c::synthesis_bound(t.n()).map_err(m)?];
            let count = c::synthesis::synthesize(&t, &mut work, &mut g).map_err(m)?;
            out.push(float(count));
            put_gates(out, g.get(..count).unwrap_or_default());
        }
        _ => {
            let p = r.pauli()?;
            r.done()?;
            let mut g = vec![Gate::H(0); c::synthesis::pauli_to_z_bound(p.n()).map_err(m)?];
            let (count, target) = c::synthesis::pauli_to_z_circuit(&p, &mut g).map_err(m)?;
            out.extend([float(count), float(target)]);
            put_gates(out, g.get(..count).unwrap_or_default());
        }
    }
    Ok(())
}

fn run(f: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match f {
        61..=71 => state_call(f, r, out),
        31 | 32 | 52..=55 => text_call(f, r, out),
        3 | 18..=20 | 24 | 25 | 30 | 42..=51 | 56..=60 => circuit_call(f, r, out),
        _ => base_call(f, r, out),
    }
}

fn bit_of(r: &mut Reader<'_>) -> Result<bool, Fault> {
    match r.num()? { 0 => Ok(false), 1 => Ok(true), _ => Err(Fault::BadCall("random bit above 1")) }
}
fn put_measure(out: &mut Vec<f64>, m: c::state::Measurement, s: &c::state::State<Vec<u64>>) {
    out.extend([flag(m.outcome), flag(m.random)]);
    put_tableau(out, s.tableau());
}

fn state_call(f: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    use c::state as st;
    let m = core(r.names);
    match f {
        61..=63 => {
            let n = r.num()?;
            r.done()?;
            match f {
                61 => { let (b, g) = r.sizes(n)?; put_tableau(out, st::zero_state(n, vec![0; b], vec![0; g]).map_err(m)?.tableau()); }
                62 => out.push(float(st::state_work_len(n).map_err(m)?)),
                _ => out.push(float(st::canonical_rows_len(n).map_err(m)?)),
            }
        }
        64 | 65 => {
            let mut s = st::State::from_tableau(r.tableau()?);
            if f == 64 { let g = r.gate()?; r.done()?; st::apply_gate(&mut s, g).map_err(m)?; }
            else { let g = r.gates()?; r.done()?; st::apply_circuit(&mut s, &g).map_err(m)?; }
            put_tableau(out, s.tableau());
        }
        66 | 69 => {
            let mut s = st::State::from_tableau(r.tableau()?);
            let (q, bit) = (r.num()?, bit_of(r)?);
            r.done()?;
            let mut work = vec![0; st::state_work_len(s.n()).map_err(m)?];
            let res = if f == 66 { st::measure_z(&mut s, q, bit, &mut work) } else { st::reset_z(&mut s, q, bit, &mut work) }.map_err(m)?;
            put_measure(out, res, &s);
        }
        67 | 68 => {
            let mut s = st::State::from_tableau(r.tableau()?);
            let p = r.pauli()?;
            let bit = if f == 67 { bit_of(r)? } else { false };
            r.done()?;
            let mut work = vec![0; st::state_work_len(s.n()).map_err(m)?];
            if f == 67 { let res = st::measure_pauli(&mut s, &p, bit, &mut work).map_err(m)?; put_measure(out, res, &s); }
            else { out.push(f64::from(st::expectation(&s, &p, &mut work).map_err(m)?)); }
        }
        70 => {
            let s = st::State::from_tableau(r.tableau()?);
            r.done()?;
            let n = s.n();
            let (mut rows, mut signs) = (vec![0; st::canonical_rows_len(n).map_err(m)?], vec![0; c::words(n)]);
            st::stabilizer_canonical_form(&s, &mut rows, &mut signs).map_err(m)?;
            out.push(float(n));
            out.extend(rows.iter().chain(&signs).map(|w| f64::from_bits(*w)));
        }
        _ => {
            let (a, b) = (st::State::from_tableau(r.tableau()?), st::State::from_tableau(r.tableau()?));
            r.done()?;
            let mut work = vec![0; st::state_work_len(a.n()).map_err(m)?];
            out.push(flag(st::states_equal(&a, &b, &mut work).map_err(m)?));
        }
    }
    Ok(())
}

fn base_call(f: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let m = core(r.names);
    match f {
        0..=2 => {
            let n = r.num()?;
            r.done()?;
            out.push(float(match f { 0 => c::words(n), 1 => c::tableau_bits_len(n).map_err(m)?, _ => c::tableau_signs_len(n).map_err(m)? }));
        }
        7 | 8 => {
            let p = r.pauli()?;
            r.done()?;
            if f == 7 { out.push(float(c::weight(&p))) } else { out.extend(c::support(&p).map(float)) }
        }
        9..=11 => {
            let (a, b) = (r.pauli()?, r.pauli()?);
            r.done()?;
            match f {
                9 => { let mut o = r.blank_pauli(a.n())?; c::product(&a, &b, &mut o).map_err(m)?; put_pauli(out, &o); }
                10 => out.push(f64::from(c::symplectic_inner_product(&a, &b).map_err(m)?)),
                _ => out.push(flag(c::commutes(&a, &b).map_err(m)?)),
            }
        }
        12..=17 | 35..=38 => {
            let (mut t, q) = (r.tableau()?, r.num()?);
            r.done()?;
            (GATES.iter().find(|g| g.0 == f).map_or(GATES[0].1, |g| g.1))(&mut t, q).map_err(m)?;
            put_tableau(out, &t);
        }
        22 => {
            let n = r.num()?;
            let bits = r.words(r.list.len() - r.at)?;
            out.push(flag(c::is_symplectic(n, &bits).map_err(m)?));
        }
        26 | 39 => {
            let (t, p) = (r.tableau()?, r.pauli()?);
            r.done()?;
            let mut o = r.blank_pauli(p.n())?;
            if f == 26 { c::conjugate(&t, &p, &mut o) } else { c::inverse::conjugate_inverse(&t, &p, &mut o, &mut vec![0; 2 * c::words(t.n())]) }.map_err(m)?;
            put_pauli(out, &o);
        }
        27 | 28 => {
            let first = r.tableau()?;
            let second = if f == 27 { Some(r.tableau()?) } else { None };
            r.done()?;
            let mut o = r.blank_tableau(first.n())?;
            match second { Some(s) => c::compose(&first, &s, &mut o), None => c::inverse(&first, &mut o) }.map_err(m)?;
            put_tableau(out, &o);
        }
        29 => {
            let (n, slot) = (r.num()?, r.num()?);
            r.done()?;
            let mut t = r.blank_tableau(n)?;
            c::random_clifford(&mut t, &mut rng(slot)).map_err(m)?;
            put_tableau(out, &t);
        }
        40 | 41 => {
            let (n, slot) = (r.num()?, r.num()?);
            r.done()?;
            let mut p = r.blank_pauli(n)?;
            let draw = if f == 40 { c::random::random_pauli::<_, _> } else { c::random::random_pauli_nonidentity::<_, _> };
            draw(&mut p, &mut rng(slot)).map_err(m)?;
            put_pauli(out, &p);
        }
        33 => {
            let s = r.text()?;
            let (bl, sl) = (r.num()?, r.num()?);
            r.done()?;
            if bl > 1 << 22 || sl > 1 << 22 { return Err(Fault::BadCall("storage above the limit")); }
            let (mut bits, mut signs) = (vec![0; bl], vec![0; sl]);
            put_tableau(out, &c::parse_tableau(&s, &mut bits, &mut signs).map_err(m)?);
        }
        _ => {
            let t = r.tableau()?;
            r.done()?;
            let mut s = String::new();
            c::write_tableau(&t, &mut s).map_err(|_| Fault::BadCall("write failed"))?;
            out.extend(s.bytes().map(f64::from));
        }
    }
    Ok(())
}

/// Call the function with the number `function` on the argument list; the result list goes to `out`.
/// # Errors
/// `Fault::BadCall` for a wrong count, an unknown number or a list above 16777216 values;
/// `Fault::Core` for an error of the core. The result list is empty after an error.
pub fn call(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > LIMIT { return Err(Fault::BadCall("argument list too long")); }
    let done = names_of(function).and_then(|names| run(function, &mut Reader { list: args, at: 0, names }, out));
    if done.is_err() { out.clear(); }
    done
}

struct State { args: Vec<f64>, result: Vec<f64>, detail: RmPauliErrorDetail }
const EMPTY: RmPauliErrorDetail = RmPauliErrorDetail {
    code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128],
};
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: EMPTY }) };
}
fn with_state<T>(f: impl FnOnce(&mut State) -> T) -> Option<T> { STATE.with(|s| s.try_borrow_mut().ok().map(|mut s| f(&mut s))) }
fn addr<T>(p: *const T) -> u32 { u32::try_from(p.addr()).unwrap_or(0) }
fn bad_detail(why: &str) -> RmPauliErrorDetail {
    let mut d = EMPTY;
    d.code = RM_PAULI_WASM_BAD_CALL;
    for (slot, b) in d.reason.iter_mut().zip(why.bytes().take(127)) { *slot = c_char::from_ne_bytes([b]); }
    d
}

/// Make the argument list `count` values long (all 0) and return its address; 0 if `count` is too large.
#[unsafe(no_mangle)] pub extern "C" fn rm_pauli_wasm_args(count: u32) -> u32 {
    let n = usize::try_from(count).unwrap_or(usize::MAX);
    with_state(|s| { s.args.clear(); if n > LIMIT { return 0; } s.args.resize(n, 0.0); addr(s.args.as_ptr()) }).unwrap_or(0)
}
/// Run function number `function` on the argument list; returns 0, the C code of a core error, or 100.
#[unsafe(no_mangle)] pub extern "C" fn rm_pauli_wasm_call(function: u32) -> i32 {
    with_state(|s| {
        let State { args, result, detail } = s;
        *detail = match call(function, args, result) {
            Ok(()) => EMPTY,
            Err(Fault::Core(f)) => f.detail(),
            Err(Fault::BadCall(why)) => bad_detail(why),
        };
        detail.code
    })
    .unwrap_or(RM_PAULI_WASM_BAD_CALL)
}
/// Address of the result list.
#[unsafe(no_mangle)] pub extern "C" fn rm_pauli_wasm_result_ptr() -> u32 { with_state(|s| addr(s.result.as_ptr())).unwrap_or(0) }
/// Number of values in the result list.
#[unsafe(no_mangle)] pub extern "C" fn rm_pauli_wasm_result_len() -> u32 { with_state(|s| u32::try_from(s.result.len()).unwrap_or(0)).unwrap_or(0) }
/// Address of the detail struct `rm_pauli_error_detail` of the last call.
#[unsafe(no_mangle)] pub extern "C" fn rm_pauli_wasm_error_ptr() -> u32 { with_state(|s| addr(&raw const s.detail)).unwrap_or(0) }
/// Number of function numbers.
#[unsafe(no_mangle)] pub extern "C" fn rm_pauli_wasm_function_count() -> u32 { u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0) }
/// Address of the NUL-terminated name of a function; 0 for an unknown number.
#[unsafe(no_mangle)] pub extern "C" fn rm_pauli_wasm_function_name(function: u32) -> u32 {
    FUNCTION_NAMES.get(usize::try_from(function).unwrap_or(usize::MAX)).map_or(0, |name| addr(name.as_ptr()))
}
/// Address of the NUL-terminated name of a status; `bad_call` for 100.
#[unsafe(no_mangle)] pub extern "C" fn rm_pauli_wasm_status_name(status: i32) -> u32 {
    if status == RM_PAULI_WASM_BAD_CALL { addr(c"bad_call".as_ptr()) } else { addr(ricemath_pauli_capi::rm_pauli_error_kind_name(status)) }
}
/// Address of the NUL-terminated version text.
#[unsafe(no_mangle)] pub extern "C" fn rm_pauli_wasm_version() -> u32 { addr(ricemath_pauli_capi::rm_pauli_version()) }

#[cfg(test)]
mod tests {
    use super::*;

    fn run(function: u32, args: &[f64]) -> Result<Vec<f64>, Fault> {
        let mut out = vec![1.0];
        call(function, args, &mut out).map(|()| out)
    }
    fn pauli(text: &str) -> Pauli<Vec<u64>> {
        let (mut x, mut z) = (vec![0; 1], vec![0; 1]);
        let p = c::parse_pauli(text, &mut x, &mut z).unwrap();
        Pauli::new(p.n(), p.phase(), x, z).unwrap()
    }
    fn plist(p: &Pauli<Vec<u64>>) -> Vec<f64> { let mut v = Vec::new(); put_pauli(&mut v, p); v }
    fn tableau(seed: usize) -> Tableau<Vec<u64>> {
        let mut t = Tableau::identity(3, vec![0; c::tableau_bits_len(3).unwrap()], vec![0; 1]).unwrap();
        c::random_clifford(&mut t, &mut rng(seed)).unwrap();
        t
    }
    fn tlist(t: &Tableau<Vec<u64>>) -> Vec<f64> { let mut v = Vec::new(); put_tableau(&mut v, t); v }
    fn join(a: &[f64], b: &[f64]) -> Vec<f64> { [a, b].concat() }

    #[test]
    fn counts_preserve_whole_numbers_and_reject_invalid_values() {
        // Given whole counts, when decoded, then signed zero and every exponent boundary are exact.
        for (value, expected) in [(0.0, 0), (-0.0, 0), (16_777_216.0, LIMIT)] {
            assert_eq!(count_of(value).unwrap(), expected);
        }
        for exponent in 0..24 {
            let boundary = 1_u32 << exponent;
            for expected in [boundary - 1, boundary, boundary + 1] {
                assert_eq!(count_of(f64::from(expected)).unwrap(), usize::try_from(expected).unwrap());
            }
        }
        // Given invalid counts, when decoded, then the original bad-count error is preserved.
        for value in [
            -1.0, -0.5, 0.5, 1.5, 16_777_215.5, 16_777_216.5, 16_777_217.0,
            f64::MIN_POSITIVE, f64::from_bits(1), -f64::from_bits(1),
            f64::INFINITY, f64::NEG_INFINITY, f64::NAN, -f64::NAN,
        ] {
            assert!(matches!(count_of(value), Err(Fault::BadCall("wrong number of values"))), "{value}");
        }
    }

    #[test]
    fn pauli_and_tableau_calls_give_core_bits() {
        let (a, b, t, u) = (pauli("+XYZ"), pauli("+ZZI"), tableau(1), tableau(2));
        let (la, ab, lt) = (plist(&a), join(&plist(&a), &plist(&b)), tlist(&t));
        assert_eq!(run(0, &[70.0]).unwrap(), vec![2.0]);
        assert_eq!(run(1, &[3.0]).unwrap(), vec![float(c::tableau_bits_len(3).unwrap())]);
        assert_eq!(run(2, &[3.0]).unwrap(), vec![float(c::tableau_signs_len(3).unwrap())]);
        assert_eq!((run(7, &la).unwrap(), run(8, &la).unwrap()), (vec![3.0], vec![0.0, 1.0, 2.0]));
        let mut o = pauli("+III");
        c::product(&a, &b, &mut o).unwrap();
        assert_eq!(run(9, &ab).unwrap(), plist(&o));
        assert_eq!(run(10, &ab).unwrap(), vec![f64::from(c::symplectic_inner_product(&a, &b).unwrap())]);
        assert_eq!(run(11, &ab).unwrap(), vec![flag(c::commutes(&a, &b).unwrap())]);
        let bits: Vec<f64> = t.bits().iter().map(|w| f64::from_bits(*w)).collect();
        assert_eq!(run(22, &join(&[3.0], &bits)).unwrap(), vec![1.0]);
        let p = pauli("+XZY");
        c::conjugate(&t, &p, &mut o).unwrap();
        assert_eq!(run(26, &join(&lt, &plist(&p))).unwrap(), plist(&o));
        c::inverse::conjugate_inverse(&t, &p, &mut o, &mut [0; 2]).unwrap();
        assert_eq!(run(39, &join(&lt, &plist(&p))).unwrap(), plist(&o));
        let mut m = tableau(3);
        c::compose(&t, &u, &mut m).unwrap();
        assert_eq!(run(27, &join(&lt, &tlist(&u))).unwrap(), tlist(&m));
        c::inverse(&t, &mut m).unwrap();
        assert_eq!(run(28, &lt).unwrap(), tlist(&m));
    }

    #[test]
    fn gates_random_and_text_give_core_bits() {
        let t = tableau(4);
        let lt = join(&tlist(&t), &[1.0]);
        for (number, f) in GATES {
            let mut g = t.clone();
            f(&mut g, 1).unwrap();
            assert_eq!(run(number, &lt).unwrap(), tlist(&g), "function {number}");
        }
        assert_eq!(run(29, &[3.0, 9.0]).unwrap(), tlist(&tableau(9)));
        let mut p = pauli("+III");
        c::random::random_pauli(&mut p, &mut rng(5)).unwrap();
        assert_eq!(run(40, &[3.0, 5.0]).unwrap(), plist(&p));
        c::random::random_pauli_nonidentity(&mut p, &mut rng(6)).unwrap();
        assert_eq!(run(41, &[3.0, 6.0]).unwrap(), plist(&p));
        let mut text = String::new();
        c::write_tableau(&t, &mut text).unwrap();
        let bytes: Vec<f64> = text.bytes().map(f64::from).collect();
        assert_eq!(run(34, &tlist(&t)).unwrap(), bytes);
        let args = [vec![float(bytes.len())], bytes, vec![float(t.bits().len()), 1.0]].concat();
        assert_eq!(run(33, &args).unwrap(), tlist(&t));
    }

    fn glist(g: &[Gate]) -> Vec<f64> { let mut v = Vec::new(); put_gates(&mut v, g); v }
    fn bytes(s: &str) -> Vec<f64> { join(&[float(s.len())], &s.bytes().map(f64::from).collect::<Vec<_>>()) }

    #[test]
    fn two_qubit_calls_give_core_bits() {
        let t = tableau(7);
        let args = join(&tlist(&t), &[0.0, 2.0]);
        let fs: [(u32, Gate2); 12] = [
            (18, c::two::apply_cx), (19, c::two::apply_cz), (20, c::two::apply_swap), (42, c::two::apply_cy),
            (43, c::two::apply_iswap), (44, c::two::apply_iswap_dag), (45, c::two::apply_sqrt_xx), (56, c::two::apply_sqrt_xx_dag),
            (57, c::two::apply_sqrt_yy), (58, c::two::apply_sqrt_yy_dag), (59, c::two::apply_sqrt_zz), (60, c::two::apply_sqrt_zz_dag),
        ];
        for (number, f) in fs {
            let mut g = t.clone();
            f(&mut g, 0, 2).unwrap();
            assert_eq!(run(number, &args).unwrap(), tlist(&g), "function {number}");
        }
    }

    #[test]
    fn text_calls_give_core_bits() {
        let p = pauli("-XYZ");
        let lp = plist(&p);
        for (number, w) in [(32_u32, "-XYZ"), (53, "-X0Y1Z2"), (55, "-ZYX")] {
            let mut s = String::new();
            match number { 32 => c::write_pauli(&p, &mut s), 53 => c::text::write_pauli_sparse(&p, &mut s), _ => c::text::write_pauli_reversed(&p, &mut s) }.unwrap();
            assert_eq!(run(number, &lp).unwrap(), s.bytes().map(f64::from).collect::<Vec<_>>());
            let _ = w;
        }
        assert_eq!(run(31, &join(&bytes("-XYZ"), &[1.0])).unwrap(), lp);
        let (mut x, mut z) = (vec![0; 1], vec![0; 1]);
        let q = c::text::parse_pauli_reversed("-ZYX", &mut x, &mut z).unwrap();
        assert_eq!(run(54, &join(&bytes("-ZYX"), &[1.0])).unwrap(), plist(&Pauli::new(q.n(), q.phase(), vec![x[0]], vec![z[0]]).unwrap()));
        let mut s = String::new();
        c::text::write_pauli_sparse(&p, &mut s).unwrap();
        assert_eq!(run(52, &join(&bytes(&s), &[3.0, 1.0])).unwrap(), lp);
        assert!(matches!(run(31, &join(&bytes("Q"), &[1.0])), Err(Fault::Core(_))));
    }

    #[test]
    fn circuit_and_synthesis_calls_give_core_bits() {
        let t = tableau(8);
        let g = [Gate::H(0), Gate::Cx(0, 1), Gate::S(2), Gate::Swap(1, 2), Gate::Swap(1, 2)];
        let lg = join(&[float(g.len())], &glist(&g));
        let mut u = t.clone();
        c::apply_gate(&mut u, g[0]).unwrap();
        assert_eq!(run(24, &join(&tlist(&t), &glist(&g[..1]))).unwrap(), tlist(&u));
        c::apply_circuit(&mut u, &g[1..]).unwrap();
        c::apply_gate(&mut u, g[0]).ok();
        let mut v = t.clone();
        c::apply_circuit(&mut v, &g).unwrap();
        assert_eq!(run(25, &join(&tlist(&t), &lg)).unwrap(), tlist(&v));
        let mut o = [Gate::H(0); 5];
        c::circuit::invert_circuit(3, &g, &mut o).unwrap();
        assert_eq!(run(46, &join(&[3.0], &lg)).unwrap(), glist(&o));
        let mut k = g;
        let kept = c::circuit::cancel_inverse_pairs(3, &mut k).unwrap();
        assert_eq!(run(47, &join(&[3.0], &lg)).unwrap(), join(&[float(kept)], &glist(&k[..kept])));
        let mut p = pauli("+XYZ");
        let args = join(&lg, &plist(&p));
        c::circuit::propagate_pauli(&g, &mut p).unwrap();
        assert_eq!(run(48, &args).unwrap(), plist(&p));
        let mut p = pauli("+XYZ");
        c::circuit::propagate_pauli_back(&g, &mut p).unwrap();
        assert_eq!(run(49, &args).unwrap(), plist(&p));
        assert_eq!(run(3, &[3.0]).unwrap(), vec![float(c::synthesis_bound(3).unwrap())]);
        assert_eq!(run(50, &[3.0]).unwrap(), vec![float(c::synthesis::pauli_to_z_bound(3).unwrap())]);
        let (mut w, mut s) = (tableau(1), vec![Gate::H(0); c::synthesis_bound(3).unwrap()]);
        let count = c::synthesis::synthesize(&t, &mut w, &mut s).unwrap();
        assert_eq!(run(30, &tlist(&t)).unwrap(), join(&[float(count)], &glist(&s[..count])));
        let p = pauli("-XYZ");
        let mut s = vec![Gate::H(0); 9];
        let (count, target) = c::synthesis::pauli_to_z_circuit(&p, &mut s).unwrap();
        assert_eq!(run(51, &plist(&p)).unwrap(), join(&[float(count), float(target)], &glist(&s[..count])));
        for (function, args) in [(24_u32, join(&tlist(&t), &[0.0, 9.0, 0.0])), (24, join(&tlist(&t), &[0.0, 5.0, 0.0])), (25, tlist(&t))] {
            assert!(matches!(run(function, &args), Err(Fault::Core(_) | Fault::BadCall(_))));
        }
    }

    #[test]
    fn core_errors_of_each_module_give_their_code() {
        let t = tableau(1);
        let (mut x, mut z) = ([0; 1], [0; 1]);
        let mut u = t.clone();
        let cases = [
            (31, join(&bytes("Q"), &[1.0]), c::parse_pauli("Q", &mut x, &mut z).unwrap_err()),
            (18, join(&tlist(&t), &[1.0, 1.0]), c::apply_cx(&mut u, 1, 1).unwrap_err()),
            (24, join(&tlist(&t), &[0.0, 7.0, 0.0]), c::apply_gate(&mut u, Gate::H(7)).unwrap_err()),
            (51, plist(&pauli("+III")), c::synthesis::pauli_to_z_circuit(&pauli("+III"), &mut [Gate::H(0); 9]).unwrap_err()),
        ];
        for (function, args, error) in cases {
            let Err(Fault::Core(f)) = run(function, &args) else { panic!("no core error for {function}") };
            let (actual, expected) = (f.detail(), fault_of(&error, names_of(function).unwrap()).detail());
            assert_eq!(actual.code, expected.code, "function {function}");
            assert_eq!((actual.set, actual.expected, actual.found, actual.index), (expected.set, expected.expected, expected.found, expected.index));
            assert_eq!(actual.field, expected.field);
            assert_eq!(actual.reason, expected.reason);
        }
        assert!(matches!(run(0, &[1.0, 2.0]), Err(Fault::BadCall(_))));
    }

    #[test]
    fn core_error_gives_its_code_and_detail() {
        let args = join(&tlist(&tableau(1)), &plist(&pauli("+XZ")));
        let Err(Fault::Core(f)) = run(26, &args) else { panic!("no core error") };
        let (d, e) = (f.detail(), Error::SizeMismatch { name: "p", expected: 3, found: 2 });
        assert_eq!(d.code, ricemath_pauli_capi::error_code(&e, &["t", "p", "out"]));
        assert_eq!((d.set & 3, d.expected, d.found, d.field[0]), (3, 3, 2, c_char::from_ne_bytes(*b"p")));
    }

    #[test]
    fn wrong_count_or_number_gives_100_and_an_empty_result() {
        let (t, big) = (tlist(&tableau(1)), vec![0.0; LIMIT + 1]);
        let cases: [(u32, &[f64]); 7] = [(0, &[]), (0, &[1.0, 2.0]), (26, &t), (7, &[-1.0]), (99, &[]), (4, &[]), (0, &big)];
        for (function, args) in cases {
            let mut out = vec![1.0];
            assert!(matches!(call(function, args, &mut out), Err(Fault::BadCall(_))), "function {function}");
            assert_eq!(out.len(), 0);
        }
        assert_eq!(rm_pauli_wasm_call(7), RM_PAULI_WASM_BAD_CALL);
        let source = include_str!("../../capi/src/lib.rs");
        assert!(FUNCTION_NAMES[..42].iter().all(|n| source.contains(&format!("rm_pauli_{}", n.to_str().unwrap()))));
        assert_eq!(rm_pauli_wasm_function_count(), 72);
    }
}
