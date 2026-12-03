I will inspect the merged C ABI work and the reported Ruff S603 failure.
I will preserve the task plan, API scope, fixture rules, and existing lint policy.
I will apply only the permitted correction, then run the focused checks and project gate.
The six focused C ABI tests pass. The checkout already retains the approved S603 Ruff baseline entry and has no inline suppression; checking the gate before making any source change.
Configured Ruff, lint-standard validation, and checker self-tests all pass. The reported S603 is the existing fixed-argv call covered by the retained baseline; the owner's latest decision requires leaving check_lints.py unchanged. The full gate is running.
