# Pure Go package pauli

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, phases, errors, gates, fixture reader | Done |
| 2 | Pauli strings and products | Done |
| 3 | Tableaux and storage | Done |
| 4 | Text forms | Done |
| 5 | Single-qubit and two-qubit gates | Done |
| 6 | Conjugation, composition, inverse, random sampling | Done |
| 7 | Circuits and synthesis; complete function coverage | Done |
| 8 | This document and checked examples | Done |
| 9 | cgo package | Planned |

## Use

The module path is `github.com/ricemath/ricemath-pauli-rust/go`; its package is
`pauli`. It requires Go 1.24 or newer and uses the standard library only.
It is not published. Use a local clone and a `replace` line in your application's
`go.mod`, adjusting the path to your clone:

```go
module example.com/myapp

go 1.24

require github.com/ricemath/ricemath-pauli-rust/go v0.0.0

replace github.com/ricemath/ricemath-pauli-rust/go => ../ricemath-pauli-rust/go
```

Import it in Go source with:

```go
import pauli "github.com/ricemath/ricemath-pauli-rust/go"
```

Provide caller storage as slices of `uint64`. Constructors share those slices;
keep their lengths and zero padding intact. Supported Pauli and tableau sizes are
1 through 16384 qubits. Qubit q is bit q%64 of word q/64. Each Pauli has x and z
slices of `Words(n)` words. Each tableau has `4*n*Words(n)` bit words and
`Words(2*n)` sign words. Rows are images of X generators, then Z generators.
Outputs and work buffers must not overlap inputs where function comments forbid
it. A zero-value Pauli or tableau is not a constructed valid object.

## API

The following table covers all 56 Rust free functions checked by
`TestEveryRustFunctionHasAGoFunction`. Names are case-sensitive: `ApplyCx` is the
operation, while `NewCX` constructs a gate. Go generic storage parameters accept
slice types whose underlying type is `[]uint64`.

Algebraic values are dimensionless. Sizes count qubits, gates, bytes, or 64-bit
words as specified below; no API uses physical units or floating point.

| Rust function | Go function | Units / result |
|---|---|---|
| `words` | `Words` | Bit count to 64-bit word count |
| `weight` | `Weight` | Nonidentity qubit count |
| `support` | `NewSupport` | Iterator of qubit indices |
| `product` | `Product` | Exact Pauli with phase |
| `symplectic_inner_product` | `SymplecticInnerProduct` | Parity bit (0 or 1) |
| `commutes` | `Commutes` | Boolean |
| `tableau_bits_len` | `TableauBitsLen` | Qubit count to 64-bit word count |
| `tableau_signs_len` | `TableauSignsLen` | Qubit count to 64-bit word count |
| `is_symplectic` | `IsSymplectic` | Boolean |
| `conjugate` | `Conjugate` | Exact Pauli with phase |
| `compose` | `Compose` | Updated tableau; indices in qubits |
| `inverse` | `Inverse` | Updated tableau; indices in qubits |
| `conjugate_inverse` | `ConjugateInverse` | Exact Pauli with phase |
| `random_clifford` | `RandomClifford` | Uniform uint64 words to exact Pauli or tableau |
| `random_pauli` | `RandomPauli` | Uniform uint64 words to exact Pauli or tableau |
| `random_pauli_nonidentity` | `RandomPauliNonidentity` | Uniform uint64 words to exact Pauli or tableau |
| `parse_pauli` | `ParsePauli` | Text bytes to Pauli or tableau |
| `write_pauli` | `WritePauli` | Pauli or tableau to text bytes |
| `parse_pauli_reversed` | `ParsePauliReversed` | Text bytes to Pauli or tableau |
| `write_pauli_reversed` | `WritePauliReversed` | Pauli or tableau to text bytes |
| `parse_pauli_sparse` | `ParsePauliSparse` | Text bytes to Pauli or tableau |
| `write_pauli_sparse` | `WritePauliSparse` | Pauli or tableau to text bytes |
| `parse_tableau` | `ParseTableau` | Text bytes to Pauli or tableau |
| `write_tableau` | `WriteTableau` | Pauli or tableau to text bytes |
| `apply_h` | `ApplyH` | Updated tableau; indices in qubits |
| `apply_s` | `ApplyS` | Updated tableau; indices in qubits |
| `apply_s_dag` | `ApplySDag` | Updated tableau; indices in qubits |
| `apply_x` | `ApplyX` | Updated tableau; indices in qubits |
| `apply_y` | `ApplyY` | Updated tableau; indices in qubits |
| `apply_z` | `ApplyZ` | Updated tableau; indices in qubits |
| `apply_sqrt_x` | `ApplySqrtX` | Updated tableau; indices in qubits |
| `apply_sqrt_x_dag` | `ApplySqrtXDag` | Updated tableau; indices in qubits |
| `apply_sqrt_y` | `ApplySqrtY` | Updated tableau; indices in qubits |
| `apply_sqrt_y_dag` | `ApplySqrtYDag` | Updated tableau; indices in qubits |
| `apply_cx` | `ApplyCx` | Updated tableau; indices in qubits |
| `apply_cz` | `ApplyCz` | Updated tableau; indices in qubits |
| `apply_swap` | `ApplySwap` | Updated tableau; indices in qubits |
| `apply_cy` | `ApplyCy` | Updated tableau; indices in qubits |
| `apply_iswap` | `ApplyIswap` | Updated tableau; indices in qubits |
| `apply_iswap_dag` | `ApplyIswapDag` | Updated tableau; indices in qubits |
| `apply_sqrt_xx` | `ApplySqrtXx` | Updated tableau; indices in qubits |
| `apply_sqrt_xx_dag` | `ApplySqrtXxDag` | Updated tableau; indices in qubits |
| `apply_sqrt_yy` | `ApplySqrtYy` | Updated tableau; indices in qubits |
| `apply_sqrt_yy_dag` | `ApplySqrtYyDag` | Updated tableau; indices in qubits |
| `apply_sqrt_zz` | `ApplySqrtZz` | Updated tableau; indices in qubits |
| `apply_sqrt_zz_dag` | `ApplySqrtZzDag` | Updated tableau; indices in qubits |
| `apply_gate` | `ApplyGate` | Updated tableau; indices in qubits |
| `apply_circuit` | `ApplyCircuit` | Updated tableau; indices in qubits |
| `invert_circuit` | `InvertCircuit` | Gate list in reversed inverse order |
| `cancel_inverse_pairs` | `CancelInversePairs` | Gate count; output prefix is valid |
| `propagate_pauli` | `PropagatePauli` | Exact Pauli with phase |
| `propagate_pauli_back` | `PropagatePauliBack` | Exact Pauli with phase |
| `synthesis_bound` | `SynthesisBound` | Qubit count to gate count |
| `synthesize` | `Synthesize` | Gate count; output prefix is valid |
| `pauli_to_z_bound` | `ToZBound` | Updated tableau; indices in qubits |
| `pauli_to_z_circuit` | `ToZCircuit` | Updated tableau; indices in qubits |

`Compose(first, second, out)` represents second * first. Gate lists are in time
order. `Conjugate` computes C P C^dagger; `ConjugateInverse` computes C^dagger P C.
`Synthesize` returns a gate prefix rebuilding its input and leaves identity in
its work tableau. `ToZCircuit` reduces a nonidentity Hermitian Pauli to +Z at
the returned target qubit.

| Rust type / item | Go name | Units / behavior |
|---|---|---|
| `Pauli<S>` | `Pauli[T]` | n qubits, exact phase, shared x/z words |
| `Pauli::new`, `Pauli::identity` | `NewPauli`, `PauliIdentity` | Checked constructors on caller words |
| `Pauli::n`, `phase`, `x`, `z`, `view` | `Pauli.N`, `Phase`, `X`, `Z`, `View` | Qubits, phase, word slices, shared view |
| `Pauli::set_phase`, `letter`, `set_letter` | `Pauli.SetPhase`, `Letter`, `SetLetter` | Phase or letter at a qubit index |
| `Letter::{I,X,Y,Z}` | `Letter`, `LetterI`, `LetterX`, `LetterY`, `LetterZ` | Dimensionless Pauli letters; `Letter.String` writes a letter |
| `Phase` | `Phase` | Power of i modulo 4 |
| `Phase::{ONE,I,MINUS_ONE,MINUS_I}` | `PhaseOne`, `PhaseI`, `PhaseMinusOne`, `PhaseMinusI` | Dimensionless exact phase |
| `Phase::from_exponent`, `exponent`, `is_real`, `conj`, `mul` | `PhaseFromExponent`, `Phase.Exponent`, `IsReal`, `Conj`, `Mul` | Exponent modulo 4; phase operations |
| `Support`, `Iterator::next` | `Support[T]`, `Support.Next` | Ascending qubit indices, boolean indicates availability |
| `Tableau<S>` | `Tableau[T]` | Clifford generator images and sign bits |
| `Tableau::new`, `Tableau::identity` | `NewTableau`, `TableauIdentity` | Checked constructors on caller words |
| `Tableau::n`, `bits`, `signs`, `view`, `row` | `Tableau.N`, `Bits`, `Signs`, `View`, `Row` | Qubit count, words, shared views; row index in [0,2n) |
| `Display` for `Tableau` | `Tableau.String` | Canonical signed rows separated by commas |
| `Display` for `Pauli` | `WritePauli` with an `io.Writer` | Canonical phase and letters; qubit zero first |
| `Gate` | `Gate`, `GateKind` | Kind and zero-based qubit fields A and B |
| `Gate::{H,S,SDag,X,Y,Z}` | `NewH`, `NewS`, `NewSDag`, `NewX`, `NewY`, `NewZ` | Single-qubit constructors; indices unchecked |
| `Gate::{CX,CZ,Swap}` | `NewCX`, `NewCZ`, `NewSwap` | Two-qubit constructors; indices unchecked |
| Gate variants | `GateH`, `GateS`, `GateSDag`, `GateX`, `GateY`, `GateZ`, `GateCX`, `GateCZ`, `GateSwap` | GateKind constants |
| `Gate::check`, `Gate::inverse` | `Gate.Check`, `Gate.Inverse` | Validate qubit indices; inverse preserves indices |
| `Error` | `error` and the five concrete pointer types below | Error category and details |
| `MAX_QUBITS` | Literal limit 16384; no exported constant | Qubits |
| `VERSION` | `Version` | Ported Rust crate version |

## Errors

Use `errors.Is(err, sentinel)` for a category, including a wrapped error. Use
`errors.As(err, &detail)` to read fields from the concrete pointer type.
The example below demonstrates both. These error texts match Rust `Display`;
braced names denote substituted field values.

| Rust variant | Go sentinel | Go concrete type and fields | Display text |
|---|---|---|---|
| `InvalidInput` | `ErrInvalidInput` | `*InvalidInputError`: Name, Reason | `invalid input {name}: {reason}` |
| `SizeMismatch` | `ErrSizeMismatch` | `*SizeMismatchError`: Name, Expected, Found | `size of {name} is {found}, expected {expected}` |
| `NotSymplectic` | `ErrNotSymplectic` | `*NotSymplecticError` | `the tableau is not symplectic` |
| `Parse` | `ErrParse` | `*ParseError`: Position, Reason | `parse error at byte {position}: {reason}` |
| `BufferTooSmall` | `ErrBufferTooSmall` | `*BufferTooSmallError`: Needed, Found | `output slice has length {found}, needs {needed}` |

Positions are byte offsets. Expected/Found count qubits or storage elements as
named by the operation; Needed/Found count output elements. Parsers check text
and capacity before writes; tableau parsing then checks symplectic validity.
`IsSymplectic` returns false without an error for a validly stored nonsymplectic
matrix. Writers propagate `io.Writer` errors, including `io.ErrShortWrite`.
Random sampling requires independent uniform words. After 1000 rejected row
draws, `RandomClifford` returns `ErrInvalidInput` and resets output to identity.

## Results

Go functions follow the steps of the Rust code with the same integer roles:
Rust `u64`, `u32`, and `u8` correspond to Go `uint64`, `uint32`, and `uint8`;
Rust `usize` sizes and indices use Go `int`. Neither implementation has a float
API. Phase exponents and every algebraic result are exact integers and bits;
there is no rounding or tolerance. The qubit limit keeps all sizes and synthesis
bounds within a signed 32-bit int.

Go tests replay the same fixture rows as Rust tests, comparing exact text forms.
The fixtures originate from the independent oracle routes described in
[PLAN.md](../PLAN.md); they are not produced by calling the Go functions.

## Tests

The shared `tests/fixtures/` replays read `sizes.tsv`, `paulis.tsv`, `tableaux.tsv`,
`text.tsv`, `gates.tsv`, and `ops.tsv`. Additional replays in `tests/data/` read
`reversed_text.tsv`, `sparse_text.tsv`, `sqrt_gates.tsv`, `two_more.tsv`,
`sqrt_pp.tsv`, `random_pauli.tsv`, `conjugate_inverse.tsv`, `circuit_ops.tsv`,
`propagate.tsv`, and `pauli_to_z.tsv`.

From the repository root, `nice -n 10 tools/gate.sh` runs the full project gate.
Its Go steps use local tools, `GOTOOLCHAIN=local`, `GOPROXY=off`, and `GOWORK=off`.
The commands below show its checks (run commands that use `./...` from `go/`):

```sh
go build ./...
go vet ./...
gofumpt -l go
goimports -l go
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

Run `gofumpt -l go` and `goimports -l go` from the repository root; both must
print nothing. `golangci-lint` discovers `go/.golangci.yml` when run from `go/`.
The gate skips unavailable lint tools. Without a C compiler it runs ordinary
Go tests with `CGO_ENABLED=0` and reports that the race check was skipped.
It also checks that this module has no `require` directive and no `go.sum`.

The gate cross builds each pair below with `CGO_ENABLED=0`, then vets the
big-endian target:

```sh
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

Run the examples and document checks alone from `go/`:

```sh
go test -race -run 'Example|Docs' -v ./...
```

## Example

`go/example_test.go` contains five checked examples. `ExampleWords` uses the
first `words` row in `sizes.tsv`, `ExampleTableauBitsLen` uses its first valid
size row, and `ExampleParsePauli` uses the first parse row in `text.tsv`.
Those functions have no rows in `ops.tsv`, which covers composition,
conjugation, and inverse. `ExampleRandomClifford` uses a fixed demonstration
stream, not a uniform random source; no random Clifford row exists in `ops.tsv`.
`Example_errors` uses zero qubits, rejected by both Rust and Go.

The two marked bodies below run inside functions in package `pauli_test`, using
imports `fmt`, `errors`, and the module path above. `go test` checks all five
Output blocks; `TestDocsGoHoldsTheExample` checks these bodies and the combined
output below. All printed numbers here are exact integers.

```go
fmt.Printf("words for 0 bits: %d\n", pauli.Words(0))
```

```go
_, err := pauli.TableauBitsLen(0)
fmt.Printf("invalid input: %t\n", errors.Is(err, pauli.ErrInvalidInput))
var detail *pauli.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("input: %s\nreason: %s\n", detail.Name, detail.Reason)
}
```

<!-- expected output of go/example_test.go -->
```text
words for 0 bits: 0
invalid input: true
input: n
reason: the number of qubits must be 1 to MAX_QUBITS
```
