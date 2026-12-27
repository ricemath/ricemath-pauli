I will update the five named language pages so installation and API text comes before technical notes.
I will preserve code blocks, commands, values, function names, and footer text.
I will update affected documentation assertions and run the focused page and language checks.
The full gate is reserved for the factory under the session time limit.
Found state sections after the C# and Java footers, repeated Fortran test prose, and XLL build details in user sections; will relocate them and preserve examples.
Added a failing Node regression check before edits. Relocated state documentation, build/test prose, and Java publishing details; page checker and wording regression now pass.
The XLL footer initially copied the user-page marker and triggered unrelated full-page checks. Removed only that marker; check_pages now passes. Updated Excel's manual-step assertion with its new wording.
All five Excel documentation tests pass, including the new five-page regression (under 1 second total). ESLint and strict TypeScript checks pass. Investigating the base comparison tool's unexpected fence count before final preservation verification.
Prettier and user-text checks pass. The larger Excel page was already present on entry (110005 bytes in the supplied context); preservation now checks that every base item remains. Also moved XLL ABI implementation notes into technical notes.
Final page checks and all five Node documentation tests pass after the XLL ABI-note move. Every base code block, table row, function heading, and existing footer remains. Built the XLL document checker with the gate's warning flags; running it under Wine next.
Standalone XLL docs.exe returned #NUM! for unchanged examples; it lacks the harness host setup. Checking through the existing gate harness instead. Removed the XLL trailing blank line reported by diff --check.
The page checker and whitespace check remain green. The existing XLL harness and Rust documentation-link check are running; no library code or example output was changed.
Completed: XLL gate harness passes (41512 replayed, 0 differences, 0 failures), confirming the standalone failure was absent with host setup. Rust readme_and_guide_links_resolve passes. All five Node docs tests, check_pages, check_user_text, strict TypeScript, ESLint, Prettier, base-content preservation, and diff --check pass. Full gate remains for the factory as instructed; no library code or fixture changed.
