# worker notes
- Plan: fix 11 spec citation lines (remove plan row/task names), add tools/check_user_text.py with self-test, add gate step, fix same words in other files.
- Why: user pages must not show internal task names; gate must stop regressions.
- Review finding: ruff baseline lacks check_user_text.py findings; add types/docstrings or baseline entries.
- 15:42 check_user_text rewritten for ruff (typed, pathlib, no shebang); checker passes; lint rerun
- 15:42 specs and pages checks pass; committing
