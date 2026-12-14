"""Write the tested copies of the README examples at the end of tests/doc_examples.rs. Worker tool.

Usage: python3 -I docs/worker-notes/gen_tests.py [--bless]
--bless makes the test write the real outputs to docs/worker-notes/outputs.txt; fill.py then puts them in README.md.
"""
import re, sys
bless = "--bless" in sys.argv
readme = open("README.md", encoding="utf-8").read()
path = "tests/doc_examples.rs"
src = open(path, encoding="utf-8").read()
MARK = "// BEGIN GENERATED README EXAMPLES"
src = src.split(MARK)[0].rstrip("\n") + "\n"
blocks = []
for chunk in readme.split("```rust\n")[1:]:
    body, _, rest = chunk.partition("```\n")
    if rest.lstrip("\n").startswith("```text\n"):
        blocks.append(body)
fns, names = [], []
for i, body in enumerate(blocks, 1):
    ind = "".join("    " + l + "\n" if l else "\n" for l in body.splitlines())
    call = ""
    if "fn main() -> Result" in body:
        call = "    let _ = main();\n"
    elif "fn main() {" in body:
        call = "    main();\n"
    names.append(f"readme_example_{i:02}")
    fns.append(f"fn readme_example_{i:02}() -> Result<String, Box<dyn std::error::Error>> {{\n    take();\n{ind}{call}    Ok(take())\n}}\n")
out = MARK + " (docs/worker-notes/gen_tests.py)\n"
out += """
use std::cell::RefCell;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn emit(args: std::fmt::Arguments<'_>) {
    OUT.with(|out| {
        let mut out = out.borrow_mut();
        out.push_str(&args.to_string());
        out.push('\\n');
    });
}

fn take() -> String {
    OUT.with(|out| std::mem::take(&mut *out.borrow_mut()))
}

// The examples print through `emit`, so the test can compare the printed result with the README.
macro_rules! println {
    ($($arg:tt)*) => {
        emit(format_args!($($arg)*))
    };
}

"""
out += "\n".join(fns)
out += "\nconst BLESS_PLACEHOLDER\ntype Example = fn() -> Result<String, Box<dyn std::error::Error>>;\n\n"
out += "#[test]\nfn readme_examples_run_and_print_their_results() {\n"
out += "    // Given each README example, when it runs, then its printed result equals the text block after it.\n"
out += "    let examples: [Example; %d] = [\n" % len(names) + "".join(f"        {n},\n" for n in names) + "    ];\n"
out += '''    let source = include_str!("doc_examples.rs");
    let mut found = 0;
    let mut printed = String::new();
    for chunk in include_str!("../README.md").split("```rust\\n").skip(1) {
        let (body, rest) = chunk.split_once("```\\n").unwrap_or_default();
        let Some(after) = rest.trim_start_matches('\\n').strip_prefix("```text\\n") else {
            continue;
        };
        let mut indented = String::new();
        for line in body.lines() {
            if !line.is_empty() {
                indented.push_str("    ");
            }
            indented.push_str(line);
            indented.push('\\n');
        }
        assert!(source.contains(&indented), "example {found} differs from its test");
        let expected = after.split("```").next().unwrap_or_default();
        let actual = examples[found]().unwrap();
        printed.push_str(&actual);
        printed.push('\\u{1}');
        if !BLESS {
            assert_eq!(actual, expected, "example {found}");
        }
        found += 1;
    }
    assert_eq!(found, examples.len());
    if BLESS {
        std::fs::write("docs/worker-notes/outputs.txt", printed).unwrap();
    }
}
'''
out = out.replace('const BLESS_PLACEHOLDER', 'const BLESS: bool = %s;' % ('true' if bless else 'false'))
src += "\n" + out
open(path, "w", encoding="utf-8").write(src)
print(len(blocks), "examples")
