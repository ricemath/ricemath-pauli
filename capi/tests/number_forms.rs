//! The C number forms follow the shared index, including explicit absences.

use std::{fs, path::Path};

#[test]
fn every_indexed_form_is_present_or_explained() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let index = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_pauli.h")).unwrap();
    let mut count = 0;
    for line in index.lines().skip(1) {
        let cells: Vec<_> = line.split('\t').collect();
        let name = cells.get(1).unwrap();
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            let declaration = format!("rm_pauli_{name}_{suffix}(");
            if cells.get(column) == Some(&"-") {
                assert!(!header.contains(&declaration), "unexpected {declaration}");
                assert_eq!(cells.get(9), Some(&"no real number"), "{line}");
            } else {
                assert!(header.contains(&declaration), "missing {declaration}");
            }
        }
        count += 1;
    }
    assert!(count > 0);
    for page in ["docs/c-api.md", "capi/README.md"] {
        let text = fs::read_to_string(root.join(page)).unwrap();
        assert!(text.contains("## Number types"), "{page}");
        assert!(text.contains("docs/number-forms.tsv"), "{page}");
        assert!(text.contains("no real number"), "{page}");
        for suffix in ["_f32", "_ratio", "_i64"] {
            assert!(text.contains(suffix), "{page}: {suffix}");
        }
    }
}

#[test]
fn header_generator_rejects_a_new_missing_form() {
    use std::process::Command;

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    // Call the validator with an in-memory index so no repository file is changed.
    let code = r"
import io
import pathlib
import runpy
import sys
from unittest.mock import patch

root = pathlib.Path(sys.argv[1])
module = runpy.run_path(str(root / 'tools/gen_capi.py'))
check = module['check_number_forms']
index = (root / 'docs/number-forms.tsv').read_text()
header = (root / 'capi/include/ricemath_pauli.h').read_text()
with patch.object(pathlib.Path, 'open', return_value=io.StringIO(index)):
    check(header)
for form in ('-\tfuture_f32\t-\t-\t-', '-\t-\t-\tfuture_ratio\t-', '-\t-\t-\t-\tfuture_ratio'):
    changed = index.replace('\t-\t-\t-\t-\t-\t', '\t' + form + '\t', 1)
    assert changed != index
    with patch.object(pathlib.Path, 'open', return_value=io.StringIO(changed)):
        try:
            check(header)
        except ValueError as error:
            assert 'missing indexed C form' in str(error), error
        else:
            raise AssertionError('missing C form was accepted')
for suffix in ('f32', 'ratio', 'i64'):
    with patch.object(pathlib.Path, 'open', return_value=io.StringIO(index)):
        try:
            check(header + '\nint rm_pauli_apply_gate_' + suffix + '(void);')
        except ValueError as error:
            assert 'form is absent from the index' in str(error), error
        else:
            raise AssertionError('unlisted C form was accepted')
";
    let result = Command::new("python3")
        .args(["-I", "-c", code])
        .arg(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn a_c_bit_word_above_two_to_the_53_stays_exact() {
    use ricemath_pauli_capi::{RmPauliString, rm_pauli_product, rm_pauli_weight};

    let mut x = [(1_u64 << 53) + 1];
    let mut z = [0_u64];
    let input = RmPauliString {
        n: 64,
        x: x.as_mut_ptr(),
        z: z.as_mut_ptr(),
        phase: 0,
    };
    let mut out_x = [0_u64];
    let mut out_z = [0_u64];
    let mut output = RmPauliString {
        n: 64,
        x: out_x.as_mut_ptr(),
        z: out_z.as_mut_ptr(),
        phase: 0,
    };
    let mut weight = 0;
    // SAFETY: The input owns live words; weight is exclusive and detail is null.
    let code = unsafe { rm_pauli_weight(&raw const input, &raw mut weight, core::ptr::null_mut()) };
    assert_eq!(code, 0);
    assert_eq!(weight, 2);
    // SAFETY: Both input descriptors are read only; output storage is live and disjoint.
    let code = unsafe {
        rm_pauli_product(
            &raw const input,
            &raw const input,
            &raw mut output,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(x, [(1_u64 << 53) + 1]);
    assert_eq!(out_x, [0]);
    assert_eq!(out_z, [0]);
    assert_eq!(output.phase, 0);
}
