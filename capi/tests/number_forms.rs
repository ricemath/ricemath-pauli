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
