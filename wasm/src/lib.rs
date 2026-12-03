//! WebAssembly module of `ricemath-pauli` with a plain C ABI: one numbered call over lists of `f64`.
//! An integer wider than 53 bits travels as its bit pattern in an f64 slot (`f64::from_bits`).
//! A Pauli string is `n, phase, x words, z words`; a tableau is `n, bit words, sign words`.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_pauli::{Error, Pauli, Phase, Tableau};
use ricemath_pauli_capi::{Fault as CoreFault, RmPauliErrorDetail, fault_of};

/// Status of a call that the module refuses before it reaches the core.
pub const RM_PAULI_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;
/// Names of the functions; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 56] = [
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
    c"parse_pauli_reversed", c"write_pauli_reversed",
];

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The module refused the call: a wrong count, an unknown number or a list that is too long.
    BadCall(&'static str),
    /// A core error, with the detail of the C library.
    Core(CoreFault),
}

const BAD_COUNT: Fault = Fault::BadCall("wrong number of values");
const BAD_FUNCTION: Fault = Fault::BadCall("unknown function number");

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the value is a whole number in range")]
fn count_of(v: f64) -> Result<usize, Fault> {
    if (0.0..=16_777_216.0).contains(&v) && v.fract() <= 0.0 {
        Ok(v as usize)
    } else {
        Err(Fault::BadCall("value is not a whole count"))
    }
}

fn float(v: usize) -> f64 {
    f64::from(u32::try_from(v).unwrap_or(u32::MAX))
}

struct Reader<'a> {
    list: &'a [f64],
    at: usize,
    names: &'static [&'static str],
}

impl Reader<'_> {
    fn core(&self, e: &Error) -> Fault {
        Fault::Core(fault_of(e, self.names))
    }
    fn num(&mut self) -> Result<usize, Fault> {
        let v = *self.list.get(self.at).ok_or(BAD_COUNT)?;
        self.at += 1;
        count_of(v)
    }
    fn words(&mut self, len: usize) -> Result<Vec<u64>, Fault> {
        let end = self.at.checked_add(len).filter(|e| *e <= self.list.len()).ok_or(BAD_COUNT)?;
        let part = self.list.get(self.at..end).unwrap_or_default();
        self.at = end;
        Ok(part.iter().map(|v| v.to_bits()).collect())
    }
    fn rest(&mut self) -> Result<Vec<u64>, Fault> {
        self.words(self.list.len() - self.at)
    }
    fn text(&mut self) -> Result<String, Fault> {
        let len = self.num()?;
        let end = self.at.checked_add(len).filter(|e| *e <= self.list.len()).ok_or(BAD_COUNT)?;
        let part = self.list.get(self.at..end).unwrap_or_default();
        self.at = end;
        let bytes = part.iter().map(|v| count_of(*v).and_then(|b| u8::try_from(b).map_err(|_| BAD_COUNT)));
        String::from_utf8(bytes.collect::<Result<Vec<u8>, Fault>>()?).map_err(|_| Fault::BadCall("text is not UTF-8"))
    }
    fn pauli(&mut self) -> Result<Pauli<Vec<u64>>, Fault> {
        let (n, phase) = (self.num()?, self.num()?);
        if phase > 3 {
            return Err(Fault::BadCall("phase above 3"));
        }
        let w = ricemath_pauli::words(n);
        let (x, z) = (self.words(w)?, self.words(w)?);
        Pauli::new(n, Phase::from_exponent(u32::try_from(phase).unwrap_or(0)), x, z).map_err(|e| self.core(&e))
    }
    fn sizes(&self, n: usize) -> Result<(usize, usize), Fault> {
        let bits = ricemath_pauli::tableau_bits_len(n).map_err(|e| self.core(&e))?;
        Ok((bits, ricemath_pauli::tableau_signs_len(n).map_err(|e| self.core(&e))?))
    }
    fn tableau(&mut self) -> Result<Tableau<Vec<u64>>, Fault> {
        let n = self.num()?;
        let (bl, sl) = self.sizes(n)?;
        let (bits, signs) = (self.words(bl)?, self.words(sl)?);
        Tableau::new(n, bits, signs).map_err(|e| self.core(&e))
    }
    fn done(&self) -> Result<(), Fault> {
        if self.at == self.list.len() { Ok(()) } else { Err(BAD_COUNT) }
    }
    fn blank_pauli(&self, n: usize) -> Result<Pauli<Vec<u64>>, Fault> {
        let w = ricemath_pauli::words(n);
        Pauli::identity(n, vec![0; w], vec![0; w]).map_err(|e| self.core(&e))
    }
    fn blank_tableau(&self, n: usize) -> Result<Tableau<Vec<u64>>, Fault> {
        let (bl, sl) = self.sizes(n)?;
        Tableau::identity(n, vec![0; bl], vec![0; sl]).map_err(|e| self.core(&e))
    }
}

fn put_pauli<S: AsRef<[u64]>>(out: &mut Vec<f64>, p: &Pauli<S>) {
    out.push(float(p.n()));
    out.push(f64::from(p.phase().exponent()));
    out.extend(p.x().iter().chain(p.z()).map(|w| f64::from_bits(*w)));
}

fn put_tableau<S: AsRef<[u64]>>(out: &mut Vec<f64>, t: &Tableau<S>) {
    out.push(float(t.n()));
    out.extend(t.bits().iter().chain(t.signs()).map(|w| f64::from_bits(*w)));
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn rm_pauli_host_call(slot: u32, x: f64) -> f64;
}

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
    move || {
        draw = draw.wrapping_add(1);
        host(slot, f64::from(draw)).to_bits()
    }
}

fn names_of(function: u32) -> Result<&'static [&'static str], Fault> {
    Ok(match function {
        0..=2 => &["n"],
        7 | 8 => &["p"],
        9 => &["a", "b", "out"],
        10 | 11 => &["a", "b"],
        12..=17 | 35..=38 => &["t", "q"],
        22 => &["n", "bits"],
        26 => &["t", "p", "out"],
        27 => &["first", "second", "out"],
        28 => &["t", "out"],
        29 | 40 | 41 => &["out", "rng"],
        33 => &["s", "bits", "signs"],
        34 => &["t", "w"],
        39 => &["t", "p", "out", "work"],
        _ => return Err(BAD_FUNCTION),
    })
}

fn pauli_calls(function: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    if function == 0 {
        let n = r.num()?;
        r.done()?;
        out.push(float(ricemath_pauli::words(n)));
    } else if function == 7 || function == 8 {
        let p = r.pauli()?;
        r.done()?;
        if function == 7 {
            out.push(float(ricemath_pauli::weight(&p)));
        } else {
            out.extend(ricemath_pauli::support(&p).map(float));
        }
    } else {
        let (a, b) = (r.pauli()?, r.pauli()?);
        r.done()?;
        let core = |e: Error| r.core(&e);
        match function {
            9 => {
                let mut o = r.blank_pauli(a.n())?;
                ricemath_pauli::product(&a, &b, &mut o).map_err(core)?;
                put_pauli(out, &o);
            }
            10 => out.push(f64::from(ricemath_pauli::symplectic_inner_product(&a, &b).map_err(core)?)),
            _ => out.push(f64::from(u8::from(ricemath_pauli::commutes(&a, &b).map_err(core)?))),
        }
    }
    Ok(())
}

fn gate_call(function: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    use ricemath_pauli as c;
    let mut t = r.tableau()?;
    let q = r.num()?;
    r.done()?;
    let apply: fn(&mut Tableau<Vec<u64>>, usize) -> Result<(), Error> = match function {
        12 => c::apply_h,
        13 => c::apply_s,
        14 => c::apply_s_dag,
        15 => c::apply_x,
        16 => c::apply_y,
        17 => c::apply_z,
        35 => c::apply_sqrt_x,
        36 => c::apply_sqrt_x_dag,
        37 => c::apply_sqrt_y,
        _ => c::apply_sqrt_y_dag,
    };
    apply(&mut t, q).map_err(|e| r.core(&e))?;
    put_tableau(out, &t);
    Ok(())
}

fn tableau_calls(function: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    if function == 22 {
        let n = r.num()?;
        let bits = r.rest()?;
        let ok = ricemath_pauli::is_symplectic(n, &bits).map_err(|e| r.core(&e))?;
        out.push(f64::from(u8::from(ok)));
        return Ok(());
    }
    let first = r.tableau()?;
    match function {
        26 | 39 => {
            let p = r.pauli()?;
            r.done()?;
            let mut o = r.blank_pauli(p.n())?;
            if function == 26 {
                ricemath_pauli::conjugate(&first, &p, &mut o).map_err(|e| r.core(&e))?;
            } else {
                let mut work = vec![0; 2 * ricemath_pauli::words(first.n())];
                ricemath_pauli::conjugate_inverse(&first, &p, &mut o, &mut work).map_err(|e| r.core(&e))?;
            }
            put_pauli(out, &o);
        }
        27 => {
            let second = r.tableau()?;
            r.done()?;
            let mut o = r.blank_tableau(first.n())?;
            ricemath_pauli::compose(&first, &second, &mut o).map_err(|e| r.core(&e))?;
            put_tableau(out, &o);
        }
        _ => {
            r.done()?;
            let mut o = r.blank_tableau(first.n())?;
            ricemath_pauli::inverse(&first, &mut o).map_err(|e| r.core(&e))?;
            put_tableau(out, &o);
        }
    }
    Ok(())
}

fn size_call(function: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let n = r.num()?;
    r.done()?;
    let v = if function == 1 { ricemath_pauli::tableau_bits_len(n) } else { ricemath_pauli::tableau_signs_len(n) };
    out.push(float(v.map_err(|e| r.core(&e))?));
    Ok(())
}

fn random_calls(function: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (n, slot) = (r.num()?, r.num()?);
    r.done()?;
    if function == 29 {
        let mut t = r.blank_tableau(n)?;
        ricemath_pauli::random_clifford(&mut t, &mut rng(slot)).map_err(|e| r.core(&e))?;
        put_tableau(out, &t);
    } else {
        let mut p = r.blank_pauli(n)?;
        let done = if function == 40 {
            ricemath_pauli::random_pauli(&mut p, &mut rng(slot))
        } else {
            ricemath_pauli::random_pauli_nonidentity(&mut p, &mut rng(slot))
        };
        done.map_err(|e| r.core(&e))?;
        put_pauli(out, &p);
    }
    Ok(())
}

fn text_calls(function: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    if function == 33 {
        let s = r.text()?;
        let (bl, sl) = (r.num()?, r.num()?);
        r.done()?;
        if bl > 1 << 22 || sl > 1 << 22 {
            return Err(Fault::BadCall("storage above the limit"));
        }
        let (mut bits, mut signs) = (vec![0; bl], vec![0; sl]);
        let t = ricemath_pauli::parse_tableau(&s, &mut bits, &mut signs).map_err(|e| r.core(&e))?;
        put_tableau(out, &t);
    } else {
        let t = r.tableau()?;
        r.done()?;
        let mut s = String::new();
        ricemath_pauli::write_tableau(&t, &mut s).map_err(|_| Fault::BadCall("write failed"))?;
        out.extend(s.bytes().map(f64::from));
    }
    Ok(())
}

/// Call the function with the number `function` on the argument list; the result list goes to `out`.
/// # Errors
/// `Fault::BadCall` for a wrong count, an unknown number or a list above 16777216 values;
/// `Fault::Core` for an error of the core. The result list is empty after an error.
pub fn call(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > LIMIT {
        return Err(Fault::BadCall("argument list too long"));
    }
    let mut r = Reader { list: args, at: 0, names: names_of(function)? };
    let done = match function {
        0 | 7..=11 => pauli_calls(function, &mut r, out),
        1 | 2 => size_call(function, &mut r, out),
        12..=17 | 35..=38 => gate_call(function, &mut r, out),
        29 | 40 | 41 => random_calls(function, &mut r, out),
        33 | 34 => text_calls(function, &mut r, out),
        _ => tableau_calls(function, &mut r, out),
    };
    if done.is_err() {
        out.clear();
    }
    done
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmPauliErrorDetail,
}

const EMPTY: RmPauliErrorDetail = RmPauliErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};

std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: EMPTY }) };
}

fn with_state<T>(f: impl FnOnce(&mut State) -> T) -> Option<T> {
    STATE.with(|s| s.try_borrow_mut().ok().map(|mut s| f(&mut s)))
}

fn addr<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

fn bad_detail(why: &str) -> RmPauliErrorDetail {
    let mut d = EMPTY;
    d.code = RM_PAULI_WASM_BAD_CALL;
    for (slot, b) in d.reason.iter_mut().zip(why.bytes().take(127)) {
        *slot = c_char::from_ne_bytes([b]);
    }
    d
}

/// Make the argument list `count` values long (all 0) and return its address; 0 if `count` is too large.
#[unsafe(no_mangle)]
pub extern "C" fn rm_pauli_wasm_args(count: u32) -> u32 {
    let n = usize::try_from(count).unwrap_or(usize::MAX);
    with_state(|s| {
        s.args.clear();
        if n > LIMIT {
            return 0;
        }
        s.args.resize(n, 0.0);
        addr(s.args.as_ptr())
    })
    .unwrap_or(0)
}

/// Run function number `function` on the argument list; returns 0, the C code of a core error, or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_pauli_wasm_call(function: u32) -> i32 {
    with_state(|s| {
        let State { args, result, detail } = s;
        match call(function, args, result) {
            Ok(()) => {
                *detail = EMPTY;
                0
            }
            Err(Fault::Core(f)) => {
                *detail = f.detail();
                detail.code
            }
            Err(Fault::BadCall(why)) => {
                *detail = bad_detail(why);
                RM_PAULI_WASM_BAD_CALL
            }
        }
    })
    .unwrap_or(RM_PAULI_WASM_BAD_CALL)
}

/// Address of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_pauli_wasm_result_ptr() -> u32 {
    with_state(|s| addr(s.result.as_ptr())).unwrap_or(0)
}

/// Number of values in the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_pauli_wasm_result_len() -> u32 {
    with_state(|s| u32::try_from(s.result.len()).unwrap_or(0)).unwrap_or(0)
}

/// Address of the detail struct `rm_pauli_error_detail` of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_pauli_wasm_error_ptr() -> u32 {
    with_state(|s| addr(&raw const s.detail)).unwrap_or(0)
}

/// Number of function numbers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_pauli_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}

/// Address of the NUL-terminated name of a function; 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_pauli_wasm_function_name(function: u32) -> u32 {
    let index = usize::try_from(function).unwrap_or(usize::MAX);
    FUNCTION_NAMES.get(index).map_or(0, |name| addr(name.as_ptr()))
}

/// Address of the NUL-terminated name of a status; `bad_call` for 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_pauli_wasm_status_name(status: i32) -> u32 {
    if status == RM_PAULI_WASM_BAD_CALL {
        addr(c"bad_call".as_ptr())
    } else {
        addr(ricemath_pauli_capi::rm_pauli_error_kind_name(status))
    }
}

/// Address of the NUL-terminated version text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_pauli_wasm_version() -> u32 {
    addr(ricemath_pauli_capi::rm_pauli_version())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_pauli as c;

    fn run(function: u32, args: &[f64]) -> Result<Vec<f64>, Fault> {
        let mut out = vec![1.0];
        call(function, args, &mut out).map(|()| out)
    }
    fn status(function: u32, args: &[f64]) -> (i32, Vec<f64>) {
        let mut out = vec![1.0];
        let code = match call(function, args, &mut out) {
            Ok(()) => 0,
            Err(Fault::Core(f)) => f.detail().code,
            Err(Fault::BadCall(_)) => RM_PAULI_WASM_BAD_CALL,
        };
        (code, out)
    }
    fn pauli(text: &str) -> Pauli<Vec<u64>> {
        let (mut x, mut z) = (vec![0; 1], vec![0; 1]);
        let p = c::parse_pauli(text, &mut x, &mut z).unwrap();
        Pauli::new(p.n(), p.phase(), x, z).unwrap()
    }
    fn plist(p: &Pauli<Vec<u64>>) -> Vec<f64> {
        let mut v = Vec::new();
        put_pauli(&mut v, p);
        v
    }
    fn tableau(seed: usize) -> Tableau<Vec<u64>> {
        let mut t = Tableau::identity(3, vec![0; c::tableau_bits_len(3).unwrap()], vec![0; 1]).unwrap();
        c::random_clifford(&mut t, &mut rng(seed)).unwrap();
        t
    }
    fn tlist(t: &Tableau<Vec<u64>>) -> Vec<f64> {
        let mut v = Vec::new();
        put_tableau(&mut v, t);
        v
    }
    fn join(a: &[f64], b: &[f64]) -> Vec<f64> {
        [a, b].concat()
    }

    #[test]
    fn sizes_and_pauli_calls_give_core_bits() {
        let (a, b) = (pauli("+XYZ"), pauli("+ZZI"));
        let (la, lb) = (plist(&a), plist(&b));
        assert_eq!(run(0, &[70.0]).unwrap(), vec![2.0]);
        assert_eq!(run(1, &[3.0]).unwrap(), vec![float(c::tableau_bits_len(3).unwrap())]);
        assert_eq!(run(2, &[3.0]).unwrap(), vec![float(c::tableau_signs_len(3).unwrap())]);
        assert_eq!(run(7, &la).unwrap(), vec![3.0]);
        assert_eq!(run(8, &la).unwrap(), vec![0.0, 1.0, 2.0]);
        let mut o = pauli("+III");
        c::product(&a, &b, &mut o).unwrap();
        assert_eq!(run(9, &join(&la, &lb)).unwrap(), plist(&o));
        let inner = f64::from(c::symplectic_inner_product(&a, &b).unwrap());
        assert_eq!(run(10, &join(&la, &lb)).unwrap(), vec![inner]);
        assert_eq!(run(11, &join(&la, &lb)).unwrap(), vec![f64::from(u8::from(c::commutes(&a, &b).unwrap()))]);
    }

    #[test]
    fn tableau_calls_give_core_bits() {
        let (t, u, p) = (tableau(1), tableau(2), pauli("+XZY"));
        let (lt, lu, lp) = (tlist(&t), tlist(&u), plist(&p));
        let bits: Vec<f64> = t.bits().iter().map(|w| f64::from_bits(*w)).collect();
        assert_eq!(run(22, &join(&[3.0], &bits)).unwrap(), vec![1.0]);
        let mut o = pauli("+III");
        c::conjugate(&t, &p, &mut o).unwrap();
        assert_eq!(run(26, &join(&lt, &lp)).unwrap(), plist(&o));
        c::conjugate_inverse(&t, &p, &mut o, &mut [0; 2]).unwrap();
        assert_eq!(run(39, &join(&lt, &lp)).unwrap(), plist(&o));
        let mut m = tableau(3);
        c::compose(&t, &u, &mut m).unwrap();
        assert_eq!(run(27, &join(&lt, &lu)).unwrap(), tlist(&m));
        c::inverse(&t, &mut m).unwrap();
        assert_eq!(run(28, &lt).unwrap(), tlist(&m));
    }

    #[test]
    fn gates_random_and_text_give_core_bits() {
        let t = tableau(4);
        let lt = join(&tlist(&t), &[1.0]);
        let gates: [(u32, fn(&mut Tableau<Vec<u64>>, usize) -> Result<(), Error>); 10] = [
            (12, c::apply_h), (13, c::apply_s), (14, c::apply_s_dag), (15, c::apply_x), (16, c::apply_y),
            (17, c::apply_z), (35, c::apply_sqrt_x), (36, c::apply_sqrt_x_dag), (37, c::apply_sqrt_y),
            (38, c::apply_sqrt_y_dag),
        ];
        for (number, f) in gates {
            let mut g = t.clone();
            f(&mut g, 1).unwrap();
            assert_eq!(run(number, &lt).unwrap(), tlist(&g), "function {number}");
        }
        assert_eq!(run(29, &[3.0, 9.0]).unwrap(), tlist(&tableau(9)));
        let mut p = pauli("+III");
        c::random_pauli(&mut p, &mut rng(5)).unwrap();
        assert_eq!(run(40, &[3.0, 5.0]).unwrap(), plist(&p));
        c::random_pauli_nonidentity(&mut p, &mut rng(6)).unwrap();
        assert_eq!(run(41, &[3.0, 6.0]).unwrap(), plist(&p));
        let mut text = String::new();
        c::write_tableau(&t, &mut text).unwrap();
        let bytes: Vec<f64> = text.bytes().map(f64::from).collect();
        assert_eq!(run(34, &tlist(&t)).unwrap(), bytes);
        let args = [vec![float(bytes.len())], bytes, vec![float(t.bits().len()), 1.0]].concat();
        assert_eq!(run(33, &args).unwrap(), tlist(&t));
    }

    #[test]
    fn core_error_gives_its_code_and_detail() {
        let (t, p) = (tableau(1), pauli("+XZ"));
        let args = join(&tlist(&t), &plist(&p));
        let Err(Fault::Core(f)) = run(26, &args) else { panic!("no core error") };
        let d = f.detail();
        assert_eq!(d.code, c_code(&Error::SizeMismatch { name: "p", expected: 3, found: 2 }));
        assert_eq!((d.set & 3, d.expected, d.found), (3, 3, 2));
        assert_eq!(d.field[0], c_char::from_ne_bytes([b'p']));
        assert_eq!(rm_pauli_wasm_call(7), RM_PAULI_WASM_BAD_CALL);
    }
    fn c_code(e: &Error) -> i32 {
        ricemath_pauli_capi::error_code(e, &["t", "p", "out"])
    }

    #[test]
    fn wrong_count_or_number_gives_100_and_an_empty_result() {
        let t = tlist(&tableau(1));
        let big = vec![0.0; LIMIT + 1];
        let cases: [(u32, &[f64]); 7] =
            [(0, &[]), (0, &[1.0, 2.0]), (26, &t), (7, &[-1.0]), (99, &[]), (4, &[]), (0, &big)];
        for (function, args) in cases {
            let (code, out) = status(function, args);
            assert_eq!((code, out.len()), (RM_PAULI_WASM_BAD_CALL, 0), "function {function}");
        }
    }

    #[test]
    fn function_names_follow_the_export_lines() {
        let source = include_str!("../../capi/src/lib.rs");
        assert_eq!(FUNCTION_NAMES.len(), 56);
        for name in &FUNCTION_NAMES[..42] {
            let name = name.to_str().unwrap();
            assert!(source.contains(&format!("rm_pauli_{name}")), "{name}");
        }
        assert_eq!(rm_pauli_wasm_function_count(), 56);
        assert_ne!(rm_pauli_wasm_status_name(RM_PAULI_WASM_BAD_CALL), 0);
    }
}
