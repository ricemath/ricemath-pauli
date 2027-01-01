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
    let code = r#"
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
changed = index.replace('\t-\t-\t-\t-\t-\t', '\t-\tapply_gate_f32\t-\t-\t-\t', 1)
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
"#;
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
