# Gate step: lint of the languages other than Rust and Python, one script. A missing tool is an error.
step "lint script: every language"
sh tools/lint.sh --all
