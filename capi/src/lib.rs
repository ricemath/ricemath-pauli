//! Stateless C interface to `ricemath-pauli` on caller-owned storage; returned strings are static.
//! Scalar outputs and output phases are written only on success (code 0). Output words are
//! initialized to the identity before the core call and may retain it after an error.
//! Pointers must be aligned, live, and sized as documented. Writable storage must be exclusive
//! during a call, including with respect to descriptors and scalar outputs. Output word ranges
//! must not overlap each other or input words; these word overlaps are checked at runtime.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::{CStr, c_char};
use ricemath_pauli::{Error, Letter, Pauli, Phase};
// Core functions return errors and do not panic. A static library is the last Rust artifact
// of a firmware image, so it must hold the handler; firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
macro_rules! constants { ($($name:ident = $value:expr; $doc:literal;)*) => {$(#[doc = $doc] pub const $name: i32 = $value;)*}; }
constants! {
    RM_PAULI_OK = 0; "Success.";
    RM_PAULI_INVALID_INPUT = 1; "Invalid input.";
    RM_PAULI_SIZE_MISMATCH = 2; "Size mismatch.";
    RM_PAULI_NOT_SYMPLECTIC = 3; "Not symplectic.";
    RM_PAULI_PARSE = 4; "Parse error.";
    RM_PAULI_BUFFER_TOO_SMALL = 5; "Buffer too small.";
    RM_PAULI_NULL_POINTER = 6; "Null pointer.";
    RM_PAULI_PANIC = 7; "Caught panic.";
    RM_PAULI_UNKNOWN_ERROR = 8; "Unknown core error.";
    RM_PAULI_LETTER_I = 0; "Identity letter.";
    RM_PAULI_LETTER_X = 1; "X letter.";
    RM_PAULI_LETTER_Y = 2; "Y letter.";
    RM_PAULI_LETTER_Z = 3; "Z letter.";
    RM_PAULI_GATE_H = 0; "Hadamard gate.";
    RM_PAULI_GATE_S = 1; "S gate.";
    RM_PAULI_GATE_S_DAG = 2; "Inverse S gate.";
    RM_PAULI_GATE_X = 3; "X gate.";
    RM_PAULI_GATE_Y = 4; "Y gate.";
    RM_PAULI_GATE_Z = 5; "Z gate.";
    RM_PAULI_GATE_CX = 6; "Controlled X gate.";
    RM_PAULI_GATE_CZ = 7; "Controlled Z gate.";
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
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    let kind = match e {
        Error::InvalidInput { .. } => 1,
        Error::SizeMismatch { .. } => 2,
        Error::NotSymplectic => 3,
        Error::Parse { .. } => 4,
        Error::BufferTooSmall { .. } => 5,
        _ => 8,
    };
    let name = match e {
        Error::InvalidInput { name, .. } | Error::SizeMismatch { name, .. } => Some(*name),
        _ => None,
    };
    kind + name.map_or(0, |name| position(name, inputs))
}
fn position(name: &str, inputs: &[&str]) -> i32 {
    inputs
        .iter()
        .position(|s| *s == name)
        .and_then(|k| i32::try_from(k + 1).ok())
        .and_then(|k| k.checked_mul(256))
        .unwrap_or(0)
}
fn null(name: &str, inputs: &[&str]) -> i32 {
    RM_PAULI_NULL_POINTER + position(name, inputs)
}
fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}
fn call(inputs: &[&str], f: impl FnOnce() -> Result<(), Error>) -> i32 {
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return RM_PAULI_PANIC;
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(()) => RM_PAULI_OK,
        Err(Error::InvalidInput {
            name,
            reason: "null pointer",
        }) => null(name, inputs),
        Err(e) => error_code(&e, inputs),
    }
}
fn read<T: Copy>(p: *const T, name: &'static str) -> Result<T, Error> {
    if p.is_null() {
        return Err(invalid(name, "null pointer"));
    }
    // SAFETY: The C contract requires a live, aligned descriptor of type T.
    Ok(unsafe { p.read() })
}
fn store<T>(p: *mut T, value: T) {
    // SAFETY: The caller checked non-null; the C contract supplies exclusive, aligned storage.
    unsafe {
        p.write(value);
    }
}
fn descriptor(p: *const RmPauliString, arg: &'static str) -> Result<RmPauliString, Error> {
    let p = read(p, arg)?;
    if !(1..=RM_PAULI_MAX_QUBITS).contains(&p.n) {
        return Err(invalid(arg, "the number of qubits must be 1 to MAX_QUBITS"));
    }
    if p.phase > 3 {
        return Err(invalid(arg, "the phase must be 0 to 3"));
    }
    if p.x.is_null() || p.z.is_null() {
        return Err(invalid(arg, "null pointer"));
    }
    Ok(p)
}
fn pauli_in<'a>(p: *const RmPauliString, arg: &'static str) -> Result<Pauli<&'a [u64]>, Error> {
    let p = descriptor(p, arg)?;
    // SAFETY: Validated n bounds the length; the C contract supplies live readable words.
    let x = unsafe { core::slice::from_raw_parts(p.x, ricemath_pauli::words(p.n)) };
    // SAFETY: As for x; shared input words may alias.
    let z = unsafe { core::slice::from_raw_parts(p.z, ricemath_pauli::words(p.n)) };
    Pauli::new(p.n, Phase::from_exponent(p.phase), x, z)
}
fn disjoint(a: *const u64, an: usize, b: *const u64, bn: usize) -> bool {
    a.addr() >= b.wrapping_add(bn).addr() || b.addr() >= a.wrapping_add(an).addr()
}
fn separate(p: RmPauliString, others: &[RmPauliString], arg: &'static str) -> Result<(), Error> {
    if !disjoint(
        p.x,
        ricemath_pauli::words(p.n),
        p.z,
        ricemath_pauli::words(p.n),
    ) || others.iter().any(|o| {
        [p.x, p.z].iter().any(|pword| {
            [o.x, o.z].iter().any(|oword| {
                !disjoint(
                    *pword,
                    ricemath_pauli::words(p.n),
                    *oword,
                    ricemath_pauli::words(o.n),
                )
            })
        })
    }) {
        return Err(invalid(arg, "the output storage overlaps an input"));
    }
    Ok(())
}
fn pauli_mut<'a>(p: RmPauliString, clear: bool) -> Result<Pauli<&'a mut [u64]>, Error> {
    // SAFETY: The descriptor is validated and its word ranges are checked disjoint before this call.
    let x = unsafe { core::slice::from_raw_parts_mut(p.x, ricemath_pauli::words(p.n)) };
    // SAFETY: z is disjoint from x and all inputs; the C contract supplies exclusive live words.
    let z = unsafe { core::slice::from_raw_parts_mut(p.z, ricemath_pauli::words(p.n)) };
    if clear {
        Pauli::identity(p.n, x, z)
    } else {
        Pauli::new(p.n, Phase::from_exponent(p.phase), x, z)
    }
}
fn pauli_out<'a>(p: *mut RmPauliString, arg: &'static str) -> Result<Pauli<&'a mut [u64]>, Error> {
    let p = descriptor(p, arg)?;
    separate(p, &[], arg)?;
    pauli_mut(p, true)
}
fn phase(out: *mut RmPauliString, value: Phase) {
    // SAFETY: A validated writable descriptor remains live; only its phase field is written.
    unsafe {
        (*out).phase = u32::from(value.exponent());
    }
}
fn scalar<T>(inputs: &[&str], out: *mut T, f: impl FnOnce() -> Result<T, Error>) -> i32 {
    if out.is_null() {
        return null("out", inputs);
    }
    call(inputs, || {
        let value = f()?;
        store(out, value);
        Ok(())
    })
}
macro_rules! sized {
    ($doc:literal, $name:ident, $module:ident::$function:ident, $n:ident) => {
        #[doc = $doc]
        /// # Safety
        /// `out` must point to exclusive writable storage for one usize.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($n: usize, out: *mut usize) -> i32 { scalar(&[stringify!($n), "out"], out, || sized!(@run $module::$function, $n)) }
    };
    (@run ricemath_pauli::words, $n:ident) => { Ok(ricemath_pauli::words($n)) };
    (@run $core:path, $n:ident) => { $core($n) };
}
sized!(
    "Number of u64 words for n bits.",
    rm_pauli_words,
    ricemath_pauli::words,
    n
);
sized!(
    "Number of tableau bit words.",
    rm_pauli_tableau_bits_len,
    ricemath_pauli::tableau_bits_len,
    n
);
sized!(
    "Number of tableau sign words.",
    rm_pauli_tableau_signs_len,
    ricemath_pauli::tableau_signs_len,
    n
);
sized!(
    "Maximum synthesis gate count.",
    rm_pauli_synthesis_bound,
    ricemath_pauli::synthesis_bound,
    n
);
/// Set the string to identity, with phase exponent 0.
/// # Safety
/// `out` must satisfy the crate storage contract for a writable string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_pauli_identity(out: *mut RmPauliString) -> i32 {
    call(&["out"], || {
        let p = pauli_out(out, "out")?;
        let value = p.phase();
        phase(out, value);
        Ok(())
    })
}
/// Read one letter code at qubit q.
/// # Safety
/// `p` must satisfy the crate storage contract; `out` must hold one writable i32.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_pauli_letter(p: *const RmPauliString, q: usize, out: *mut i32) -> i32 {
    scalar(&["p", "q", "out"], out, || {
        Ok(match pauli_in(p, "p")?.letter(q)? {
            Letter::I => 0,
            Letter::X => 1,
            Letter::Y => 2,
            Letter::Z => 3,
        })
    })
}
/// Set one letter code at qubit q.
/// # Safety
/// `p` must satisfy the crate storage contract for a writable string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_pauli_set_letter(p: *mut RmPauliString, q: usize, letter: i32) -> i32 {
    call(&["p", "q", "letter"], || {
        let raw = descriptor(p, "p")?;
        separate(raw, &[], "p")?;
        let letter = match letter {
            0 => Letter::I,
            1 => Letter::X,
            2 => Letter::Y,
            3 => Letter::Z,
            _ => return Err(invalid("letter", "unknown letter code")),
        };
        pauli_mut(raw, false)?.set_letter(q, letter)
    })
}
/// Count nonidentity qubits.
/// # Safety
/// `p` must satisfy the crate storage contract; `out` must hold one writable usize.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_pauli_weight(p: *const RmPauliString, out: *mut usize) -> i32 {
    scalar(&["p", "out"], out, || {
        Ok(ricemath_pauli::weight(&pauli_in(p, "p")?))
    })
}
/// Write increasing support qubit indices and their count.
/// # Safety
/// `p` must satisfy the crate storage contract; `out` holds `out_len` exclusive usize values,
/// and `count` holds one exclusive usize, disjoint from out and the input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_pauli_support(
    p: *const RmPauliString,
    out: *mut usize,
    out_len: usize,
    count: *mut usize,
) -> i32 {
    let inputs = &["p", "out", "out_len", "count"];
    if out.is_null() {
        return null("out", inputs);
    }
    if count.is_null() {
        return null("count", inputs);
    }
    call(inputs, || {
        let p = pauli_in(p, "p")?;
        let weight = ricemath_pauli::weight(&p);
        if out_len < weight {
            return Err(Error::BufferTooSmall {
                needed: weight,
                found: out_len,
            });
        }
        for (i, q) in ricemath_pauli::support(&p).enumerate() {
            store(out.wrapping_add(i), q);
        }
        store(count, weight);
        Ok(())
    })
}
/// Multiply two strings, preserving the exact phase exponent.
/// # Safety
/// Inputs and output must satisfy the crate storage contract, including exclusive output storage.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_pauli_product(
    a: *const RmPauliString,
    b: *const RmPauliString,
    out: *mut RmPauliString,
) -> i32 {
    call(&["a", "b", "out"], || {
        let raw = descriptor(out, "out")?;
        separate(raw, &[descriptor(a, "a")?, descriptor(b, "b")?], "out")?;
        let a = pauli_in(a, "a")?;
        let b = pauli_in(b, "b")?;
        let mut p = pauli_out(out, "out")?;
        ricemath_pauli::product(&a, &b, &mut p)?;
        let value = p.phase();
        phase(out, value);
        Ok(())
    })
}
/// Return the symplectic inner product, 0 or 1.
/// # Safety
/// Inputs must satisfy the crate storage contract; `out` must hold one exclusive writable u8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_pauli_symplectic_inner_product(
    a: *const RmPauliString,
    b: *const RmPauliString,
    out: *mut u8,
) -> i32 {
    scalar(&["a", "b", "out"], out, || {
        ricemath_pauli::symplectic_inner_product(&pauli_in(a, "a")?, &pauli_in(b, "b")?)
    })
}
/// Return 1 when strings commute, otherwise 0.
/// # Safety
/// Inputs must satisfy the crate storage contract; `out` must hold one exclusive writable i32.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_pauli_commutes(
    a: *const RmPauliString,
    b: *const RmPauliString,
    out: *mut i32,
) -> i32 {
    scalar(&["a", "b", "out"], out, || {
        Ok(i32::from(ricemath_pauli::commutes(
            &pauli_in(a, "a")?,
            &pauli_in(b, "b")?,
        )?))
    })
}
/// Extract the error kind from a status code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_pauli_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return the static NUL-terminated error kind name.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_pauli_error_kind_name(code: i32) -> *const c_char {
    match rm_pauli_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"size_mismatch",
        3 => c"not_symplectic",
        4 => c"parse",
        5 => c"buffer_too_small",
        6 => c"null_pointer",
        7 => c"panic",
        8 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Return the static NUL-terminated library version.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_pauli_version() -> *const c_char {
    const VERSION: &CStr =
        match CStr::from_bytes_with_nul(concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes()) {
            Ok(v) => v,
            Err(_) => c"",
        };
    VERSION.as_ptr()
}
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
    // SAFETY: Each call uses live, aligned storage of the required size; invalid inputs are intentional.
    macro_rules! invoke { ($f:ident($($v:expr),*)) => {{
        // SAFETY: Test-owned storage is live and sized; invalid pointers exercise validation only.
        unsafe { $f($($v),*) }
    }}; }
    #[test]
    fn sizes_and_layouts() -> Result<(), Box<dyn std::error::Error>> {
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
    fn letters_support_and_identity() -> Result<(), Box<dyn std::error::Error>> {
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
    fn products_and_relations() -> Result<(), Box<dyn std::error::Error>> {
        for (left,right) in [("+X","+Z")].into_iter().chain(["+XYZI","-iZZXY","+IIIX"].into_iter().flat_map(|a| ["+XYZI","-iZZXY","+IIIX"].map(|b|(a,b)))) {
            let (_ax,_az,a)=string(left)?; let (_bx,_bz,b)=string(right)?;
            let (ox,oz,mut out)=string(left)?; let mut ex=vec![0;ricemath_pauli::words(a.n)]; let mut ez=ex.clone();
            let pa=pauli_in(&raw const a,"a")?; let pb=pauli_in(&raw const b,"b")?;
            let mut expected=Pauli::identity(a.n,&mut ex[..],&mut ez[..])?;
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
    fn errors_preserve_outputs() -> Result<(), Box<dyn std::error::Error>> {
        let (_x,_z,mut a)=string("+XYZI")?; let (_x2,_z2,mut b)=string("+X")?; let (_xo,_zo,mut out)=string("+XYZI")?;
        assert_eq!(invoke!(rm_pauli_product(&raw const a,&raw const b,&raw mut out)),514);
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
    fn boundary_edge_cases() -> Result<(), Box<dyn std::error::Error>> {
        let (_x,_z,mut p)=string("+XYZI")?; let mut value=99;
        p.z=p.x; assert_eq!(invoke!(rm_pauli_identity(&raw mut p)),257);
        p.n=RM_PAULI_MAX_QUBITS+1; assert_eq!(invoke!(rm_pauli_letter(&raw const p,0,&raw mut value)),257); assert_eq!(value,99);
        let (_x,_z,p)=string("+XYZI")?; let mut count=99;
        assert_eq!(invoke!(rm_pauli_support(&raw const p,core::ptr::null_mut(),0,&raw mut count)),518); assert_eq!(count,99);
        let (_x2,_z2,b)=string("+X")?; let mut inner=99;
        assert_eq!(invoke!(rm_pauli_symplectic_inner_product(&raw const p,&raw const b,&raw mut inner)),514); assert_eq!(inner,99);
        assert_eq!(call(&[],|| -> Result<(),Error> { panic!("test boundary"); }),RM_PAULI_PANIC);
        assert_eq!(error_code(&Error::InvalidInput{name:"n",reason:"r"},&["p"]),1);
        Ok(())
    }
    #[test]
    fn error_names_and_version() -> Result<(), Box<dyn std::error::Error>> {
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
}
