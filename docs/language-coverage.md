# Language coverage

Each language folder of this library should offer the same functions as the C header
`capi/include/ricemath_pauli.h`. A function that a language cannot offer has a row in the table below,
with the reason in plain words. A function that is not written yet is in
`tools/language_gaps/LANGUAGE.txt`, one sorted function name per line. A language with no gaps
has no file. These lists only become shorter. The tool `tools/check_language_functions.py`
checks both in the gate.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

| language | function | reason |
| --- | --- | --- |
| matlab | state_apply_circuit | the name is ricemath.pauli.apply_circuit |
| excel-xll | random_clifford | takes a random source callback; a worksheet function cannot pass one |
| excel-xll | random_pauli | takes a random source callback; a worksheet function cannot pass one |
| excel-xll | random_pauli_nonidentity | takes a random source callback; a worksheet function cannot pass one |
| go | state_apply_circuit | the name is ApplyStateCircuit |
| go | state_apply_gate | the name is ApplyStateGate |
| perl | set_letter | a Pauli string is a mutable hash; set the letter bits in x and z directly |
| perl | state_apply_circuit | the name is apply_circuit; a state is a tableau hash |
| perl | state_apply_gate | the name is apply_gate; a state is a tableau hash |
| perl | tableau_identity | the name is zero_state; it writes the same identity tableau |
| perl | tableau_row | a tableau is a hash; write_tableau gives its rows as comma-separated text |
| r | state_apply_circuit | the name is apply_circuit; a state is a tableau text |
| r | state_apply_gate | the name is apply_gate; a state is a tableau text |
| r | zero_state | the name is tableau_identity; a state is a tableau text |
