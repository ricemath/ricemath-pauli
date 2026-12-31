# Language coverage

Each language folder of this library should offer the same functions as the C header
`capi/include/ricemath_pauli.h`. A function that a language cannot offer has a row in the table below,
with the reason in plain words. A function that is not written yet is in `tools/language_gaps.txt`; that
list only becomes shorter. The tool `tools/check_language_functions.py` checks both in the gate.

| language | function | reason |
| --- | --- | --- |
