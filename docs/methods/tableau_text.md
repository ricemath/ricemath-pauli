# Methods of the functions of src/tableau_text.rs

Each section says what the function calculates, the equation, the steps the code does, the range and the errors, and the derivation or the source. The code decides; a difference is a fault of this page.

## parse_tableau

**What it calculates.** Reads a tableau from text: 2 n rows separated by commas, each row an optional + or - and n letters I, X, Y, Z.

**Equation.** Row r is the image of X_r (r < n) or Z_(r - n); letter bits I = (0,0), X = (1,0), Y = (1,1), Z = (0,1); a leading - sets the sign bit.

**Steps in the code.** Split at commas. For each row: skip one sign character, reject an empty row (Parse, position), reject a letter outside I, X, Y, Z, set n from the first row, reject a row of another length. Require 2 n rows. Check the two buffers against tableau_bits_len and tableau_signs_len (BufferTooSmall). Clear and write the bits and signs, then Tableau::new on the first needed words of each buffer.

**Range and errors.** Parse { position, reason } for the text; InvalidInput for n out of range; BufferTooSmall for short buffers; NotSymplectic when the rows are not a symplectic basis.

**Derivation or source.** Definition. A fixed text form; the bits are those of the letters.

## write_tableau

**What it calculates.** Writes the tableau in the form that parse_tableau reads.

**Equation.** None.

**Steps in the code.** For r in 0..2n: a comma before every row but the first, then - or + from the sign bit, then the letter of each qubit from Pauli::letter. Tableau implements Display with this function.

**Range and errors.** Returns fmt::Error when the writer fails (or row/letter lookup fails, which does not happen for a valid tableau).

**Derivation or source.** Definition.
