# Stabilizer states and measurement (Rust)

Module `ricemath_pauli::state`, file `src/state.rs`, spec `spec/state.yaml`. Later tasks for other
languages (C library, wasm, Python and the rest) read the signatures below. The functions are not
re-exported at the crate root: the language pages list root functions, and the language tasks add
the bindings.

## Signatures

```text
pub struct State<S>            // wraps a Tableau<S>: rows 0..n destabilizers, rows n..2n stabilizers
pub struct Measurement { pub outcome: bool, pub random: bool }   // outcome true is the eigenvalue -1
State::from_tableau(t: Tableau<S>) -> State<S>;  State::n(&self) -> usize;  State::tableau(&self) -> &Tableau<S>
pub fn zero_state(n: usize, bits: S, signs: S) -> Result<State<S>, Error>
pub fn state_work_len(n: usize) -> Result<usize, Error>            // 4 words(n)
pub fn canonical_rows_len(n: usize) -> Result<usize, Error>        // 2 n words(n); signs need words(n)
pub fn apply_gate(state: &mut State<S>, gate: Gate) -> Result<(), Error>
pub fn apply_circuit(state: &mut State<S>, gates: &[Gate]) -> Result<(), Error>
pub fn measure_z(state: &mut State<S>, qubit: usize, random_bit: bool, work: &mut [u64]) -> Result<Measurement, Error>
pub fn measure_pauli(state: &mut State<S>, pauli: &Pauli<P>, random_bit: bool, work: &mut [u64]) -> Result<Measurement, Error>
pub fn expectation(state: &State<S>, pauli: &Pauli<P>, work: &mut [u64]) -> Result<i8, Error>
pub fn reset_z(state: &mut State<S>, qubit: usize, random_bit: bool, work: &mut [u64]) -> Result<Measurement, Error>
pub fn stabilizer_canonical_form(state: &State<S>, rows: &mut [u64], signs: &mut [u64]) -> Result<(), Error>
pub fn states_equal(a: &State<A>, b: &State<B>, work: &mut [u64]) -> Result<bool, Error>
```

Errors: `InvalidInput` (`n`, `qubit`, `pauli` phase, `gate`), `SizeMismatch` (`bits`, `signs`, `rows`,
`pauli`, `b`), `BufferTooSmall` (`work`). Every function checks its inputs before it writes.
A state stays a valid `Tableau`: the rows keep their symplectic pairing after a measurement.

## Method

The code was written from the equations of the task text (`PROVENANCE.md`, spec citation
`read: via`). A random outcome copies the caller's bit; the rows that anticommute with the measured
string are multiplied by the pivot stabilizer; the pivot is copied to its destabilizer and replaced
by the string with the sign of the outcome. A fixed outcome multiplies the stabilizers whose
destabilizers anticommute with the string and reads the sign. All row products keep the phase `i^k`
exactly mod 4.

## Measured accuracy

Everything is exact (bits and integers), so there is no tolerance. `tests/state.rs` compares 1281
operations with dense numpy state vectors (`tools/oracle/gen_state_measure.py`, up to 4 qubits): each
outcome, each probability (1/2 for a random outcome, 1 for a fixed one), and the state after the
measurement (every stabilizer row, and every row of the canonical form, is in the list of all `2^n`
signed Pauli strings that stabilize the dense state). It also checks the Bell and GHZ states, the
repeat of a measurement, and the symplectic structure after 1000 random steps (5 and 70 qubits).

## Left out, with the reason

- `_u`, `_propagate`, `_f32` versions: the crate has no floating point and the results are exact, so
  there is no uncertainty to carry. The probability is the exact 1, 1/2 or 0.
- `libm`, `Float` types: no floating point.
- Root re-exports: not done. Go (`go/state.go`), JavaScript and WebAssembly (`wasm/`, functions 61 to 71) and the Excel Office add-in (`excel/`) have the functions now, besides the C library (`capi/`) and Python (ctypes). Ada has no folder in the repository. The XLL add-in (`excel-xll/`) and COBOL (`cobol/`) have them too. The other language folders do not yet.
- Measurement of X and Y bases as separate names: `measure_pauli` does it.
- `states_equal` does not reduce both states: it tests that each stabilizer of `a` has expectation
  `+1` in `b`, which needs only the work memory. `stabilizer_canonical_form` gives the unique form
  when a caller wants to store or hash a state.
- Mixed states, noise and sampling many shots: not part of this row.
