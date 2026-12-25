//! Stateless C interface to `ricemath-pauli` on caller-owned storage; returned strings are static.
//! Scalar outputs and output phases are written only on success (code 0). Output words are
//! initialized to the identity before the core call and may retain it after an error.
//! Pointers must be aligned, live, and sized as documented. Writable storage must be exclusive
//! during a call, including with respect to descriptors and scalar outputs. Output word ranges
//! must not overlap each other or input words; these word overlaps are checked at runtime.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::{CStr, c_char, c_void};
use ricemath_pauli::{Error, Gate, Letter, Pauli, Phase, Tableau};
// Core functions return errors and do not panic. A static library is the last Rust artifact
// of a firmware image, so it must hold the handler; firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
#[rustfmt::skip]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! { loop { core::hint::spin_loop(); } }
macro_rules! constants { ($($name:ident = $value:expr; $doc:literal;)*) => {$(#[doc = $doc] pub const $name: i32 = $value;)*}; }
constants! {
    RM_PAULI_OK = 0; "Success."; RM_PAULI_INVALID_INPUT = 1; "Invalid input."; RM_PAULI_SIZE_MISMATCH = 2; "Size mismatch.";
    RM_PAULI_NOT_SYMPLECTIC = 3; "Not symplectic."; RM_PAULI_PARSE = 4; "Parse error.";
    RM_PAULI_BUFFER_TOO_SMALL = 5; "Buffer too small."; RM_PAULI_NULL_POINTER = 6; "Null pointer.";
    RM_PAULI_PANIC = 7; "Caught panic."; RM_PAULI_UNKNOWN_ERROR = 8; "Unknown core error.";
    RM_PAULI_LETTER_I = 0; "Identity letter."; RM_PAULI_LETTER_X = 1; "X letter."; RM_PAULI_LETTER_Y = 2; "Y letter.";
    RM_PAULI_LETTER_Z = 3; "Z letter."; RM_PAULI_GATE_H = 0; "Hadamard gate."; RM_PAULI_GATE_S = 1; "S gate.";
    RM_PAULI_GATE_S_DAG = 2; "Inverse S gate."; RM_PAULI_GATE_X = 3; "X gate."; RM_PAULI_GATE_Y = 4; "Y gate.";
    RM_PAULI_GATE_Z = 5; "Z gate."; RM_PAULI_GATE_CX = 6; "Controlled X gate."; RM_PAULI_GATE_CZ = 7; "Controlled Z gate.";
    RM_PAULI_GATE_SWAP = 8; "Swap gate.";
}
/// Maximum supported number of qubits.
pub const RM_PAULI_MAX_QUBITS: usize = ricemath_pauli::MAX_QUBITS;
/// Pauli string on caller storage.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmPauliString {
    /// Number of qubits.
    pub n: usize,
    /// `words(n)` x words; qubit q is bit q % 64 of word q / 64.
    pub x: *mut u64,
    /// `words(n)` z words, with the same qubit layout as x.
    pub z: *mut u64,
    /// Exponent k of i^k, from 0 to 3.
    pub phase: u32,
}
/// Tableau on caller storage, with the layout of the core tableau module.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmPauliTableau {
    /// Number of qubits.
    pub n: usize,
    /// `tableau_bits_len(n)` words: 2n rows of x words followed by z words.
    pub bits: *mut u64,
    /// `tableau_signs_len(n)` words: one sign bit per row.
    pub signs: *mut u64,
}
/// Gate descriptor.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmPauliGate {
    /// Gate kind constant.
    pub kind: i32,
    /// First qubit.
    pub a: usize,
    /// Second qubit, read only for CX, CZ and SWAP; written 0 for one-qubit gates.
    pub b: usize,
}
/// Encode a core error kind and the one-based position of its named argument.
#[must_use]
#[rustfmt::skip]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 { let kind = match e { Error::InvalidInput { .. } => 1,
    Error::SizeMismatch { .. } => 2, Error::NotSymplectic => 3, Error::Parse { .. } => 4, Error::BufferTooSmall { .. } => 5,
    _ => 8, }; let name = match e { Error::InvalidInput { name, .. } | Error::SizeMismatch { name, .. } => Some(*name), _ => None,
    }; kind + name.map_or(0, |name| position(name, inputs)) }
#[rustfmt::skip]
fn position(name: &str, inputs: &[&str]) -> i32 { inputs.iter().position(|s| *s == name)
   .and_then(|k| i32::try_from(k + 1).ok()).and_then(|k| k.checked_mul(256)).unwrap_or(0) }
/// Bit of `set`: `expected` holds a value.
pub const RM_PAULI_DETAIL_EXPECTED: u32 = 1;
/// Bit of `set`: `found` holds a value.
pub const RM_PAULI_DETAIL_FOUND: u32 = 2;
/// Bit of `set`: `index` holds a value.
pub const RM_PAULI_DETAIL_INDEX: u32 = 4;
/// Bit of `set`: `expected_value` holds a value.
pub const RM_PAULI_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Bit of `set`: `found_value` holds a value.
pub const RM_PAULI_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error detail; the library writes it whole as the last action of a call.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmPauliErrorDetail {
    /// The status code that the call returns; 0 on success.
    pub code: i32,
    /// Bits `RM_PAULI_DETAIL_*` that say which numbers are set; a number without its bit is 0.
    pub set: u32,
    /// The size or value that the function needs.
    pub expected: u64,
    /// The size or value that the caller gave.
    pub found: u64,
    /// A position, such as the byte position of a parse error.
    pub index: u64,
    /// Reserved; always 0, because the crate has no float.
    pub expected_value: f64,
    /// Reserved; always 0, because the crate has no float.
    pub found_value: f64,
    /// Name of the core input at fault; UTF-8, NUL-terminated, empty when none.
    pub field: [c_char; 32],
    /// Fixed reason text; UTF-8, NUL-terminated, empty when none.
    pub reason: [c_char; 128],
}
/// Internal error value of one call; it holds no state between calls.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    expected: Option<u64>,
    found: Option<u64>,
    index: Option<u64>,
}
#[rustfmt::skip]
fn layer(code: i32, field: &'static str, reason: &'static str) -> Fault {
    Fault { code, field, reason, expected: None, found: None, index: None } }
#[rustfmt::skip]
fn num(v: usize) -> Option<u64> { u64::try_from(v).ok() }
/// Make the fault of a core error; its code is `error_code(e, inputs)`.
#[must_use]
#[rustfmt::skip]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let mut f = layer(error_code(e, inputs), "", ""); match e {
    Error::InvalidInput { name, reason } => { f.field = name; f.reason = reason; }
    Error::SizeMismatch { name, expected, found } => { f.field = name; f.expected = num(*expected); f.found = num(*found); }
    Error::Parse { position, reason } => { f.index = num(*position); f.reason = reason; }
    Error::BufferTooSmall { needed, found } => { f.expected = num(*needed); f.found = num(*found); }
    _ => {} } f }
#[rustfmt::skip]
fn copy_text(dst: &mut [c_char], text: &str) {
    dst.fill(0);
    let mut len = text.len().min(dst.len().saturating_sub(1)); while !text.is_char_boundary(len) { len -= 1; }
    for (d, b) in dst.iter_mut().zip(text.as_bytes().iter().take(len)) { *d = c_char::from_ne_bytes([*b]); } }
impl Fault {
    /// Make the detail struct of this fault; texts are cut at a character boundary.
    #[must_use]
    #[rustfmt::skip]
    pub fn detail(&self) -> RmPauliErrorDetail {
        let mut d = RmPauliErrorDetail { code: self.code, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0,
        found_value: 0.0, field: [0; 32], reason: [0; 128] };
        if let Some(v) = self.expected { d.expected = v; d.set |= RM_PAULI_DETAIL_EXPECTED; }
        if let Some(v) = self.found { d.found = v; d.set |= RM_PAULI_DETAIL_FOUND; }
        if let Some(v) = self.index { d.index = v; d.set |= RM_PAULI_DETAIL_INDEX; }
        copy_text(&mut d.field, self.field); copy_text(&mut d.reason, self.reason); d }
}
#[rustfmt::skip]
fn finish(result: Result<(), Fault>, detail: *mut RmPauliErrorDetail) -> i32 {
    let (code, d) = match result { Ok(()) => (RM_PAULI_OK, layer(RM_PAULI_OK, "", "").detail()), Err(f) => (f.code, f.detail()), };
    if !detail.is_null() {
        // SAFETY: The C contract: detail is aligned, valid for one write, and not shared with another argument.
        unsafe { detail.write(d); } } code }
#[rustfmt::skip]
fn null(name: &str, field: &'static str, inputs: &[&str]) -> Fault {
    layer(RM_PAULI_NULL_POINTER + position(name, inputs), field, "the pointer is null") }
#[rustfmt::skip]
fn invalid(name: &'static str, reason: &'static str) -> Error { Error::InvalidInput { name, reason } }
#[rustfmt::skip]
fn call(inputs: &[&str], f: impl FnOnce() -> Result<(), Error>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f))
    else { return Err(layer(RM_PAULI_PANIC, "", "the library had an internal error")); };
    #[cfg(not(feature = "std"))]
    let result = f(); match result { Ok(()) => Ok(()), Err(Error::InvalidInput { name, reason: "null pointer" }) =>
    Err(null(name, name, inputs)), Err(Error::InvalidInput { name, reason: "null x" }) => Err(null(name, "x", inputs)),
    Err(Error::InvalidInput { name, reason: "null z" }) => Err(null(name, "z", inputs)), Err(e) => Err(fault_of(&e, inputs)), } }
#[rustfmt::skip]
fn read<T: Copy>(p: *const T, name: &'static str) -> Result<T, Error> { if p.is_null() {
    return Err(invalid(name, "null pointer")); }
    // SAFETY: The C contract requires a live, aligned descriptor of type T.
    Ok(unsafe { p.read() }) }
#[rustfmt::skip]
fn store<T>(p: *mut T, value: T) {
    // SAFETY: The caller checked non-null; the C contract supplies exclusive, aligned storage.
    unsafe { p.write(value); } }
#[rustfmt::skip]
fn descriptor(p: *const RmPauliString, arg: &'static str) -> Result<RmPauliString, Error> { let p = read(p, arg)?;
    if !(1..=RM_PAULI_MAX_QUBITS).contains(&p.n) { return Err(invalid(arg, "the number of qubits must be 1 to MAX_QUBITS")); }
    if p.phase > 3 { return Err(invalid(arg, "the phase must be 0 to 3")); } else if p.x.is_null() {
    return Err(invalid(arg, "null x")); } else if p.z.is_null() { return Err(invalid(arg, "null z")); } Ok(p) }
#[rustfmt::skip]
fn pauli_in<'a>(p: *const RmPauliString, arg: &'static str) -> Result<Pauli<&'a [u64]>, Error> { let p = descriptor(p, arg)?;
    // SAFETY: Validated n bounds the length; the C contract supplies live readable words.
    let x = unsafe { core::slice::from_raw_parts(p.x, ricemath_pauli::words(p.n)) };
    // SAFETY: As for x; shared input words may alias.
    let z = unsafe { core::slice::from_raw_parts(p.z, ricemath_pauli::words(p.n)) };
    Pauli::new(p.n, Phase::from_exponent(p.phase), x, z) }
#[rustfmt::skip]
fn disjoint(a: *const u64, an: usize, b: *const u64, bn: usize) -> bool {
    a.addr() >= b.wrapping_add(bn).addr() || b.addr() >= a.wrapping_add(an).addr() }
#[rustfmt::skip]
fn separate(p: RmPauliString, others: &[RmPauliString], arg: &'static str) -> Result<(), Error> { if !disjoint( p.x,
    ricemath_pauli::words(p.n), p.z, ricemath_pauli::words(p.n), ) || others.iter().any(|o| { [p.x, p.z].iter().any(|pword| {
    [o.x, o.z].iter().any(|oword| { !disjoint( *pword, ricemath_pauli::words(p.n), *oword, ricemath_pauli::words(o.n), ) }) })
    }) { return Err(invalid(arg, "the output storage overlaps an input")); } Ok(()) }
#[rustfmt::skip]
fn pauli_mut<'a>(p: RmPauliString, clear: bool) -> Result<Pauli<&'a mut [u64]>, Error> {
    // SAFETY: The descriptor is validated and its word ranges are checked disjoint before this call.
    let x = unsafe { core::slice::from_raw_parts_mut(p.x, ricemath_pauli::words(p.n)) };
    // SAFETY: z is disjoint from x and all inputs; the C contract supplies exclusive live words.
    let z = unsafe { core::slice::from_raw_parts_mut(p.z, ricemath_pauli::words(p.n)) }; if clear { Pauli::identity(p.n, x, z)
    } else { Pauli::new(p.n, Phase::from_exponent(p.phase), x, z) } }
#[rustfmt::skip]
fn pauli_out<'a>(p: *mut RmPauliString, arg: &'static str) -> Result<Pauli<&'a mut [u64]>, Error> { let p = descriptor(p, arg)?;
    separate(p, &[], arg)?; pauli_mut(p, true) }
#[rustfmt::skip]
fn phase(out: *mut RmPauliString, value: Phase) {
    // SAFETY: A validated writable descriptor remains live; only its phase field is written.
    unsafe { (*out).phase = u32::from(value.exponent()); } }
#[rustfmt::skip]
fn scalar<T>(inputs: &[&str], out: *mut T, f: impl FnOnce() -> Result<T, Error>) -> Result<(), Fault> { if out.is_null() {
    return Err(null("out", "out", inputs)); } call(inputs, || { let value = f()?; store(out, value); Ok(()) }) }
macro_rules! sized {
    ($doc:literal, $name:ident, $module:ident::$($function:ident)::+, $n:ident) => {
        #[doc = $doc]
        /// # Safety
        /// `out` must point to exclusive writable storage for one usize. `detail` is null, or aligned and valid
        /// for a write of one struct, and it does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($n: usize, out: *mut usize, detail: *mut RmPauliErrorDetail) -> i32 {
            finish(scalar(&[stringify!($n), "out"], out, || sized!(@run $module::$($function)::+, $n)), detail) }
    };
    (@run ricemath_pauli::words, $n:ident) => { Ok(ricemath_pauli::words($n)) };
    (@run $module:ident::$($function:ident)::+, $n:ident) => { $module::$($function)::+($n) };
}
#[rustfmt::skip]
sized!("Number of u64 words for n bits.",rm_pauli_words,ricemath_pauli::words,n);
#[rustfmt::skip]
sized!("Number of tableau bit words.",rm_pauli_tableau_bits_len,ricemath_pauli::tableau_bits_len,n);
#[rustfmt::skip]
sized!("Number of tableau sign words.",rm_pauli_tableau_signs_len,ricemath_pauli::tableau_signs_len,n);
#[rustfmt::skip]
sized!("Maximum synthesis gate count.",rm_pauli_synthesis_bound,ricemath_pauli::synthesis_bound,n);
/// Set the string to identity, with phase exponent 0.
/// # Safety
/// `out` must satisfy the crate storage contract for a writable string. `detail` is null, or aligned and
/// valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_identity(out: *mut RmPauliString, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["out"], || { let p = pauli_out(out, "out")?; let value = p.phase(); phase(out, value); Ok(()) }), detail) }
/// Read one letter code at qubit q.
/// # Safety
/// `p` must satisfy the crate storage contract; `out` must hold one writable i32. `detail` is null, or aligned
/// and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_letter(p: *const RmPauliString, q: usize, out: *mut i32, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(scalar(&["p", "q", "out"], out, || { Ok(match pauli_in(p, "p")?.letter(q)? { Letter::I => 0, Letter::X => 1,
    Letter::Y => 2, Letter::Z => 3, }) }), detail) }
/// Set one letter code at qubit q.
/// # Safety
/// `p` must satisfy the crate storage contract for a writable string. `detail` is null, or aligned and valid
/// for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_set_letter(p: *mut RmPauliString, q: usize, letter: i32, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["p", "q", "letter"], || { let raw = descriptor(p, "p")?; separate(raw, &[], "p")?; let letter = match letter {
    0 => Letter::I, 1 => Letter::X, 2 => Letter::Y, 3 => Letter::Z, _ => return Err(invalid("letter", "unknown letter code")), };
    pauli_mut(raw, false)?.set_letter(q, letter) }), detail) }
/// Count nonidentity qubits.
/// # Safety
/// `p` must satisfy the crate storage contract; `out` must hold one writable usize. `detail` is null, or aligned
/// and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_weight(p: *const RmPauliString, out: *mut usize, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(scalar(&["p", "out"], out, || { Ok(ricemath_pauli::weight(&pauli_in(p, "p")?)) }), detail) }
/// Write increasing support qubit indices and their count.
/// # Safety
/// `p` must satisfy the crate storage contract; `out` holds `out_len` exclusive usize values,
/// and `count` holds one exclusive usize, disjoint from out and the input. `detail` is null, or aligned and
/// valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_support( p: *const RmPauliString, out: *mut usize, out_len: usize, count: *mut usize,
    detail: *mut RmPauliErrorDetail, ) -> i32 {
    let inputs = &["p", "out", "out_len", "count"];
    let result = if out.is_null() { Err(null("out", "out", inputs)) } else if count.is_null() { Err(null("count", "count", inputs)) }
    else { call(inputs, || { let p = pauli_in(p, "p")?; let weight = ricemath_pauli::weight(&p);
    if out_len < weight { return Err(Error::BufferTooSmall { needed: weight, found: out_len, }); }
    for (i, q) in ricemath_pauli::support(&p).enumerate() { store(out.wrapping_add(i), q); } store(count, weight); Ok(()) }) };
    finish(result, detail) }
/// Multiply two strings, preserving the exact phase exponent.
/// # Safety
/// Inputs and output must satisfy the crate storage contract, including exclusive output storage. `detail` is
/// null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_product( a: *const RmPauliString, b: *const RmPauliString, out: *mut RmPauliString,
    detail: *mut RmPauliErrorDetail, ) -> i32 {
    finish(call(&["a", "b", "out"], || { let raw = descriptor(out, "out")?;
    separate(raw, &[descriptor(a, "a")?, descriptor(b, "b")?], "out")?; let a = pauli_in(a, "a")?; let b = pauli_in(b, "b")?;
    let mut p = pauli_out(out, "out")?; ricemath_pauli::product(&a, &b, &mut p)?; let value = p.phase(); phase(out, value); Ok(())
    }), detail) }
/// Return the symplectic inner product, 0 or 1.
/// # Safety
/// Inputs must satisfy the crate storage contract; `out` must hold one exclusive writable u8. `detail` is null,
/// or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_symplectic_inner_product( a: *const RmPauliString, b: *const RmPauliString, out: *mut u8,
    detail: *mut RmPauliErrorDetail, ) -> i32 { finish(scalar(&["a", "b", "out"], out, || {
    ricemath_pauli::symplectic_inner_product(&pauli_in(a, "a")?, &pauli_in(b, "b")?) }), detail) }
/// Return 1 when strings commute, otherwise 0.
/// # Safety
/// Inputs must satisfy the crate storage contract; `out` must hold one exclusive writable i32. `detail` is null,
/// or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_commutes( a: *const RmPauliString, b: *const RmPauliString, out: *mut i32,
    detail: *mut RmPauliErrorDetail, ) -> i32 { finish(scalar(&["a", "b", "out"], out, || {
    Ok(i32::from(ricemath_pauli::commutes( &pauli_in(a, "a")?, &pauli_in(b, "b")?, )?)) }), detail) }
#[rustfmt::skip]
fn tdesc(t: *const RmPauliTableau, arg: &'static str) -> Result<(RmPauliTableau, usize, usize), Error> { let t = read(t, arg)?;
    if !(1..=RM_PAULI_MAX_QUBITS).contains(&t.n) { return Err(invalid(arg, "the number of qubits must be 1 to MAX_QUBITS")); }
    if t.bits.is_null() || t.signs.is_null() { return Err(invalid(arg, "null pointer")); }
    let (bl, sl) = (ricemath_pauli::tableau_bits_len(t.n)?, ricemath_pauli::tableau_signs_len(t.n)?);
    if !disjoint(t.bits, bl, t.signs, sl) { return Err(invalid(arg, "the output storage overlaps an input")); } Ok((t, bl, sl)) }
#[rustfmt::skip]
fn tableau_in<'a>(t: *const RmPauliTableau, arg: &'static str) -> Result<Tableau<&'a [u64]>, Error> { let (t, bl, sl) = tdesc(t, arg)?;
    // SAFETY: Validated n bounds the length; the C contract supplies live readable words.
    let bits = unsafe { core::slice::from_raw_parts(t.bits, bl) };
    // SAFETY: As for bits; signs is disjoint from bits.
    let signs = unsafe { core::slice::from_raw_parts(t.signs, sl) }; Tableau::new(t.n, bits, signs) }
#[rustfmt::skip]
fn tableau_mut<'a>(t: *mut RmPauliTableau, arg: &'static str) -> Result<Tableau<&'a mut [u64]>, Error> { let (t, bl, sl) = tdesc(t, arg)?;
    // SAFETY: Validated n bounds the length; the C contract supplies exclusive live words.
    let bits = unsafe { core::slice::from_raw_parts_mut(t.bits, bl) };
    // SAFETY: signs is disjoint from bits (checked); the C contract supplies exclusive live words.
    let signs = unsafe { core::slice::from_raw_parts_mut(t.signs, sl) }; Tableau::new(t.n, bits, signs) }
#[rustfmt::skip]
fn tableau_out<'a>(t: *mut RmPauliTableau, arg: &'static str) -> Result<Tableau<&'a mut [u64]>, Error> { let (t, bl, sl) = tdesc(t, arg)?;
    // SAFETY: Validated n bounds the length; the C contract supplies exclusive live words.
    let bits = unsafe { core::slice::from_raw_parts_mut(t.bits, bl) };
    // SAFETY: signs is disjoint from bits (checked); the C contract supplies exclusive live words.
    let signs = unsafe { core::slice::from_raw_parts_mut(t.signs, sl) }; Tableau::identity(t.n, bits, signs) }
#[rustfmt::skip]
fn gate_of(g: &RmPauliGate, arg: &'static str) -> Result<Gate, Error> { Ok(match g.kind { 0 => Gate::H(g.a), 1 => Gate::S(g.a),
    2 => Gate::SDag(g.a), 3 => Gate::X(g.a), 4 => Gate::Y(g.a), 5 => Gate::Z(g.a), 6 => Gate::Cx(g.a, g.b), 7 => Gate::Cz(g.a, g.b),
    8 => Gate::Swap(g.a, g.b), _ => return Err(invalid(arg, "unknown gate kind")), }) }
macro_rules! gate1 {
    ($doc:literal, $name:ident, $core:path, $q:ident) => {
        #[doc = $doc]
        /// # Safety
        /// `t` must satisfy the crate storage contract for a writable tableau. `detail` is null, or aligned and valid
        /// for a write of one struct, and it does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            t: *mut RmPauliTableau,
            $q: usize,
            detail: *mut RmPauliErrorDetail,
        ) -> i32 {
            finish(
                call(&["t", stringify!($q)], || {
                    $core(&mut tableau_mut(t, "t")?, $q)
                }),
                detail,
            )
        }
    };
}
macro_rules! gate2 {
    ($doc:literal, $name:ident, $core:path, $a:ident, $b:ident) => {
        #[doc = $doc]
        /// # Safety
        /// `t` must satisfy the crate storage contract for a writable tableau. `detail` is null, or aligned and valid
        /// for a write of one struct, and it does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            t: *mut RmPauliTableau,
            $a: usize,
            $b: usize,
            detail: *mut RmPauliErrorDetail,
        ) -> i32 {
            finish(
                call(&["t", stringify!($a), stringify!($b)], || {
                    $core(&mut tableau_mut(t, "t")?, $a, $b)
                }),
                detail,
            )
        }
    };
}
#[rustfmt::skip]
gate1!("Apply H to qubit q.", rm_pauli_apply_h, ricemath_pauli::apply_h, q);
#[rustfmt::skip]
gate1!("Apply S to qubit q.", rm_pauli_apply_s, ricemath_pauli::apply_s, q);
#[rustfmt::skip]
gate1!("Apply S dagger to qubit q.", rm_pauli_apply_s_dag, ricemath_pauli::apply_s_dag, q);
#[rustfmt::skip]
gate1!("Apply X to qubit q.", rm_pauli_apply_x, ricemath_pauli::apply_x, q);
#[rustfmt::skip]
gate1!("Apply Y to qubit q.", rm_pauli_apply_y, ricemath_pauli::apply_y, q);
#[rustfmt::skip]
gate1!("Apply Z to qubit q.", rm_pauli_apply_z, ricemath_pauli::apply_z, q);
#[rustfmt::skip]
gate2!("Apply CX with control and target.", rm_pauli_apply_cx, ricemath_pauli::apply_cx, control, target);
#[rustfmt::skip]
gate2!("Apply CZ to qubits a and b.", rm_pauli_apply_cz, ricemath_pauli::apply_cz, a, b);
#[rustfmt::skip]
gate2!("Apply SWAP to qubits a and b.", rm_pauli_apply_swap, ricemath_pauli::apply_swap, a, b);
/// Set the tableau to the identity.
/// # Safety
/// `out` must satisfy the crate storage contract for a writable tableau. `detail` is null, or aligned and
/// valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_tableau_identity(out: *mut RmPauliTableau, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["out"], || { tableau_out(out, "out")?; Ok(()) }), detail) }
/// Check `bits_len` stored bit words of an `n`-qubit tableau; `out` gets 1 when symplectic, else 0.
/// # Safety
/// `bits` must point to `bits_len` readable words; `out` must hold one exclusive writable i32. `detail` is null,
/// or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_is_symplectic(n: usize, bits: *const u64, bits_len: usize, out: *mut i32,
    detail: *mut RmPauliErrorDetail, ) -> i32 { finish(scalar(&["n", "bits", "bits_len", "out"], out, || {
    if bits.is_null() { return Err(invalid("bits", "null pointer")); }
    // SAFETY: The C contract supplies bits_len live readable words.
    let words = unsafe { core::slice::from_raw_parts(bits, bits_len) }; Ok(i32::from(ricemath_pauli::is_symplectic(n, words)?)) }), detail) }
/// Copy row `r` of the tableau into `out`, which must have the same number of qubits.
/// # Safety
/// `t` and `out` must satisfy the crate storage contract, and `out` words must not overlap `t` words. `detail`
/// is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_tableau_row(t: *const RmPauliTableau, r: usize, out: *mut RmPauliString,
    detail: *mut RmPauliErrorDetail, ) -> i32 { finish(call(&["t", "r", "out"], || {
    let tab = tableau_in(t, "t")?; let o = descriptor(out, "out")?;
    if o.n != tab.n() { return Err(Error::SizeMismatch { name: "out", expected: tab.n(), found: o.n }); }
    let row = tab.row(r)?; separate(o, &[], "out")?; let w = ricemath_pauli::words(o.n);
    for word in [o.x, o.z] { for input in [tab.bits(), tab.signs()] { if !disjoint(word, w, input.as_ptr(), input.len()) {
    return Err(invalid("out", "the output storage overlaps an input")); } } }
    // SAFETY: o.x is validated, disjoint from every other range, and the C contract supplies exclusive words.
    let x = unsafe { core::slice::from_raw_parts_mut(o.x, w) };
    // SAFETY: As for x.
    let z = unsafe { core::slice::from_raw_parts_mut(o.z, w) };
    for (d, s) in x.iter_mut().zip(row.x()) { *d = *s; } for (d, s) in z.iter_mut().zip(row.z()) { *d = *s; }
    phase(out, row.phase()); Ok(()) }), detail) }
/// Apply one gate to the tableau.
/// # Safety
/// `t` must satisfy the crate storage contract for a writable tableau; `gate` must point to one live descriptor.
/// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_apply_gate(t: *mut RmPauliTableau, gate: *const RmPauliGate, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["t", "gate"], || { let mut tab = tableau_mut(t, "t")?; let g = read(gate, "gate")?;
    let g = gate_of(&g, "gate")?; ricemath_pauli::apply_gate(&mut tab, g) }), detail) }
/// Apply gates in time order; every gate is checked before any gate is applied.
/// # Safety
/// `t` must satisfy the crate storage contract for a writable tableau; `gates` must point to `gates_len` live
/// descriptors. `detail` is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_apply_circuit(t: *mut RmPauliTableau, gates: *const RmPauliGate, gates_len: usize,
    detail: *mut RmPauliErrorDetail, ) -> i32 { finish(call(&["t", "gates", "gates_len"], || {
    let mut tab = tableau_mut(t, "t")?; if gates.is_null() { return Err(invalid("gates", "null pointer")); }
    // SAFETY: The C contract supplies gates_len live readable descriptors.
    let list = unsafe { core::slice::from_raw_parts(gates, gates_len) };
    for g in list { gate_of(g, "gates")?.check(tab.n())?; }
    for chunk in list.chunks(64) { let mut buf = [Gate::H(0); 64];
    for (d, g) in buf.iter_mut().zip(chunk) { *d = gate_of(g, "gates")?; }
    ricemath_pauli::apply_circuit(&mut tab, buf.get(..chunk.len()).ok_or_else(|| invalid("gates", "chunk"))?)?; } Ok(()) }), detail) }
/// A C function that gives independent uniform 64-bit words; it must not unwind.
pub type RmPauliRng = Option<unsafe extern "C" fn(ctx: *mut c_void) -> u64>;
// The gate buffer of `rm_pauli_synthesize` holds core gates first, then descriptors, in the same slots.
const _: () = assert!(
    size_of::<Gate>() <= size_of::<RmPauliGate>()
        && align_of::<Gate>() <= align_of::<RmPauliGate>()
);
type Span = (*const u64, usize);
#[rustfmt::skip]
fn tr(d: (RmPauliTableau, usize, usize)) -> [Span; 2] { [(d.0.bits.cast_const(), d.1), (d.0.signs.cast_const(), d.2)] }
#[rustfmt::skip]
fn pr(p: RmPauliString) -> [Span; 2] { let w = ricemath_pauli::words(p.n); [(p.x.cast_const(), w), (p.z.cast_const(), w)] }
#[rustfmt::skip]
fn clear_of(out: [Span; 2], ins: &[[Span; 2]], arg: &'static str) -> Result<(), Error> {
    if out.iter().any(|o| ins.iter().flatten().any(|i| !disjoint(o.0, o.1, i.0, i.1))) {
    return Err(invalid(arg, "the output storage overlaps an input")); } Ok(()) }
/// Conjugate a Pauli string by the tableau; core function `conjugate`.
/// # Safety
/// `t` and `p` must satisfy the crate storage contract; `out` must be a writable string with exclusive words. `detail`
/// is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_conjugate(t: *const RmPauliTableau, p: *const RmPauliString, out: *mut RmPauliString,
    detail: *mut RmPauliErrorDetail, ) -> i32 { finish(call(&["t", "p", "out"], || {
    let (td, pd, od) = (tdesc(t, "t")?, descriptor(p, "p")?, descriptor(out, "out")?); clear_of(pr(od), &[tr(td), pr(pd)], "out")?;
    let (tab, pin) = (tableau_in(t, "t")?, pauli_in(p, "p")?); let mut o = pauli_out(out, "out")?;
    ricemath_pauli::conjugate(&tab, &pin, &mut o)?; let v = o.phase(); phase(out, v); Ok(()) }), detail) }
/// Compose two tableaux, `first` then `second`; core function `compose`.
/// # Safety
/// Inputs and output must satisfy the crate storage contract, including exclusive output words. `detail` is null,
/// or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_compose(first: *const RmPauliTableau, second: *const RmPauliTableau, out: *mut RmPauliTableau,
    detail: *mut RmPauliErrorDetail, ) -> i32 { finish(call(&["first", "second", "out"], || {
    let (a, b, o) = (tdesc(first, "first")?, tdesc(second, "second")?, tdesc(out, "out")?); clear_of(tr(o), &[tr(a), tr(b)], "out")?;
    let (a, b) = (tableau_in(first, "first")?, tableau_in(second, "second")?);
    ricemath_pauli::compose(&a, &b, &mut tableau_out(out, "out")?) }), detail) }
/// Invert a tableau; core function `inverse`.
/// # Safety
/// `t` and `out` must satisfy the crate storage contract, including exclusive output words. `detail` is null, or
/// aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_inverse(t: *const RmPauliTableau, out: *mut RmPauliTableau, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["t", "out"], || { let (a, o) = (tdesc(t, "t")?, tdesc(out, "out")?); clear_of(tr(o), &[tr(a)], "out")?;
    let tab = tableau_in(t, "t")?; ricemath_pauli::inverse(&tab, &mut tableau_out(out, "out")?) }), detail) }
/// Fill a tableau with a random Clifford; core function `random_clifford`. `ctx` is passed to `rng` and may be null.
/// # Safety
/// `out` must satisfy the crate storage contract; `rng` must be null or a C function that does not unwind. `detail`
/// is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_random_clifford(out: *mut RmPauliTableau, rng: RmPauliRng, ctx: *mut c_void,
    detail: *mut RmPauliErrorDetail, ) -> i32 { let inputs = &["out", "rng", "ctx"];
    finish(match rng { None => Err(null("rng", "rng", inputs)), Some(f) => call(inputs, || { let mut t = tableau_out(out, "out")?;
    // SAFETY: The C contract says rng is a live C function that accepts ctx and does not unwind.
    ricemath_pauli::random_clifford(&mut t, &mut || unsafe { f(ctx) }) }), }, detail) }
#[rustfmt::skip]
fn export_gate(g: Gate) -> Result<RmPauliGate, Error> { let (kind, a, b) = match g { Gate::H(q) => (0, q, 0), Gate::S(q) => (1, q, 0),
    Gate::SDag(q) => (2, q, 0), Gate::X(q) => (3, q, 0), Gate::Y(q) => (4, q, 0), Gate::Z(q) => (5, q, 0), Gate::Cx(a, b) => (6, a, b),
    Gate::Cz(a, b) => (7, a, b), Gate::Swap(a, b) => (8, a, b), _ => return Err(invalid("gates", "unknown gate kind")), };
    Ok(RmPauliGate { kind, a, b }) }
/// Synthesize a circuit for the tableau into the caller gate buffer; core function `synthesize`. The buffer may change on an error.
/// # Safety
/// `t` and `work` must satisfy the crate storage contract; `gates` holds `gates_len` writable descriptors and `count`
/// one usize, all exclusive. `detail` is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_synthesize(t: *const RmPauliTableau, work: *mut RmPauliTableau, gates: *mut RmPauliGate,
    gates_len: usize, count: *mut usize, detail: *mut RmPauliErrorDetail, ) -> i32 { let inputs = &["t", "work", "gates", "gates_len", "count"];
    finish(if gates.is_null() { Err(null("gates", "gates", inputs)) } else if count.is_null() { Err(null("count", "count", inputs)) }
    else { call(inputs, || { let (a, w) = (tdesc(t, "t")?, tdesc(work, "work")?); clear_of(tr(w), &[tr(a)], "work")?;
    let tab = tableau_in(t, "t")?; let mut wk = tableau_out(work, "work")?; let g = gates.cast::<Gate>();
    for i in 0..gates_len { store(g.wrapping_add(i), Gate::H(0)); }
    // SAFETY: Every one of the gates_len slots holds a valid Gate, and a Gate fits a descriptor slot (const assertion above).
    let list = unsafe { core::slice::from_raw_parts_mut(g, gates_len) };
    let m = ricemath_pauli::synthesize(&tab, &mut wk, list)?;
    // Convert from the last gate down: slot i of descriptors starts at or after the end of each Gate j < i, and gates j > i were read.
    for i in (0..m).rev() { let d = export_gate(read(g.wrapping_add(i).cast_const(), "gates")?)?; store(gates.wrapping_add(i), d); }
    store(count, m); Ok(()) }) }, detail) }
#[rustfmt::skip]
fn text_in<'a>(s: *const c_char, s_len: usize) -> Result<&'a str, Error> {
    // SAFETY: The C contract supplies s_len live readable bytes at s, which the caller checked is not null.
    let bytes = unsafe { core::slice::from_raw_parts(s.cast::<u8>(), s_len) };
    core::str::from_utf8(bytes).map_err(|e| Error::Parse { position: e.valid_up_to(), reason: "not ASCII" }) }
#[rustfmt::skip]
fn set_n(out: *mut RmPauliTableau, n: usize) {
    // SAFETY: A validated writable descriptor remains live; only its n field is written.
    store(unsafe { &raw mut (*out).n }, n); }
#[rustfmt::skip]
fn words_out<'a>(o: RmPauliString, len: usize) -> Result<(&'a mut [u64], &'a mut [u64]), Error> {
    if o.x.is_null() || o.z.is_null() { return Err(invalid("out", if o.x.is_null() { "null x" } else { "null z" })); }
    if !disjoint(o.x, len, o.z, len) { return Err(invalid("out", "the output storage overlaps an input")); }
    // SAFETY: The C contract supplies len exclusive writable words at x.
    let x = unsafe { core::slice::from_raw_parts_mut(o.x, len) };
    // SAFETY: As for x; z is disjoint from x (checked).
    let z = unsafe { core::slice::from_raw_parts_mut(o.z, len) }; Ok((x, z)) }
/// Parse the text of a Pauli string; core function `parse_pauli`. Writes `out.n` and `out.phase` on success.
/// # Safety
/// `s` holds `s_len` readable bytes; `out.x` and `out.z` hold `words_len` exclusive writable words each. `detail` is
/// null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_parse_pauli(s: *const c_char, s_len: usize, out: *mut RmPauliString, words_len: usize,
    detail: *mut RmPauliErrorDetail, ) -> i32 { let inputs = &["s", "s_len", "out", "words_len"];
    finish(if s.is_null() { Err(null("s", "s", inputs)) } else { call(inputs, || { let text = text_in(s, s_len)?;
    let (x, z) = words_out(read(out, "out")?, words_len)?; let p = ricemath_pauli::parse_pauli(text, x, z)?; let (n, v) = (p.n(), p.phase());
    // SAFETY: A validated writable descriptor remains live; only its n field is written.
    store(unsafe { &raw mut (*out).n }, n); phase(out, v); Ok(()) }) }, detail) }
struct Count(usize);
impl core::fmt::Write for Count {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.0 = self.0.checked_add(s.len()).ok_or(core::fmt::Error)?;
        Ok(())
    }
}
struct Sink<'a>(&'a mut [u8], usize);
impl core::fmt::Write for Sink<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.1.checked_add(s.len()).ok_or(core::fmt::Error)?;
        self.0
            .get_mut(self.1..end)
            .ok_or(core::fmt::Error)?
            .copy_from_slice(s.as_bytes());
        self.1 = end;
        Ok(())
    }
}
// Two passes: count the length L, then write the text and a 0 byte; Ok(false) means the core writer failed.
#[rustfmt::skip]
fn text_out(buf: *mut c_char, buf_len: usize, len: *mut usize, f: impl Fn(&mut dyn core::fmt::Write) -> core::fmt::Result) -> Result<bool, Error> {
    let mut c = Count(0); if f(&mut c).is_err() { return Ok(false); } let need = c.0.saturating_add(1);
    if buf_len < need { return Err(Error::BufferTooSmall { needed: need, found: buf_len }); }
    // SAFETY: The C contract supplies buf_len exclusive writable bytes at buf, which the caller checked is not null.
    let mut s = Sink(unsafe { core::slice::from_raw_parts_mut(buf.cast::<u8>(), buf_len) }, 0);
    if f(&mut s).is_err() || core::fmt::Write::write_char(&mut s, '\0').is_err() { return Ok(false); } store(len, c.0); Ok(true) }
#[rustfmt::skip]
fn text_result(bad: bool, r: Result<(), Fault>) -> Result<(), Fault> {
    if bad && r.is_ok() { Err(layer(RM_PAULI_UNKNOWN_ERROR, "", "")) } else { r } }
/// Write the text of a Pauli string and a 0 byte; core function `write_pauli`. `*len` is the length without the 0 byte.
/// # Safety
/// `p` must satisfy the crate storage contract; `buf` holds `buf_len` writable bytes; `len` holds one usize. `detail`
/// is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_write_pauli(p: *const RmPauliString, buf: *mut c_char, buf_len: usize, len: *mut usize,
    detail: *mut RmPauliErrorDetail, ) -> i32 { let inputs = &["p", "buf", "buf_len", "len"]; let mut bad = false;
    let r = if buf.is_null() { Err(null("buf", "buf", inputs)) } else if len.is_null() { Err(null("len", "len", inputs)) }
    else { call(inputs, || { let p = pauli_in(p, "p")?;
    bad = !text_out(buf, buf_len, len, |mut w| ricemath_pauli::write_pauli(&p, &mut w))?; Ok(()) }) }; finish(text_result(bad, r), detail) }
/// Parse the text of a tableau; core function `parse_tableau`. Writes `out.n` on success; the words may change on an error.
/// # Safety
/// `s` holds `s_len` readable bytes; `out.bits` and `out.signs` hold `bits_len` and `signs_len` exclusive writable words.
/// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_parse_tableau(s: *const c_char, s_len: usize, out: *mut RmPauliTableau, bits_len: usize,
    signs_len: usize, detail: *mut RmPauliErrorDetail, ) -> i32 { let inputs = &["s", "s_len", "out", "bits_len", "signs_len"];
    finish(if s.is_null() { Err(null("s", "s", inputs)) } else { call(inputs, || { let text = text_in(s, s_len)?; let o = read(out, "out")?;
    if o.bits.is_null() || o.signs.is_null() { return Err(invalid("out", "null pointer")); }
    if !disjoint(o.bits, bits_len, o.signs, signs_len) { return Err(invalid("out", "the output storage overlaps an input")); }
    // SAFETY: The C contract supplies bits_len exclusive writable words at bits.
    let bits = unsafe { core::slice::from_raw_parts_mut(o.bits, bits_len) };
    // SAFETY: As for bits; signs is disjoint from bits (checked).
    let signs = unsafe { core::slice::from_raw_parts_mut(o.signs, signs_len) };
    let n = ricemath_pauli::parse_tableau(text, bits, signs)?.n(); set_n(out, n); Ok(()) }) }, detail) }
/// Write the text of a tableau and a 0 byte; core function `write_tableau`. `*len` is the length without the 0 byte.
/// # Safety
/// `t` must satisfy the crate storage contract; `buf` holds `buf_len` writable bytes; `len` holds one usize. `detail`
/// is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_write_tableau(t: *const RmPauliTableau, buf: *mut c_char, buf_len: usize, len: *mut usize,
    detail: *mut RmPauliErrorDetail, ) -> i32 { let inputs = &["t", "buf", "buf_len", "len"]; let mut bad = false;
    let r = if buf.is_null() { Err(null("buf", "buf", inputs)) } else if len.is_null() { Err(null("len", "len", inputs)) }
    else { call(inputs, || { let tab = tableau_in(t, "t")?;
    bad = !text_out(buf, buf_len, len, |mut w| ricemath_pauli::write_tableau(&tab, &mut w))?; Ok(()) }) }; finish(text_result(bad, r), detail) }
/// Extract the error kind from a status code.
#[must_use]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_pauli_error_kind(code: i32) -> i32 { code & 255 }
/// Return the static NUL-terminated error kind name.
#[must_use]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_pauli_error_kind_name(code: i32) -> *const c_char { match rm_pauli_error_kind(code) { 0 => c"ok",
    1 => c"invalid_input", 2 => c"size_mismatch", 3 => c"not_symplectic", 4 => c"parse", 5 => c"buffer_too_small",
    6 => c"null_pointer", 7 => c"panic", 8 => c"unknown_error", _ => c"unknown", } .as_ptr() }
/// Return the static NUL-terminated library version.
#[must_use]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_pauli_version() -> *const c_char { const VERSION: &CStr =
    match CStr::from_bytes_with_nul(concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes()) { Ok(v) => v, Err(_) => c"", };
    VERSION.as_ptr() }
#[rustfmt::skip]
gate1!("Apply sqrt(X) to qubit q.", rm_pauli_apply_sqrt_x, ricemath_pauli::single::apply_sqrt_x, q);
#[rustfmt::skip]
gate1!("Apply sqrt(X) dagger to qubit q.", rm_pauli_apply_sqrt_x_dag, ricemath_pauli::single::apply_sqrt_x_dag, q);
#[rustfmt::skip]
gate1!("Apply sqrt(Y) to qubit q.", rm_pauli_apply_sqrt_y, ricemath_pauli::single::apply_sqrt_y, q);
#[rustfmt::skip]
gate1!("Apply sqrt(Y) dagger to qubit q.", rm_pauli_apply_sqrt_y_dag, ricemath_pauli::single::apply_sqrt_y_dag, q);
/// Pull a Pauli string back through the tableau; core function `conjugate_inverse`. `work` needs `2 * words(n)` words.
/// # Safety
/// `t` and `p` must satisfy the crate storage contract; `out` must be a writable string with exclusive words; `work`
/// must point to `work_len` exclusive writable words. `detail` is null, or aligned and valid for a write of one
/// struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_conjugate_inverse(t: *const RmPauliTableau, p: *const RmPauliString, out: *mut RmPauliString,
    work: *mut u64, work_len: usize, detail: *mut RmPauliErrorDetail, ) -> i32 {
    let inputs = &["t", "p", "out", "work", "work_len"];
    finish(if work.is_null() { Err(null("work", "work", inputs)) } else { call(inputs, || {
    let (td, pd, od) = (tdesc(t, "t")?, descriptor(p, "p")?, descriptor(out, "out")?); clear_of(pr(od), &[tr(td), pr(pd)], "out")?;
    let (tab, pin) = (tableau_in(t, "t")?, pauli_in(p, "p")?); let mut o = pauli_out(out, "out")?;
    // SAFETY: The C contract supplies work_len live exclusive writable words.
    let scratch = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
    ricemath_pauli::inverse::conjugate_inverse(&tab, &pin, &mut o, scratch)?; let v = o.phase(); phase(out, v); Ok(()) }) }, detail) }
/// Fill a Pauli string with a random one; core function `random_pauli`. `ctx` is passed to `rng` and may be null.
/// # Safety
/// `out` must be a writable string with exclusive words; `rng` must be null or a C function that does not unwind. `detail`
/// is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_random_pauli(out: *mut RmPauliString, rng: RmPauliRng, ctx: *mut c_void,
    detail: *mut RmPauliErrorDetail, ) -> i32 { let inputs = &["out", "rng", "ctx"];
    finish(match rng { None => Err(null("rng", "rng", inputs)), Some(f) => call(inputs, || { let mut o = pauli_out(out, "out")?;
    // SAFETY: The C contract says rng is a live C function that accepts ctx and does not unwind.
    ricemath_pauli::random::random_pauli(&mut o, &mut || unsafe { f(ctx) })?; let v = o.phase(); phase(out, v); Ok(()) }), }, detail) }
/// Fill a Pauli string with a random nonidentity one; core function `random_pauli_nonidentity`. `ctx` is passed to `rng`.
/// # Safety
/// `out` must be a writable string with exclusive words; `rng` must be null or a C function that does not unwind. `detail`
/// is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_random_pauli_nonidentity(out: *mut RmPauliString, rng: RmPauliRng, ctx: *mut c_void,
    detail: *mut RmPauliErrorDetail, ) -> i32 { let inputs = &["out", "rng", "ctx"];
    finish(match rng { None => Err(null("rng", "rng", inputs)), Some(f) => call(inputs, || { let mut o = pauli_out(out, "out")?;
    // SAFETY: The C contract says rng is a live C function that accepts ctx and does not unwind.
    ricemath_pauli::random::random_pauli_nonidentity(&mut o, &mut || unsafe { f(ctx) })?; let v = o.phase(); phase(out, v); Ok(()) }), }, detail) }
#[rustfmt::skip]
gate2!("Apply CY with control and target.", rm_pauli_apply_cy, ricemath_pauli::two::apply_cy, control, target);
#[rustfmt::skip]
gate2!("Apply iSWAP to qubits a and b.", rm_pauli_apply_iswap, ricemath_pauli::two::apply_iswap, a, b);
#[rustfmt::skip]
gate2!("Apply iSWAP dagger to qubits a and b.", rm_pauli_apply_iswap_dag, ricemath_pauli::two::apply_iswap_dag, a, b);
#[rustfmt::skip]
gate2!("Apply sqrt(XX) to qubits a and b.", rm_pauli_apply_sqrt_xx, ricemath_pauli::two::apply_sqrt_xx, a, b);
#[rustfmt::skip]
gate2!("Apply sqrt(XX) dagger to qubits a and b.", rm_pauli_apply_sqrt_xx_dag, ricemath_pauli::two::apply_sqrt_xx_dag, a, b);
#[rustfmt::skip]
gate2!("Apply sqrt(YY) to qubits a and b.", rm_pauli_apply_sqrt_yy, ricemath_pauli::two::apply_sqrt_yy, a, b);
#[rustfmt::skip]
gate2!("Apply sqrt(YY) dagger to qubits a and b.", rm_pauli_apply_sqrt_yy_dag, ricemath_pauli::two::apply_sqrt_yy_dag, a, b);
#[rustfmt::skip]
gate2!("Apply sqrt(ZZ) to qubits a and b.", rm_pauli_apply_sqrt_zz, ricemath_pauli::two::apply_sqrt_zz, a, b);
#[rustfmt::skip]
gate2!("Apply sqrt(ZZ) dagger to qubits a and b.", rm_pauli_apply_sqrt_zz_dag, ricemath_pauli::two::apply_sqrt_zz_dag, a, b);
#[rustfmt::skip]
sized!("Maximum gate count of a Pauli-to-Z circuit.",rm_pauli_pauli_to_z_bound,ricemath_pauli::synthesis::pauli_to_z_bound,n);
/// Parse the text of a Pauli string; core function `parse_pauli_sparse`. Writes `out.n` and `out.phase` on success.
/// # Safety
/// `s` holds `s_len` readable bytes; `out.x` and `out.z` hold `words_len` exclusive writable words each. `detail` is
/// null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_parse_pauli_sparse(s: *const c_char, s_len: usize, n: usize, out: *mut RmPauliString, words_len: usize,
    detail: *mut RmPauliErrorDetail, ) -> i32 { let inputs = &["s", "s_len", "n", "out", "words_len"];
    finish(if s.is_null() { Err(null("s", "s", inputs)) } else { call(inputs, || { let text = text_in(s, s_len)?;
    let (x, z) = words_out(read(out, "out")?, words_len)?; let p = ricemath_pauli::text::parse_pauli_sparse(text, n, x, z)?; let (n, v) = (p.n(), p.phase());
    // SAFETY: A validated writable descriptor remains live; only its n field is written.
    store(unsafe { &raw mut (*out).n }, n); phase(out, v); Ok(()) }) }, detail) }
/// Parse the text of a Pauli string; core function `parse_pauli_reversed`. Writes `out.n` and `out.phase` on success.
/// # Safety
/// `s` holds `s_len` readable bytes; `out.x` and `out.z` hold `words_len` exclusive writable words each. `detail` is
/// null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_parse_pauli_reversed(s: *const c_char, s_len: usize, out: *mut RmPauliString, words_len: usize,
    detail: *mut RmPauliErrorDetail, ) -> i32 { let inputs = &["s", "s_len", "out", "words_len"];
    finish(if s.is_null() { Err(null("s", "s", inputs)) } else { call(inputs, || { let text = text_in(s, s_len)?;
    let (x, z) = words_out(read(out, "out")?, words_len)?; let p = ricemath_pauli::text::parse_pauli_reversed(text, x, z)?; let (n, v) = (p.n(), p.phase());
    // SAFETY: A validated writable descriptor remains live; only its n field is written.
    store(unsafe { &raw mut (*out).n }, n); phase(out, v); Ok(()) }) }, detail) }
/// Write the text of a Pauli string and a 0 byte; core function `write_pauli_sparse`. `*len` is the length without the 0 byte.
/// # Safety
/// `p` must satisfy the crate storage contract; `buf` holds `buf_len` writable bytes; `len` holds one usize. `detail`
/// is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_write_pauli_sparse(p: *const RmPauliString, buf: *mut c_char, buf_len: usize, len: *mut usize,
    detail: *mut RmPauliErrorDetail, ) -> i32 { let inputs = &["p", "buf", "buf_len", "len"]; let mut bad = false;
    let r = if buf.is_null() { Err(null("buf", "buf", inputs)) } else if len.is_null() { Err(null("len", "len", inputs)) }
    else { call(inputs, || { let p = pauli_in(p, "p")?;
    bad = !text_out(buf, buf_len, len, |mut w| ricemath_pauli::text::write_pauli_sparse(&p, &mut w))?; Ok(()) }) }; finish(text_result(bad, r), detail) }
/// Write the text of a Pauli string and a 0 byte; core function `write_pauli_reversed`. `*len` is the length without the 0 byte.
/// # Safety
/// `p` must satisfy the crate storage contract; `buf` holds `buf_len` writable bytes; `len` holds one usize. `detail`
/// is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_write_pauli_reversed(p: *const RmPauliString, buf: *mut c_char, buf_len: usize, len: *mut usize,
    detail: *mut RmPauliErrorDetail, ) -> i32 { let inputs = &["p", "buf", "buf_len", "len"]; let mut bad = false;
    let r = if buf.is_null() { Err(null("buf", "buf", inputs)) } else if len.is_null() { Err(null("len", "len", inputs)) }
    else { call(inputs, || { let p = pauli_in(p, "p")?;
    bad = !text_out(buf, buf_len, len, |mut w| ricemath_pauli::text::write_pauli_reversed(&p, &mut w))?; Ok(()) }) }; finish(text_result(bad, r), detail) }
#[rustfmt::skip]
fn gate_list<'a>(gates: *const RmPauliGate, len: usize, n: usize) -> Result<&'a [RmPauliGate], Error> {
    if gates.is_null() { return Err(invalid("gates", "null pointer")); }
    // SAFETY: The caller supplies len readable descriptors, including a nonnull pointer for an empty slice.
    let list = unsafe { core::slice::from_raw_parts(gates, len) };
    for g in list { gate_of(g, "gates")?.check(n)?; } Ok(list) }
#[rustfmt::skip]
fn packed_gates<'a>(gates: *mut RmPauliGate, len: usize) -> &'a mut [Gate] {
    let core = gates.cast::<Gate>(); for i in 0..len { store(core.wrapping_add(i), Gate::H(0)); }
    // SAFETY: Caller supplies exclusive descriptor storage; initialized core gates fit by the const assertion.
    unsafe { core::slice::from_raw_parts_mut(core, len) } }
#[rustfmt::skip]
fn unpack_gates(gates: *mut RmPauliGate, len: usize) -> Result<(), Error> {
    for i in (0..len).rev() { let g = read(gates.cast::<Gate>().wrapping_add(i), "gates")?;
    store(gates.wrapping_add(i), export_gate(g)?); } Ok(()) }
/// Write the inverse circuit in time order, with exactly one output slot per input.
/// # Safety
/// Inputs are readable; out holds `out_len` exclusive descriptors disjoint from inputs; detail is null or one exclusive writable detail struct.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_invert_circuit(n: usize, gates: *const RmPauliGate, gates_len: usize,
    out: *mut RmPauliGate, out_len: usize, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["n", "gates", "gates_len", "out", "out_len"], || {
    if out.is_null() { return Err(invalid("out", "null pointer")); }
    let list = gate_list(gates, gates_len, n)?;
    if out_len != gates_len { return Err(Error::SizeMismatch { name: "out", expected: gates_len, found: out_len }); }
    for (i, g) in list.iter().rev().enumerate() { let mut inverse = [Gate::H(0)];
    ricemath_pauli::circuit::invert_circuit(n, &[gate_of(g, "gates")?], &mut inverse)?;
    store(out.wrapping_add(i), export_gate(inverse[0])?); } Ok(()) }), detail) }
/// Cancel inverse pairs and write the retained prefix length.
/// # Safety
/// gates holds `gates_len` exclusive descriptors; count holds one exclusive usize.
/// detail is null or points to one exclusive writable detail struct.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_cancel_inverse_pairs(n: usize, gates: *mut RmPauliGate, gates_len: usize,
    count: *mut usize, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["n", "gates", "gates_len", "count"], || {
    if count.is_null() { return Err(invalid("count", "null pointer")); }
    gate_list(gates, gates_len, n)?;
    let core = gates.cast::<Gate>();
    for i in 0..gates_len { let g = gate_of(&read(gates.wrapping_add(i), "gates")?, "gates")?; store(core.wrapping_add(i), g); }
    // SAFETY: All slots hold valid Gate values; forward packing never overwrites an unread descriptor.
    let list = unsafe { core::slice::from_raw_parts_mut(core, gates_len) };
    let kept = ricemath_pauli::circuit::cancel_inverse_pairs(n, list)?;
    unpack_gates(gates, kept)?; store(count, kept); Ok(()) }), detail) }
/// Conjugate a Pauli string forward through a circuit.
/// # Safety
/// gates holds `gates_len` readable descriptors; p has exclusive writable words disjoint from gates.
/// detail is null or points to one exclusive writable detail struct.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_propagate_pauli(gates: *const RmPauliGate, gates_len: usize,
    p: *mut RmPauliString, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["gates", "gates_len", "p"], || {
    let n = pauli_in(p, "p")?.n(); let list = gate_list(gates, gates_len, n)?;
    let d = descriptor(p, "p")?; separate(d, &[], "p")?; let mut value = pauli_mut(d, false)?;
    for g in list { ricemath_pauli::circuit::propagate_pauli(&[gate_of(g, "gates")?], &mut value)?; }
    let v = value.phase(); phase(p, v); Ok(()) }), detail) }
/// Conjugate a Pauli string backward through a circuit.
/// # Safety
/// gates holds `gates_len` readable descriptors; p has exclusive writable words disjoint from gates.
/// detail is null or points to one exclusive writable detail struct.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_propagate_pauli_back(gates: *const RmPauliGate, gates_len: usize,
    p: *mut RmPauliString, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["gates", "gates_len", "p"], || {
    let n = pauli_in(p, "p")?.n(); let list = gate_list(gates, gates_len, n)?;
    let d = descriptor(p, "p")?; separate(d, &[], "p")?; let mut value = pauli_mut(d, false)?;
    for g in list.iter().rev() { ricemath_pauli::circuit::propagate_pauli_back(&[gate_of(g, "gates")?], &mut value)?; }
    let v = value.phase(); phase(p, v); Ok(()) }), detail) }
/// Build a Pauli-to-Z circuit and return its length and target qubit.
/// # Safety
/// p holds readable words; gates holds `gates_len` exclusive descriptors disjoint from p.
/// count and target each hold an exclusive usize; detail is null or one exclusive writable struct.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_pauli_to_z_circuit(p: *const RmPauliString, gates: *mut RmPauliGate,
    gates_len: usize, count: *mut usize, target: *mut usize, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["p", "gates", "gates_len", "count", "target"], || {
    if gates.is_null() { return Err(invalid("gates", "null pointer")); }
    if count.is_null() { return Err(invalid("count", "null pointer")); }
    if target.is_null() { return Err(invalid("target", "null pointer")); }
    let pin = pauli_in(p, "p")?;
    let (m, q) = ricemath_pauli::synthesis::pauli_to_z_circuit(&pin, packed_gates(gates, gates_len))?;
    unpack_gates(gates, m)?; store(count, m); store(target, q); Ok(()) }), detail) }
// Stabilizer states: a state is a tableau on caller storage (rows 0..n destabilizers, rows n..2n stabilizers).
#[rustfmt::skip]
sized!("Number of work words for a measurement.",rm_pauli_state_work_len,ricemath_pauli::state::state_work_len,n);
#[rustfmt::skip]
sized!("Number of row words for the canonical form.",rm_pauli_canonical_rows_len,ricemath_pauli::state::canonical_rows_len,n);
#[rustfmt::skip]
fn work_in<'a>(work: *mut u64, work_len: usize) -> Result<&'a mut [u64], Error> {
    if work.is_null() { return Err(invalid("work", "null pointer")); }
    // SAFETY: The C contract supplies work_len live exclusive writable words.
    Ok(unsafe { core::slice::from_raw_parts_mut(work, work_len) }) }
#[rustfmt::skip]
fn flag(p: *mut i32, name: &'static str) -> Result<*mut i32, Error> { if p.is_null() { Err(invalid(name, "null pointer")) } else { Ok(p) } }
#[rustfmt::skip]
fn put_measurement(m: &ricemath_pauli::state::Measurement, outcome: *mut i32, random: *mut i32) {
    store(outcome, i32::from(m.outcome)); store(random, i32::from(m.random)); }
/// Set the tableau to the state |0...0>; core function `state::zero_state`.
/// # Safety
/// `out` must satisfy the crate storage contract for a writable tableau. `detail` is null, or aligned and valid for a
/// write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_zero_state(out: *mut RmPauliTableau, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["out"], || { let (t, bl, sl) = tdesc(out, "out")?;
    // SAFETY: Validated n bounds the length; the C contract supplies exclusive live words.
    let bits = unsafe { core::slice::from_raw_parts_mut(t.bits, bl) };
    // SAFETY: signs is disjoint from bits (checked); the C contract supplies exclusive live words.
    let signs = unsafe { core::slice::from_raw_parts_mut(t.signs, sl) };
    ricemath_pauli::state::zero_state(t.n, bits, signs).map(|_| ()) }), detail) }
/// Apply one gate to the state; core function `state::apply_gate`.
/// # Safety
/// `t` must satisfy the crate storage contract for a writable tableau; `gate` must point to one live descriptor.
/// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_state_apply_gate(t: *mut RmPauliTableau, gate: *const RmPauliGate,
    detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["t", "gate"], || { let mut s = ricemath_pauli::state::State::from_tableau(tableau_mut(t, "t")?);
    let g = read(gate, "gate")?; let g = gate_of(&g, "gate")?; ricemath_pauli::state::apply_gate(&mut s, g) }), detail) }
/// Apply gates in time order to the state; every gate is checked before any gate is applied.
/// # Safety
/// `t` must satisfy the crate storage contract for a writable tableau; `gates` must point to `gates_len` live
/// descriptors. `detail` is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_state_apply_circuit(t: *mut RmPauliTableau, gates: *const RmPauliGate, gates_len: usize,
    detail: *mut RmPauliErrorDetail) -> i32 { finish(call(&["t", "gates", "gates_len"], || {
    let mut s = ricemath_pauli::state::State::from_tableau(tableau_mut(t, "t")?);
    if gates.is_null() { return Err(invalid("gates", "null pointer")); }
    // SAFETY: The C contract supplies gates_len live readable descriptors.
    let list = unsafe { core::slice::from_raw_parts(gates, gates_len) };
    for g in list { gate_of(g, "gates")?.check(s.n())?; }
    for chunk in list.chunks(64) { let mut buf = [Gate::H(0); 64];
    for (d, g) in buf.iter_mut().zip(chunk) { *d = gate_of(g, "gates")?; }
    ricemath_pauli::state::apply_circuit(&mut s, buf.get(..chunk.len()).ok_or_else(|| invalid("gates", "chunk"))?)?; }
    Ok(()) }), detail) }
/// Measure qubit `qubit` in the Z basis; `random_bit` (0 or 1) is the outcome when it is random. `outcome` is 1 for
/// the eigenvalue -1; `random` is 1 when the outcome was random. Core function `state::measure_z`.
/// # Safety
/// `t` must satisfy the crate storage contract for a writable tableau; `work` must point to `work_len` exclusive
/// writable words (`rm_pauli_state_work_len`); `outcome` and `random` must hold exclusive writable i32. `detail` is
/// null, or aligned and valid for a write of one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_measure_z(t: *mut RmPauliTableau, qubit: usize, random_bit: i32, work: *mut u64,
    work_len: usize, outcome: *mut i32, random: *mut i32, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["t", "qubit", "random_bit", "work", "work_len", "outcome", "random"], || {
    let (o, r) = (flag(outcome, "outcome")?, flag(random, "random")?);
    let mut s = ricemath_pauli::state::State::from_tableau(tableau_mut(t, "t")?);
    let m = ricemath_pauli::state::measure_z(&mut s, qubit, random_bit != 0, work_in(work, work_len)?)?;
    put_measurement(&m, o, r); Ok(()) }), detail) }
/// Measure a Pauli string; the phase of `p` must be 0 or 2 (a real sign). Core function `state::measure_pauli`.
/// # Safety
/// `t` and `p` must satisfy the crate storage contract; `work` must point to `work_len` exclusive writable words;
/// `outcome` and `random` must hold exclusive writable i32. `detail` is null, or aligned and valid for a write of
/// one struct, and it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_measure_pauli(t: *mut RmPauliTableau, p: *const RmPauliString, random_bit: i32,
    work: *mut u64, work_len: usize, outcome: *mut i32, random: *mut i32, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["t", "p", "random_bit", "work", "work_len", "outcome", "random"], || {
    let (o, r) = (flag(outcome, "outcome")?, flag(random, "random")?);
    let (td, pd) = (tdesc(t, "t")?, descriptor(p, "p")?); clear_of(pr(pd), &[tr(td)], "p")?;
    let mut s = ricemath_pauli::state::State::from_tableau(tableau_mut(t, "t")?); let pin = pauli_in(p, "p")?;
    let m = ricemath_pauli::state::measure_pauli(&mut s, &pin, random_bit != 0, work_in(work, work_len)?)?;
    put_measurement(&m, o, r); Ok(()) }), detail) }
/// Expectation of a Pauli string: 1, -1 or 0 (random outcome); core function `state::expectation`.
/// # Safety
/// `t` and `p` must satisfy the crate storage contract; `work` must point to `work_len` exclusive writable words;
/// `out` must hold one exclusive writable i32. `detail` is null, or aligned and valid for a write of one struct, and
/// it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_expectation(t: *const RmPauliTableau, p: *const RmPauliString, work: *mut u64,
    work_len: usize, out: *mut i32, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["t", "p", "work", "work_len", "out"], || {
    let o = flag(out, "out")?; let (td, pd) = (tdesc(t, "t")?, descriptor(p, "p")?); clear_of(pr(pd), &[tr(td)], "p")?;
    let s = ricemath_pauli::state::State::from_tableau(tableau_in(t, "t")?); let pin = pauli_in(p, "p")?;
    let v = ricemath_pauli::state::expectation(&s, &pin, work_in(work, work_len)?)?; store(o, i32::from(v)); Ok(()) }), detail) }
/// Reset qubit `qubit` to |0>: measure it, then flip it when the outcome is -1. Core function `state::reset_z`.
/// # Safety
/// As for `rm_pauli_measure_z`.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_reset_z(t: *mut RmPauliTableau, qubit: usize, random_bit: i32, work: *mut u64,
    work_len: usize, outcome: *mut i32, random: *mut i32, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["t", "qubit", "random_bit", "work", "work_len", "outcome", "random"], || {
    let (o, r) = (flag(outcome, "outcome")?, flag(random, "random")?);
    let mut s = ricemath_pauli::state::State::from_tableau(tableau_mut(t, "t")?);
    let m = ricemath_pauli::state::reset_z(&mut s, qubit, random_bit != 0, work_in(work, work_len)?)?;
    put_measurement(&m, o, r); Ok(()) }), detail) }
/// Write the unique canonical stabilizer form: `rows_len` words of rows (`rm_pauli_canonical_rows_len`), and the sign
/// words (`rm_pauli_words(n)`). Core function `state::stabilizer_canonical_form`.
/// # Safety
/// `t` must satisfy the crate storage contract; `rows` and `signs` must point to `rows_len` and `signs_len` exclusive
/// writable words that do not overlap `t`. `detail` is null, or aligned and valid for a write of one struct, and it
/// does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_stabilizer_canonical_form(t: *const RmPauliTableau, rows: *mut u64, rows_len: usize,
    signs: *mut u64, signs_len: usize, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["t", "rows", "rows_len", "signs", "signs_len"], || {
    if rows.is_null() { return Err(invalid("rows", "null pointer")); }
    if signs.is_null() { return Err(invalid("signs", "null pointer")); }
    let td = tdesc(t, "t")?;
    if !disjoint(rows, rows_len, signs, signs_len) || [(rows.cast_const(), rows_len), (signs.cast_const(), signs_len)]
    .iter().any(|o| tr(td).iter().any(|i| !disjoint(o.0, o.1, i.0, i.1))) {
    return Err(invalid("rows", "the output storage overlaps an input")); }
    let s = ricemath_pauli::state::State::from_tableau(tableau_in(t, "t")?);
    // SAFETY: The C contract supplies rows_len live exclusive writable words, disjoint from the others (checked).
    let r = unsafe { core::slice::from_raw_parts_mut(rows, rows_len) };
    // SAFETY: As for rows, with signs_len words.
    let g = unsafe { core::slice::from_raw_parts_mut(signs, signs_len) };
    ricemath_pauli::state::stabilizer_canonical_form(&s, r, g) }), detail) }
/// Test whether two states are the same state; `out` is 1 when equal. Core function `state::states_equal`.
/// # Safety
/// `a` and `b` must satisfy the crate storage contract; `work` must point to `work_len` exclusive writable words;
/// `out` must hold one exclusive writable i32. `detail` is null, or aligned and valid for a write of one struct, and
/// it does not overlap another argument.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_pauli_states_equal(a: *const RmPauliTableau, b: *const RmPauliTableau, work: *mut u64,
    work_len: usize, out: *mut i32, detail: *mut RmPauliErrorDetail) -> i32 {
    finish(call(&["a", "b", "work", "work_len", "out"], || {
    let o = flag(out, "out")?;
    let sa = ricemath_pauli::state::State::from_tableau(tableau_in(a, "a")?);
    let sb = ricemath_pauli::state::State::from_tableau(tableau_in(b, "b")?);
    let v = ricemath_pauli::state::states_equal(&sa, &sb, work_in(work, work_len)?)?; store(o, i32::from(v)); Ok(()) }), detail) }
#[rustfmt::skip]
#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{size_of, offset_of}};
    fn string(text: &str) -> Result<(Vec<u64>, Vec<u64>, RmPauliString), Error> {
        let mut x = vec![0; 2]; let mut z = vec![0; 2];
        let p = ricemath_pauli::parse_pauli(text, &mut x, &mut z)?;
        let (n, phase) = (p.n(), u32::from(p.phase().exponent()));
        let raw = RmPauliString { n, x: x.as_mut_ptr(), z: z.as_mut_ptr(), phase };
        Ok((x, z, raw))
    }
    macro_rules! invoke { ($f:ident($($v:expr),*)) => {{
        // SAFETY: Test-owned storage is live and sized; invalid pointers exercise validation only.
        unsafe { $f($($v,)* core::ptr::null_mut()) }
    }}; ($d:expr, $f:ident($($v:expr),*)) => {{
        // SAFETY: As above; the detail pointer is a test-owned live struct.
        unsafe { $f($($v,)* $d) }
    }}; }
    fn dirty() -> RmPauliErrorDetail { RmPauliErrorDetail { code: -1, set: 99, expected: 9, found: 9, index: 9, expected_value: 1.0,
        found_value: 1.0, field: [65; 32], reason: [66; 128] } }
    // One text of a detail array; every byte after it must be 0.
    fn text(b: &[c_char]) -> Result<String, Box<dyn core::error::Error>> {
        let bytes: Vec<u8> = b.iter().map(|c| c.to_ne_bytes()[0]).collect(); let end = bytes.iter().position(|v| *v == 0).ok_or("no NUL")?;
        assert!(bytes.get(end..).ok_or("range")?.iter().all(|v| *v == 0)); Ok(String::from_utf8(bytes.get(..end).ok_or("range")?.to_vec())?)
    }
    // Four failing calls with an own struct each; the arguments are built in the call.
    fn run_case(i: usize, d: *mut RmPauliErrorDetail) -> Result<i32, String> {
        let s = |t: &str| string(t).map_err(|e| format!("{e:?}")); let (mut out, mut count) = (99usize, 99usize); let mut o = 99i32;
        Ok(match i {
            0 => { let (_x, _z, p) = s("+iXYZI")?; invoke!(d, rm_pauli_letter(&raw const p, 4, &raw mut o)) }
            1 => { let (_x, _z, a) = s("+XY")?; let (_x2, _z2, b) = s("+XYZ")?; let (_x3, _z3, mut r) = s("+XY")?;
                invoke!(d, rm_pauli_product(&raw const a, &raw const b, &raw mut r)) }
            2 => { let (_x, _z, p) = s("+iXYZI")?; invoke!(d, rm_pauli_support(&raw const p, &raw mut out, 2, &raw mut count)) }
            3 => invoke!(d, rm_pauli_weight(core::ptr::null(), &raw mut count)),
            _ => { let (_x, _z, mut p) = s("+XY")?; p.x = core::ptr::null_mut(); invoke!(d, rm_pauli_weight(&raw const p, &raw mut count)) }
        })
    }
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmPauliErrorDetail>(), 208);
        assert_eq!((offset_of!(RmPauliErrorDetail, code), offset_of!(RmPauliErrorDetail, set), offset_of!(RmPauliErrorDetail, expected),
            offset_of!(RmPauliErrorDetail, found), offset_of!(RmPauliErrorDetail, index)), (0, 4, 8, 16, 24));
        assert_eq!((offset_of!(RmPauliErrorDetail, expected_value), offset_of!(RmPauliErrorDetail, found_value),
            offset_of!(RmPauliErrorDetail, field), offset_of!(RmPauliErrorDetail, reason)), (32, 40, 48, 80));
    }
    #[test]
    fn detail_of_failed_calls() -> Result<(), Box<dyn core::error::Error>> {
        let want: [(i32, &str, &str, u32, u64, u64); 5] = [
            (513, "q", "the qubit index must be less than the number of qubits", 0, 0, 0), (514, "b", "", 3, 2, 3), (5, "", "", 3, 3, 2),
            (262, "p", "the pointer is null", 0, 0, 0), (262, "x", "the pointer is null", 0, 0, 0)];
        for (i, (code, field, reason, set, expected, found)) in want.into_iter().enumerate() {
            let mut d = dirty(); assert_eq!(run_case(i, &raw mut d)?, code); assert_eq!(run_case(i, core::ptr::null_mut())?, code);
            assert_eq!((d.code, d.set, d.expected, d.found), (code, set, expected, found));
            assert_eq!((text(&d.field)?.as_str(), text(&d.reason)?.as_str()), (field, reason));
            assert_eq!((d.index, d.expected_value.to_bits(), d.found_value.to_bits()), (0, 0, 0));
        }
        let (_x, _z, p) = string("+iXYZI")?; let (mut support, mut count, mut d) = ([99usize; 3], 99usize, dirty());
        assert_eq!(invoke!(&raw mut d, rm_pauli_support(&raw const p, support.as_mut_ptr(), 2, &raw mut count)), 5);
        assert_eq!((support, count), ([99; 3], 99));
        assert_eq!(invoke!(rm_pauli_support(&raw const p, support.as_mut_ptr(), 2, &raw mut count)), 5); assert_eq!((support, count), ([99; 3], 99));
        Ok(())
    }
    #[test]
    fn success_clears_detail() -> Result<(), Box<dyn core::error::Error>> {
        let (_x, _z, p) = string("+XY")?; let mut count = 99; let mut d = dirty();
        assert_eq!(invoke!(&raw mut d, rm_pauli_weight(&raw const p, &raw mut count)), 0); assert_eq!(count, 2);
        assert_eq!(d, RmPauliErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0,
            field: [0; 32], reason: [0; 128] });
        Ok(())
    }
    #[test]
    fn faults_of_core_errors() {
        let f = fault_of(&Error::Parse { position: 0, reason: "a Pauli letter is I, X, Y or Z" }, &[]).detail();
        assert_eq!((f.code, f.index, f.set, text(&f.reason).ok().as_deref()), (4, 0, 4, Some("a Pauli letter is I, X, Y or Z")));
        let f = fault_of(&Error::BufferTooSmall { needed: 7, found: 2 }, &[]).detail(); assert_eq!((f.code, f.expected, f.found, f.set), (5, 7, 2, 3));
        let f = fault_of(&Error::SizeMismatch { name: "out", expected: 2, found: 0 }, &["a", "b", "out"]).detail();
        assert_eq!((f.code, f.found, f.set, text(&f.field).ok().as_deref()), (770, 0, 3, Some("out")));
        let f = fault_of(&Error::NotSymplectic, &[]).detail(); assert_eq!((f.code, f.set), (3, 0));
    }
    #[test]
    fn text_copy_is_cut_on_a_boundary() -> Result<(), Box<dyn core::error::Error>> {
        let mut b: [c_char; 32] = [1; 32];
        for (len, want) in [(31, 31), (32, 31), (40, 31)] { b.fill(1); copy_text(&mut b, &"a".repeat(len)); assert_eq!(text(&b)?.len(), want); }
        b.fill(1); copy_text(&mut b, &format!("{}é{}", "a".repeat(30), "b")); assert_eq!(text(&b)?.len(), 30);
        Ok(())
    }
    #[test]
    fn panic_fills_detail() -> Result<(), Box<dyn core::error::Error>> {
        let mut d = dirty(); assert_eq!(finish(call(&[], || -> Result<(), Error> { panic!("test detail"); }), &raw mut d), RM_PAULI_PANIC);
        assert_eq!((d.code, text(&d.field)?.as_str(), text(&d.reason)?.as_str()), (7, "", "the library had an internal error"));
        Ok(())
    }
    #[test]
    fn threads_keep_own_details() {
        let cases = [(513, "q"), (514, "b"), (5, ""), (262, "p")];
        std::thread::scope(|s| { let hs: Vec<_> = (0..4).map(|i| s.spawn(move || { let mut d = dirty(); for _ in 0..200 {
            let code = run_case(i, &raw mut d).unwrap_or(-1); assert_eq!(code, d.code);
            assert_eq!(text(&d.field).ok().as_deref(), cases.get(i).map(|c| c.1)); } d.code })).collect();
            for (h, c) in hs.into_iter().zip(cases) { assert_eq!(h.join().ok(), Some(c.0)); } });
    }
    #[test]
    fn sizes_and_layouts() -> Result<(), Box<dyn core::error::Error>> {
        for n in [1,63,64,65,16384] {
            let mut out=99;
            assert_eq!(invoke!(rm_pauli_words(n,&raw mut out)),0); assert_eq!(out,ricemath_pauli::words(n));
            assert_eq!(invoke!(rm_pauli_tableau_bits_len(n,&raw mut out)),0); assert_eq!(out,ricemath_pauli::tableau_bits_len(n)?);
            assert_eq!(invoke!(rm_pauli_tableau_signs_len(n,&raw mut out)),0); assert_eq!(out,ricemath_pauli::tableau_signs_len(n)?);
            assert_eq!(invoke!(rm_pauli_synthesis_bound(n,&raw mut out)),0); assert_eq!(out,ricemath_pauli::synthesis_bound(n)?);
        }
        let mut out=99; assert_eq!(invoke!(rm_pauli_tableau_bits_len(0,&raw mut out)),257); assert_eq!(out,99);
        #[cfg(target_pointer_width="64")] {
            assert_eq!((size_of::<RmPauliString>(),offset_of!(RmPauliString,x),offset_of!(RmPauliString,z),offset_of!(RmPauliString,phase)),(32,8,16,24));
            assert_eq!((size_of::<RmPauliTableau>(),offset_of!(RmPauliTableau,bits),offset_of!(RmPauliTableau,signs)),(24,8,16));
            assert_eq!((size_of::<RmPauliGate>(),offset_of!(RmPauliGate,a),offset_of!(RmPauliGate,b)),(24,8,16));
        }
        Ok(())
    }
    #[test]
    fn letters_support_and_identity() -> Result<(), Box<dyn core::error::Error>> {
        let (_x,_z,mut p)=string("+iXYZI")?; let mut out=99;
        for (q,want) in [1,2,3,0].into_iter().enumerate() { assert_eq!(invoke!(rm_pauli_letter(&raw const p,q,&raw mut out)),0); assert_eq!(out,want); }
        let mut count=99; assert_eq!(invoke!(rm_pauli_weight(&raw const p,&raw mut count)),0); assert_eq!(count,3);
        let mut support=[99;3]; count=99;
        assert_eq!(invoke!(rm_pauli_support(&raw const p,support.as_mut_ptr(),2,&raw mut count)),5); assert_eq!((support,count),([99;3],99));
        assert_eq!(invoke!(rm_pauli_support(&raw const p,support.as_mut_ptr(),3,&raw mut count)),0); assert_eq!((support,count),([0,1,2],3));
        assert_eq!(invoke!(rm_pauli_identity(&raw mut p)),0); assert_eq!(p.phase,0);
        assert_eq!(invoke!(rm_pauli_weight(&raw const p,&raw mut count)),0); assert_eq!(count,0);
        let (_x,_z,mut p)=string(&format!("+{}","I".repeat(65)))?;
        for q in 0..65 { for letter in 0..4 { assert_eq!(invoke!(rm_pauli_set_letter(&raw mut p,q,letter)),0); assert_eq!(invoke!(rm_pauli_letter(&raw const p,q,&raw mut out)),0); assert_eq!(out,letter); } }
        Ok(())
    }
    #[test]
    fn products_and_relations() -> Result<(), Box<dyn core::error::Error>> {
        for (left,right) in [("+X","+Z")].into_iter().chain(["+XYZI","-iZZXY","+IIIX"].into_iter().flat_map(|a| ["+XYZI","-iZZXY","+IIIX"].map(|b|(a,b)))) {
            let (_ax,_az,a)=string(left)?; let (_bx,_bz,b)=string(right)?;
            let (ox,oz,mut out)=string(left)?; let mut ex=vec![0;ricemath_pauli::words(a.n)]; let mut ez=ex.clone();
            let pa=pauli_in(&raw const a,"a")?; let pb=pauli_in(&raw const b,"b")?;
            let mut expected=Pauli::identity(a.n,ex.as_mut_slice(),ez.as_mut_slice())?;
            ricemath_pauli::product(&pa,&pb,&mut expected)?;
            assert_eq!(invoke!(rm_pauli_product(&raw const a,&raw const b,&raw mut out)),0);
            assert_eq!(ox.get(..ricemath_pauli::words(a.n)).ok_or("missing words")?,expected.x()); assert_eq!(oz.get(..ricemath_pauli::words(a.n)).ok_or("missing words")?,expected.z()); assert_eq!(out.phase,u32::from(expected.phase().exponent()));
            let mut value=99; let mut inner=99;
            assert_eq!(invoke!(rm_pauli_commutes(&raw const a,&raw const b,&raw mut value)),0); assert_eq!(value,i32::from(ricemath_pauli::commutes(&pa,&pb)?));
            assert_eq!(invoke!(rm_pauli_symplectic_inner_product(&raw const a,&raw const b,&raw mut inner)),0); assert_eq!(inner,ricemath_pauli::symplectic_inner_product(&pa,&pb)?);
        }
        Ok(())
    }
    #[test]
    fn errors_preserve_outputs() -> Result<(), Box<dyn core::error::Error>> {
        let (_x,_z,mut a)=string("+XYZI")?; let (_x2,_z2,mut b)=string("+X")?; let (_xo,_zo,mut out)=string("+XYZI")?;
        out.phase=2; assert_eq!(invoke!(rm_pauli_product(&raw const a,&raw const b,&raw mut out)),514); assert_eq!(out.phase,2);
        assert_eq!(invoke!(rm_pauli_product(&raw const a,&raw const a,&raw mut b)),770);
        let mut value=99; assert_eq!(invoke!(rm_pauli_letter(&raw const a,4,&raw mut value)),513); assert_eq!(value,99);
        assert_eq!(invoke!(rm_pauli_set_letter(&raw mut a,0,4)),769);
        a.phase=4; assert_eq!(invoke!(rm_pauli_product(&raw const a,&raw const a,&raw mut out)),257); a.phase=0;
        a.n=0; assert_eq!(invoke!(rm_pauli_product(&raw const a,&raw const a,&raw mut out)),257); a.n=4;
        let mut alias=a; assert_eq!(invoke!(rm_pauli_product(&raw const a,&raw const a,&raw mut alias)),769);
        assert_eq!(invoke!(rm_pauli_letter(core::ptr::null(),0,&raw mut value)),262);
        assert_eq!(invoke!(rm_pauli_letter(&raw const a,0,core::ptr::null_mut())),774);
        a.x=core::ptr::null_mut(); assert_eq!(invoke!(rm_pauli_letter(&raw const a,0,&raw mut value)),262); assert_eq!(value,99);
        Ok(())
    }
    #[test]
    fn boundary_edge_cases() -> Result<(), Box<dyn core::error::Error>> {
        let (_x,_z,mut p)=string("+XYZI")?; let mut value=99;
        p.z=p.x; assert_eq!(invoke!(rm_pauli_identity(&raw mut p)),257);
        p.n=RM_PAULI_MAX_QUBITS+1; assert_eq!(invoke!(rm_pauli_letter(&raw const p,0,&raw mut value)),257); assert_eq!(value,99);
        let (_x,_z,p)=string("+XYZI")?; let mut count=99;
        assert_eq!(invoke!(rm_pauli_support(&raw const p,core::ptr::null_mut(),0,&raw mut count)),518); assert_eq!(count,99);
        let (_x2,_z2,b)=string("+X")?; let mut inner=99;
        assert_eq!(invoke!(rm_pauli_symplectic_inner_product(&raw const p,&raw const b,&raw mut inner)),514); assert_eq!(inner,99);
        assert_eq!(finish(call(&[],|| -> Result<(),Error> { panic!("test boundary"); }),core::ptr::null_mut()),RM_PAULI_PANIC);
        assert_eq!(error_code(&Error::InvalidInput{name:"n",reason:"r"},&["p"]),1);
        Ok(())
    }
    #[test]
    fn error_names_and_version() -> Result<(), Box<dyn core::error::Error>> {
        assert_eq!(error_code(&Error::NotSymplectic,&[]),3); assert_eq!(error_code(&Error::Parse{position:3,reason:"r"},&[]),4);
        assert_eq!(rm_pauli_error_kind(770),2);
        for (code,name) in (0..=8).zip(["ok","invalid_input","size_mismatch","not_symplectic","parse","buffer_too_small","null_pointer","panic","unknown_error"]).chain([(99,"unknown")]) {
            // SAFETY: The export returns a static NUL-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_pauli_error_kind_name(code)) }.to_str()?,name);
        }
        // SAFETY: The export returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_pauli_version()) }.to_str()?,ricemath_pauli::VERSION);
        Ok(())
    }
    type Store = (Vec<u64>, Vec<u64>, usize);
    type One = unsafe extern "C" fn(*mut RmPauliTableau, usize, *mut RmPauliErrorDetail) -> i32;
    type Two = unsafe extern "C" fn(*mut RmPauliTableau, usize, usize, *mut RmPauliErrorDetail) -> i32;
    type Make1 = fn(usize) -> Gate;
    type Make2 = fn(usize, usize) -> Gate;
    fn parsed(text: &str) -> Result<Store, Error> {
        let n = text.split(',').count() / 2; let mut b = vec![0; ricemath_pauli::tableau_bits_len(n)?];
        let mut s = vec![0; ricemath_pauli::tableau_signs_len(n)?]; ricemath_pauli::parse_tableau(text, &mut b, &mut s)?; Ok((b, s, n))
    }
    fn ident(n: usize) -> Result<Store, Error> {
        let mut b = vec![0; ricemath_pauli::tableau_bits_len(n)?]; let mut s = vec![0; ricemath_pauli::tableau_signs_len(n)?];
        Tableau::identity(n, b.as_mut_slice(), s.as_mut_slice())?; Ok((b, s, n))
    }
    fn raw(st: &mut Store) -> RmPauliTableau { RmPauliTableau { n: st.2, bits: st.0.as_mut_ptr(), signs: st.1.as_mut_ptr() } }
    // The core result on a copy; only the core functions are used.
    fn core_apply(st: &Store, f: impl FnOnce(&mut Tableau<&mut [u64]>) -> Result<(), Error>) -> Result<Store, Error> {
        let (mut b, mut s) = (st.0.clone(), st.1.clone());
        { let mut t = Tableau::new(st.2, b.as_mut_slice(), s.as_mut_slice())?; f(&mut t)?; } Ok((b, s, st.2))
    }
    fn rm_gate_of(g: Gate) -> Result<RmPauliGate, Fault> {
        let (kind, a, b) = match g { Gate::H(q) => (0, q, 0), Gate::S(q) => (1, q, 0), Gate::SDag(q) => (2, q, 0), Gate::X(q) => (3, q, 0),
            Gate::Y(q) => (4, q, 0), Gate::Z(q) => (5, q, 0), Gate::Cx(a, b) => (6, a, b), Gate::Cz(a, b) => (7, a, b),
            Gate::Swap(a, b) => (8, a, b), _ => return Err(layer(RM_PAULI_UNKNOWN_ERROR, "", "")), };
        Ok(RmPauliGate { kind, a, b })
    }
    fn all_gates() -> [Gate; 9] { [Gate::H(0), Gate::S(0), Gate::SDag(0), Gate::X(0), Gate::Y(0), Gate::Z(0), Gate::Cx(0, 1), Gate::Cz(0, 1), Gate::Swap(1, 0)] }
    fn four() -> Result<Vec<Store>, Error> { Ok(vec![parsed("+X,+Z")?, parsed("+Z,+X")?, parsed("+XI,+IX,+ZI,+IZ")?, ident(65)?]) }
    #[test]
    fn identity_matches_core() -> Result<(), Box<dyn core::error::Error>> {
        for n in [1, 2, 65] {
            let want = ident(n)?; let mut got: Store = (vec![7; want.0.len()], vec![7; want.1.len()], n); let mut t = raw(&mut got);
            assert_eq!(invoke!(rm_pauli_tableau_identity(&raw mut t)), 0); assert_eq!((got.0, got.1), (want.0, want.1));
        }
        Ok(())
    }
    #[test]
    fn gate_functions_match_core() -> Result<(), Box<dyn core::error::Error>> {
        let singles: [(One, Make1); 6] = [(rm_pauli_apply_h, Gate::H), (rm_pauli_apply_s, Gate::S), (rm_pauli_apply_s_dag, Gate::SDag),
            (rm_pauli_apply_x, Gate::X), (rm_pauli_apply_y, Gate::Y), (rm_pauli_apply_z, Gate::Z)];
        let twos: [(Two, Make2); 3] = [(rm_pauli_apply_cx, Gate::Cx), (rm_pauli_apply_cz, Gate::Cz), (rm_pauli_apply_swap, Gate::Swap)];
        for st in four()? {
            for (f, g) in singles {
                let want = core_apply(&st, |t| ricemath_pauli::apply_gate(t, g(0)))?; let mut got = st.clone(); let mut t = raw(&mut got);
                assert_eq!(invoke!(f(&raw mut t, 0)), 0); assert_eq!(got, want);
            }
            if st.2 < 2 { continue; }
            for (f, g) in twos {
                let want = core_apply(&st, |t| ricemath_pauli::apply_gate(t, g(0, 1)))?; let mut got = st.clone(); let mut t = raw(&mut got);
                assert_eq!(invoke!(f(&raw mut t, 0, 1)), 0); assert_eq!(got, want);
            }
        }
        Ok(())
    }
    #[test]
    fn apply_gate_and_circuit_match_core() -> Result<(), Box<dyn core::error::Error>> {
        for st in four()? { for g in all_gates() { if st.2 < 2 && g.check(st.2).is_err() { continue; }
            let want = core_apply(&st, |t| ricemath_pauli::apply_gate(t, g))?; let mut got = st.clone(); let mut t = raw(&mut got);
            let rg = rm_gate_of(g).map_err(|f| f.code.to_string())?; assert_eq!(invoke!(rm_pauli_apply_gate(&raw mut t, &raw const rg)), 0); assert_eq!(got, want); } }
        let base = [Gate::H(0), Gate::S(0), Gate::Cx(0, 1), Gate::Swap(1, 0)];
        let long: Vec<Gate> = base.iter().copied().cycle().take(150).collect();
        for list in [base.to_vec(), long] {
            let st = parsed("+XI,+IX,+ZI,+IZ")?; let want = core_apply(&st, |t| ricemath_pauli::apply_circuit(t, &list))?;
            let raws: Vec<RmPauliGate> = list.iter().map(|g| rm_gate_of(*g).map_err(|f| f.code.to_string())).collect::<Result<_, _>>()?;
            let mut got = st.clone(); let mut t = raw(&mut got);
            assert_eq!(invoke!(rm_pauli_apply_circuit(&raw mut t, raws.as_ptr(), raws.len())), 0); assert_eq!(got, want);
        }
        Ok(())
    }
    #[test]
    fn gate_errors() -> Result<(), Box<dyn core::error::Error>> {
        let mut st = parsed("+X,+Z")?; let before = st.clone(); let mut t = raw(&mut st);
        assert_eq!(invoke!(rm_pauli_apply_h(&raw mut t, 1)), 513); assert_eq!(invoke!(rm_pauli_apply_cx(&raw mut t, 0, 0)), 1);
        let bad = RmPauliGate { kind: 9, a: 0, b: 0 }; assert_eq!(invoke!(rm_pauli_apply_gate(&raw mut t, &raw const bad)), 513);
        assert_eq!(invoke!(rm_pauli_apply_gate(core::ptr::null_mut(), &raw const bad)), 262);
        assert_eq!(invoke!(rm_pauli_apply_h(core::ptr::null_mut(), 0)), 262);
        let mut st2 = parsed("+XI,+IX,+ZI,+IZ")?; let before2 = st2.clone(); let mut t2 = raw(&mut st2);
        let off = RmPauliGate { kind: 0, a: 5, b: 0 };
        let mut core = Tableau::identity(2, vec![0; 8], vec![0; 1])?;
        let Err(e) = ricemath_pauli::apply_gate(&mut core, Gate::H(5)) else { return Err("expected bad gate".into()); };
        assert_eq!(invoke!(rm_pauli_apply_gate(&raw mut t2, &raw const off)), error_code(&e, &["t", "gate"]));
        for (g, code) in [(off, 1), (bad, 513)] {
            let mut list = vec![RmPauliGate { kind: 0, a: 0, b: 0 }; 121]; list.splice(120..121, [g]);
            assert_eq!(invoke!(rm_pauli_apply_circuit(&raw mut t2, list.as_ptr(), list.len())), code);
        }
        assert_eq!(invoke!(rm_pauli_apply_circuit(&raw mut t2, core::ptr::null(), 0)), 518);
        assert_eq!(st2, before2);
        let mut ns: Store = (vec![1, 0, 1, 0], vec![0], 1); let mut nt = raw(&mut ns);
        assert_eq!(invoke!(rm_pauli_apply_h(&raw mut nt, 0)), 3);
        let mut ok = 99; assert_eq!(invoke!(rm_pauli_is_symplectic(1, ns.0.as_ptr(), 4, &raw mut ok)), 0); assert_eq!(ok, 0);
        assert_eq!(st, before);
        Ok(())
    }
    #[test]
    fn symplectic_and_rows() -> Result<(), Box<dyn core::error::Error>> {
        let id = ident(2)?; let mut ok = 99;
        assert_eq!(invoke!(rm_pauli_is_symplectic(2, id.0.as_ptr(), id.0.len(), &raw mut ok)), 0); assert_eq!(ok, 1);
        assert_eq!(invoke!(rm_pauli_is_symplectic(0, id.0.as_ptr(), id.0.len(), &raw mut ok)), 257);
        let mut st = parsed("+Z,+X")?; let t = raw(&mut st);
        for (r, want) in [(0, "+Z"), (1, "+X")] {
            let (ex, ez, expected) = string(want)?; let (mut ox, mut oz, mut out) = string("+I")?; out.x = ox.as_mut_ptr(); out.z = oz.as_mut_ptr();
            assert_eq!(invoke!(rm_pauli_tableau_row(&raw const t, r, &raw mut out)), 0);
            assert_eq!((ox.first(), oz.first(), out.phase), (ex.first(), ez.first(), expected.phase));
        }
        let (_x, _z, mut out) = string("+I")?; assert_eq!(invoke!(rm_pauli_tableau_row(&raw const t, 2, &raw mut out)), 513);
        let (_x2, _z2, mut out2) = string("+II")?; assert_eq!(invoke!(rm_pauli_tableau_row(&raw const t, 0, &raw mut out2)), 770);
        Ok(())
    }
    fn mix(s: &mut u64) -> u64 {
        *s = s.wrapping_add(0x9E37_79B9_7F4A_7C15); let mut z = *s; z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); z ^ (z >> 31)
    }
    unsafe extern "C" fn c_mix(ctx: *mut c_void) -> u64 {
        // SAFETY: The tests pass a live u64 as ctx.
        mix(unsafe { &mut *ctx.cast::<u64>() })
    }
    unsafe extern "C" fn c_zero(_ctx: *mut c_void) -> u64 { 0 }
    fn rnd(n: usize, seed: u64) -> Result<Store, Error> {
        let mut st = ident(n)?; let mut s = seed;
        { let mut t = Tableau::new(n, st.0.as_mut_slice(), st.1.as_mut_slice())?; ricemath_pauli::random_clifford(&mut t, &mut || mix(&mut s))?; }
        Ok(st)
    }
    fn tab(st: &Store) -> Result<Tableau<&[u64]>, Error> { Tableau::new(st.2, st.0.as_slice(), st.1.as_slice()) }
    fn core_out(n: usize, f: impl FnOnce(&mut Tableau<&mut [u64]>) -> Result<(), Error>) -> Result<Store, Error> { core_apply(&ident(n)?, f) }
    #[test]
    fn conjugate_compose_inverse_random() -> Result<(), Box<dyn core::error::Error>> {
        for mut st in [parsed("+Z,+X")?, parsed("+Y,+Z")?, rnd(3, 7)?] {
            let t = raw(&mut st);
            for text in if st.2 == 1 { ["+X", "+Y"] } else { ["-XYZ", "+ZZY"] } {
                let (_px, _pz, p) = string(text)?; let (ox, oz, mut out) = string(text)?; let (mut ex, mut ez) = (vec![0; p.n.div_ceil(64)], vec![0; p.n.div_ceil(64)]);
                assert_eq!(invoke!(rm_pauli_conjugate(&raw const t, &raw const p, &raw mut out)), 0);
                let mut e = Pauli::identity(p.n, ex.as_mut_slice(), ez.as_mut_slice())?; ricemath_pauli::conjugate(&tab(&st)?, &pauli_in(&raw const p, "p")?, &mut e)?;
                let ph = u32::from(e.phase().exponent());
                assert_eq!((ox.first(), oz.first(), out.phase), (ex.first(), ez.first(), ph));
            }
            let mut c = ident(st.2)?; let mut o = raw(&mut c);
            assert_eq!(invoke!(rm_pauli_compose(&raw const t, &raw const t, &raw mut o)), 0);
            assert_eq!(c, core_out(st.2, |o| ricemath_pauli::compose(&tab(&st)?, &tab(&st)?, o))?);
            let mut c = ident(st.2)?; let mut o = raw(&mut c);
            assert_eq!(invoke!(rm_pauli_inverse(&raw const t, &raw mut o)), 0);
            assert_eq!(c, core_out(st.2, |o| ricemath_pauli::inverse(&tab(&st)?, o))?);
        }
        Ok(())
    }
    #[test]
    fn random_clifford_matches_core() -> Result<(), Box<dyn core::error::Error>> {
        for n in 1..=4 { for seed in [1u64, 2, 3] {
            let mut st = ident(n)?; let mut t = raw(&mut st); let mut s = seed;
            assert_eq!(invoke!(rm_pauli_random_clifford(&raw mut t, Some(c_mix), (&raw mut s).cast())), 0);
            assert_eq!(st, rnd(n, seed)?);
        } }
        let mut st = ident(2)?; let mut t = raw(&mut st);
        assert_eq!(invoke!(rm_pauli_random_clifford(&raw mut t, Some(c_zero), core::ptr::null_mut())), 513);
        Ok(())
    }
    #[test]
    fn synthesize_matches_core() -> Result<(), Box<dyn core::error::Error>> {
        for i in 0..20usize {
            let n = i % 6 + 1; let mut st = rnd(n, u64::try_from(i)?)?; let t = raw(&mut st); let bound = ricemath_pauli::synthesis_bound(n)?;
            let mut gates = vec![RmPauliGate { kind: 0, a: 0, b: 0 }; bound]; let (mut w, mut count) = (ident(n)?, 99usize); let mut wt = raw(&mut w);
            assert_eq!(invoke!(rm_pauli_synthesize(&raw const t, &raw mut wt, gates.as_mut_ptr(), bound, &raw mut count)), 0);
            let (mut cw, mut list) = (ident(n)?, vec![Gate::H(0); bound]);
            let m = { let mut ct = Tableau::new(n, cw.0.as_mut_slice(), cw.1.as_mut_slice())?; ricemath_pauli::synthesize(&tab(&st)?, &mut ct, &mut list)? };
            assert_eq!(count, m);
            for (g, c) in gates.iter().zip(&list).take(m) { assert_eq!(*g, export_gate(*c)?); }
            let mut id = ident(n)?; let mut it = raw(&mut id);
            assert_eq!(invoke!(rm_pauli_apply_circuit(&raw mut it, gates.as_ptr(), m)), 0); assert_eq!(id, st);
            assert_eq!(invoke!(rm_pauli_synthesize(&raw const t, &raw mut wt, gates.as_mut_ptr(), bound.saturating_sub(1), &raw mut count)), 5);
            let mut other = ident(n + 1)?; let mut ot = raw(&mut other);
            assert_eq!(invoke!(rm_pauli_synthesize(&raw const t, &raw mut ot, gates.as_mut_ptr(), bound, &raw mut count)), 514);
        }
        Ok(())
    }
    fn parse_p(text: &str, words_len: usize, d: *mut RmPauliErrorDetail) -> (i32, RmPauliString, Vec<u64>, Vec<u64>) {
        let (mut x, mut z) = (vec![0u64; 2], vec![0u64; 2]); let mut o = RmPauliString { n: 0, x: x.as_mut_ptr(), z: z.as_mut_ptr(), phase: 9 };
        (invoke!(d, rm_pauli_parse_pauli(text.as_ptr().cast::<c_char>(), text.len(), &raw mut o, words_len)), o, x, z)
    }
    fn write_p(p: &RmPauliString, buf_len: usize, d: *mut RmPauliErrorDetail) -> (i32, [c_char; 80], usize) {
        let (mut buf, mut len) = ([0; 80], 99usize);
        (invoke!(d, rm_pauli_write_pauli(p, buf.as_mut_ptr(), buf_len, &raw mut len)), buf, len)
    }
    #[test]
    fn text_round_trips() -> Result<(), Box<dyn core::error::Error>> {
        for text in ["+iXYZI", "XYZ", &format!("i{}", "XYZI".repeat(17).get(..65).ok_or("cut")?)] {
            let (code, o, _x, _z) = parse_p(text, 2, core::ptr::null_mut()); assert_eq!(code, 0);
            let (code, buf, len) = write_p(&o, 80, core::ptr::null_mut()); let (mut cx, mut cz) = (vec![0; 2], vec![0; 2]);
            let mut want = String::new(); ricemath_pauli::write_pauli(&ricemath_pauli::parse_pauli(text, &mut cx, &mut cz)?, &mut want)?;
            assert_eq!((code, text_of(&buf)?, len), (0, want.clone(), want.len()));
        }
        for (text, code) in [("+", 4), ("+x", 4), (&"X".repeat(70), 5)] { assert_eq!(parse_p(text, 1, core::ptr::null_mut()).0, code); }
        let (_x, _z, p) = string("+iXYZI")?; let (code, buf, len) = write_p(&p, 6, core::ptr::null_mut()); assert_eq!((code, len, buf.first()), (5, 99, Some(&0)));
        let (code, buf, len) = write_p(&p, 7, core::ptr::null_mut()); assert_eq!((code, len, text_of(&buf)?.as_str()), (0, 6, "+iXYZI"));
        let mut st = ident(1)?; let mut t = raw(&mut st); t.n = 0; let (bl, sl) = (st.0.len(), st.1.len());
        let s = "+Z,+X"; assert_eq!(invoke!(rm_pauli_parse_tableau(s.as_ptr().cast::<c_char>(), s.len(), &raw mut t, bl, sl)), 0); assert_eq!(t.n, 1);
        let (mut buf, mut len) = ([0; 80], 0usize);
        assert_eq!(invoke!(rm_pauli_write_tableau(&raw const t, buf.as_mut_ptr(), 80, &raw mut len)), 0); assert_eq!((text_of(&buf)?.as_str(), len), (s, 5));
        for (s, code) in [("+X,+X", 3), ("+Z,+iX", 4)] { assert_eq!(invoke!(rm_pauli_parse_tableau(s.as_ptr().cast::<c_char>(), s.len(), &raw mut t, bl, sl)), code); }
        Ok(())
    }
    fn text_of(b: &[c_char]) -> Result<String, Box<dyn core::error::Error>> { text(b) }
    #[test]
    fn new_function_errors() -> Result<(), Box<dyn core::error::Error>> {
        let (mut one, mut two) = (parsed("+Z,+X")?, ident(2)?); let (a, b) = (raw(&mut one), raw(&mut two)); let (_x, _z, p1) = string("+X")?; let (_x2, _z2, mut p2) = string("+XY")?;
        let (_x3, _z3, mut p3) = string("+XY")?; let (mut o, mut b2) = (a, b);
        assert_eq!(invoke!(rm_pauli_conjugate(&raw const a, &raw const p2, &raw mut p3)), 514);
        assert_eq!(invoke!(rm_pauli_conjugate(&raw const a, &raw const p1, &raw mut p2)), 770);
        let mut fresh = ident(1)?; let mut f = raw(&mut fresh);
        assert_eq!(invoke!(rm_pauli_compose(&raw const a, &raw const b, &raw mut f)), 514);
        assert_eq!(invoke!(rm_pauli_compose(&raw const a, &raw const a, &raw mut o)), 769);
        assert_eq!(invoke!(rm_pauli_inverse(&raw const a, &raw mut b2)), 514);
        assert_eq!(invoke!(rm_pauli_random_clifford(&raw mut o, None, core::ptr::null_mut())), 518);
        let mut out = p1; assert_eq!(invoke!(rm_pauli_parse_pauli(core::ptr::null(), 0, &raw mut out, 2)), 262);
        Ok(())
    }
    #[test]
    fn new_function_details() -> Result<(), Box<dyn core::error::Error>> {
        let mut d = dirty(); let (code, ..) = parse_p("+x", 2, &raw mut d);
        assert_eq!((code, d.code, d.set, d.index, text(&d.field)?.as_str(), text(&d.reason)?.as_str()), (4, 4, 4, 1, "", "a Pauli letter is I, X, Y or Z"));
        let (_x, _z, p) = string("+iXYZI")?; let code = write_p(&p, 2, &raw mut d).0;
        assert_eq!((code, d.code, d.expected, d.found, d.set), (5, 5, 7, 2, 3)); assert_eq!(write_p(&p, 2, core::ptr::null_mut()).0, 5);
        let (mut st, mut w) = (parsed("+Z,+X")?, ident(2)?); let t = raw(&mut st); let mut wt = raw(&mut w); let mut o = t;
        assert_eq!(invoke!(&raw mut d, rm_pauli_random_clifford(&raw mut o, None, core::ptr::null_mut())), 518);
        assert_eq!((d.code, text(&d.field)?.as_str(), text(&d.reason)?.as_str()), (518, "rng", "the pointer is null"));
        let (mut g, mut count) = ([RmPauliGate { kind: 0, a: 0, b: 0 }; 4], 0usize);
        assert_eq!(invoke!(&raw mut d, rm_pauli_synthesize(&raw const t, &raw mut wt, g.as_mut_ptr(), 4, &raw mut count)), 514);
        assert_eq!((d.code, d.expected, d.found, d.set, text(&d.field)?.as_str()), (514, 1, 2, 3, "work"));
        assert_eq!(invoke!(rm_pauli_synthesize(&raw const t, &raw mut wt, g.as_mut_ptr(), 4, &raw mut count)), 514);
        Ok(())
    }
    #[test]
    fn every_root_function_has_a_c_function() {
        let _ = (rm_pauli_apply_circuit, rm_pauli_apply_gate, rm_pauli_compose, rm_pauli_conjugate, rm_pauli_inverse, rm_pauli_commutes,
            rm_pauli_product, rm_pauli_support, rm_pauli_symplectic_inner_product, rm_pauli_weight, rm_pauli_words, rm_pauli_random_clifford,
            rm_pauli_apply_h, rm_pauli_apply_s, rm_pauli_apply_s_dag, rm_pauli_apply_x, rm_pauli_apply_y, rm_pauli_apply_z,
            rm_pauli_synthesis_bound, rm_pauli_synthesize, rm_pauli_is_symplectic, rm_pauli_tableau_bits_len, rm_pauli_tableau_signs_len);
        let _ = (rm_pauli_parse_tableau, rm_pauli_write_tableau, rm_pauli_parse_pauli, rm_pauli_write_pauli, rm_pauli_apply_cx, rm_pauli_apply_cz,
            rm_pauli_apply_swap);
    }
    #[test]
    fn gate_details()-> Result<(), Box<dyn core::error::Error>> {
        let mut st = parsed("+X,+Z")?; let before = st.clone(); let mut t = raw(&mut st); let mut d = dirty();
        assert_eq!(invoke!(&raw mut d, rm_pauli_apply_h(&raw mut t, 1)), 513);
        assert_eq!((text(&d.field)?.as_str(), text(&d.reason)?.as_str()), ("q", "the qubit index must be less than the number of qubits"));
        assert_eq!(invoke!(&raw mut d, rm_pauli_apply_cx(&raw mut t, 0, 0)), 1);
        assert_eq!((text(&d.field)?.as_str(), text(&d.reason)?.as_str()), ("gate", "the two qubits of a two-qubit gate must differ"));
        let (_x, _z, mut out) = string("+II")?; assert_eq!(invoke!(&raw mut d, rm_pauli_tableau_row(&raw const t, 0, &raw mut out)), 770);
        assert_eq!((d.code, d.expected, d.found, d.set, text(&d.field)?.as_str()), (770, 1, 2, 3, "out"));
        assert_eq!(invoke!(rm_pauli_apply_h(&raw mut t, 1)), 513); assert_eq!(invoke!(rm_pauli_apply_cx(&raw mut t, 0, 0)), 1);
        assert_eq!(st, before);
        Ok(())
    }
    #[test]
    fn mutant_helpers_are_observable() -> Result<(), Error> {
        assert_eq!(dirty().code, -1);
        let stores = four()?;
        assert_eq!(stores.len(), 4);
        assert_eq!(stores.iter().map(|s| s.2).collect::<Vec<_>>(), [1, 1, 2, 65]);
        Ok(())
    }
    #[test]
    fn mutant_mix_round_trip() {
        // Undo each xor shift bit by bit, independently of the forward expression.
        fn undo(value: u64, shift: u32) -> u64 {
            let mut out = 0u64;
            for bit in (0..64).rev() {
                let upper = if bit + shift < 64 { (out >> (bit + shift)) & 1 } else { 0 };
                out |= (((value >> bit) & 1) ^ upper) << bit;
            }
            out
        }
        fn inverse(odd: u64) -> u64 {
            let mut x = 1u64;
            for _ in 0..6 { x = x.wrapping_mul(2u64.wrapping_sub(odd.wrapping_mul(x))); }
            assert_eq!(odd.wrapping_mul(x), 1);
            x
        }
        for seed in [0, 1, u64::MAX, 0x1234_5678_9abc_def0] {
            let mut state = seed;
            for _ in 0..8 {
                let value = mix(&mut state);
                let a = undo(value, 31).wrapping_mul(inverse(0x94D0_49BB_1331_11EB));
                let b = undo(a, 27).wrapping_mul(inverse(0xBF58_476D_1CE4_E5B9));
                assert_eq!(undo(b, 30), state);
            }
        }
    }
    #[test]
    fn mutant_null_tableau_and_spans() {
        let mut bits = [0; 4]; let mut signs = [0];
        for (b, s) in [(core::ptr::null_mut(), signs.as_mut_ptr()), (bits.as_mut_ptr(), core::ptr::null_mut())] {
            let t = RmPauliTableau { n: 1, bits: b, signs: s };
            assert!(matches!(tdesc(&raw const t, "t"), Err(Error::InvalidInput { reason: "null pointer", .. })));
        }
        let mut x = [0; 2]; let mut z = [0; 2];
        let p = RmPauliString { n: 65, x: x.as_mut_ptr(), z: z.as_mut_ptr(), phase: 0 };
        assert_eq!(pr(p), [(x.as_ptr(), ricemath_pauli::words(65)), (z.as_ptr(), ricemath_pauli::words(65))]);
    }
    #[test]
    fn mutant_second_text_pass_fails() -> Result<(), Error> {
        let calls = core::cell::Cell::new(0);
        let mut buf: [c_char; 2] = [65; 2]; let mut len = 99;
        let result = text_out(buf.as_mut_ptr(), buf.len(), &raw mut len, |w| {
            calls.set(calls.get() + 1);
            if calls.get() == 2 { Err(core::fmt::Error) } else { w.write_str("X") }
        })?;
        assert!(!result);
        assert_eq!(len, 99);
        Ok(())
    }
    #[test]
    fn mutant_copy_text_boundaries() {
        let mut dst = [65; 4];
        copy_text(&mut dst, "aéz");
        assert_eq!(dst.map(|c| c.to_ne_bytes()[0]), [b'a', 0xc3, 0xa9, 0]);
        let mut short = [65; 3];
        copy_text(&mut short, "aéz");
        assert_eq!(short, [97, 0, 0]);
        copy_text(&mut [], "é");
    }

}
