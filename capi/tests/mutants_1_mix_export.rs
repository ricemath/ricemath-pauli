//! Regression checks for circuit exports, buffer boundaries and error codes.
use core::ffi::{CStr, c_char};
use ricemath_pauli::{self as core_api, Error, Gate, Pauli, Phase};
use ricemath_pauli_capi as c;

macro_rules! invoke {
    ($f:ident($($arg:expr),*)) => {{
        // SAFETY: Arguments use live, disjoint test storage; nulls exercise validation only.
        unsafe { c::$f($($arg,)* core::ptr::null_mut()) }
    }};
}

fn gate(g: c::RmPauliGate) -> Result<Gate, &'static str> {
    Ok(match g.kind {
        0 => Gate::H(g.a),
        1 => Gate::S(g.a),
        2 => Gate::SDag(g.a),
        3 => Gate::X(g.a),
        4 => Gate::Y(g.a),
        5 => Gate::Z(g.a),
        6 => Gate::Cx(g.a, g.b),
        7 => Gate::Cz(g.a, g.b),
        8 => Gate::Swap(g.a, g.b),
        _ => return Err("unexpected exported gate"),
    })
}

#[test]
fn inverse_exports_s_and_cz_and_reads_the_input() -> Result<(), Box<dyn core::error::Error>> {
    // Given an inverse-S and CZ circuit, when inverted, then every output matches core.
    let input = [
        c::RmPauliGate {
            kind: 2,
            a: 1,
            b: 0,
        },
        c::RmPauliGate {
            kind: 7,
            a: 0,
            b: 1,
        },
    ];
    let mut output = [c::RmPauliGate {
        kind: -1,
        a: 99,
        b: 99,
    }; 2];
    let mut expected = [Gate::H(0); 2];
    core_api::circuit::invert_circuit(2, &[Gate::SDag(1), Gate::Cz(0, 1)], &mut expected)?;
    assert_eq!(
        invoke!(rm_pauli_invert_circuit(
            2,
            input.as_ptr(),
            input.len(),
            output.as_mut_ptr(),
            output.len()
        )),
        0
    );
    for (got, want) in output.into_iter().zip(expected) {
        assert_eq!(gate(got)?, want);
        if got.kind < 6 {
            assert_eq!(got.b, 0);
        }
    }
    Ok(())
}

#[test]
fn packed_output_matches_core_and_replays() -> Result<(), Box<dyn core::error::Error>> {
    // Given a nontrivial Pauli, when reduced to Z, then exported gates and target match core.
    let (mut x, mut z) = ([3u64], [2u64]);
    let p = Pauli::new(2, Phase::ONE, x.as_slice(), z.as_slice())?;
    let mut expected = [Gate::H(0); 16];
    let (length, target) = core_api::synthesis::pauli_to_z_circuit(&p, &mut expected)?;
    assert!(length > 0);
    let raw = c::RmPauliString {
        n: 2,
        x: x.as_mut_ptr(),
        z: z.as_mut_ptr(),
        phase: 0,
    };
    let mut output = [c::RmPauliGate {
        kind: -1,
        a: 99,
        b: 99,
    }; 16];
    let (mut count, mut qubit) = (99, 99);
    assert_eq!(
        invoke!(rm_pauli_pauli_to_z_circuit(
            &raw const raw,
            output.as_mut_ptr(),
            output.len(),
            &raw mut count,
            &raw mut qubit
        )),
        0
    );
    assert_eq!((count, qubit), (length, target));
    for (got, want) in output.iter().take(count).zip(expected.iter()) {
        assert_eq!(gate(*got)?, *want);
        if got.kind < 6 {
            assert_eq!(got.b, 0);
        }
    }
    let (mut ex, mut ez) = (x, z);
    let mut want = Pauli::new(2, Phase::ONE, ex.as_mut_slice(), ez.as_mut_slice())?;
    core_api::circuit::propagate_pauli(expected.get(..length).ok_or("length")?, &mut want)?;
    let mut raw = raw;
    assert_eq!(
        invoke!(rm_pauli_propagate_pauli(
            output.as_ptr(),
            count,
            &raw mut raw
        )),
        0
    );
    let want_phase = u32::from(want.phase().exponent());
    assert_eq!((x, z, raw.phase), (ex, ez, want_phase));
    Ok(())
}

#[test]
fn parse_null_word_arrays_are_reported_separately() {
    // Given exactly one null output array, when parsing, then its field and argument are reported.
    for null_x in [true, false] {
        let mut storage = [0u64];
        let mut out = c::RmPauliString {
            n: 1,
            phase: 3,
            x: if null_x {
                core::ptr::null_mut()
            } else {
                storage.as_mut_ptr()
            },
            z: if null_x {
                storage.as_mut_ptr()
            } else {
                core::ptr::null_mut()
            },
        };
        let mut detail = c::fault_of(&Error::NotSymplectic, &[]).detail();
        // SAFETY: Text and descriptor are live; the null array must be rejected before use.
        let code =
            unsafe { c::rm_pauli_parse_pauli(c"X".as_ptr(), 1, &raw mut out, 1, &raw mut detail) };
        assert_eq!(code, 774);
        assert_eq!(
            (
                detail.code,
                detail.set,
                detail.expected,
                detail.found,
                detail.index
            ),
            (774, 0, 0, 0, 0)
        );
        let field = if null_x { c"x" } else { c"z" };
        // SAFETY: The library writes a NUL-terminated field in this live struct.
        assert_eq!(unsafe { CStr::from_ptr(detail.field.as_ptr()) }, field);
        assert_eq!((out.n, out.phase), (1, 3));
    }
}

#[test]
fn text_exact_capacity_and_short_buffers() -> Result<(), Error> {
    // Given each capacity around the text length, when writing, then NUL and details are exact.
    let (mut x, mut z) = ([1], [1]);
    let p = Pauli::new(1, Phase::ONE, x.as_slice(), z.as_slice())?;
    let mut expected = String::new();
    core_api::write_pauli(&p, &mut expected).map_err(|_| Error::NotSymplectic)?;
    let raw = c::RmPauliString {
        n: 1,
        x: x.as_mut_ptr(),
        z: z.as_mut_ptr(),
        phase: 0,
    };
    for capacity in 0..=expected.len() + 1 {
        let mut buf: [c_char; 8] = [65; 8];
        let mut len = 99;
        let mut detail = c::fault_of(&Error::NotSymplectic, &[]).detail();
        // SAFETY: Buffer has at least capacity writable bytes; outputs are disjoint.
        let code = unsafe {
            c::rm_pauli_write_pauli(
                &raw const raw,
                buf.as_mut_ptr(),
                capacity,
                &raw mut len,
                &raw mut detail,
            )
        };
        if capacity <= expected.len() {
            assert_eq!(code, 5);
            assert_eq!(
                (len, detail.code, detail.set, detail.expected, detail.found),
                (
                    99,
                    5,
                    3,
                    u64::try_from(expected.len() + 1).map_err(|_| Error::NotSymplectic)?,
                    u64::try_from(capacity).map_err(|_| Error::NotSymplectic)?
                )
            );
        } else {
            assert_eq!(
                (code, len, detail.code, detail.set),
                (0, expected.len(), 0, 0)
            );
            // SAFETY: Successful write guarantees a NUL within buf.
            assert_eq!(
                // SAFETY: Successful write placed a NUL in this live buffer.
                unsafe { CStr::from_ptr(buf.as_ptr()) }.to_bytes(),
                expected.as_bytes()
            );
            assert_eq!(buf.get(expected.len()), Some(&0));
            assert_eq!(buf.get(capacity), Some(&65));
        }
    }
    Ok(())
}

#[test]
fn every_kind_name_uses_only_low_eight_bits() {
    // Given all documented kinds and argument positions, when decoded, then numeric kind and name agree.
    let names = [
        c"ok",
        c"invalid_input",
        c"size_mismatch",
        c"not_symplectic",
        c"parse",
        c"buffer_too_small",
        c"null_pointer",
        c"panic",
        c"unknown_error",
    ];
    for (kind, name) in (0i32..).zip(names) {
        for position in [0, 1, 7, 255] {
            let code = kind + 256 * position;
            assert_eq!(c::rm_pauli_error_kind(code), kind);
            // SAFETY: The exported name is a static NUL-terminated string.
            assert_eq!(
                // SAFETY: The function returns a static NUL-terminated string.
                unsafe { CStr::from_ptr(c::rm_pauli_error_kind_name(code)) },
                name
            );
        }
    }
}
