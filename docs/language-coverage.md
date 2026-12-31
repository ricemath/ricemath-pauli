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
