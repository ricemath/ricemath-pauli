# ricemath-pauli

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-pauli/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-pauli/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-pauli/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-pauli/blob/main/vb/README.md)

## In plain words

This library does exact arithmetic with the basic building blocks of [quantum error correction](https://en.wikipedia.org/wiki/Quantum_error_correction): [Pauli strings](https://en.wikipedia.org/wiki/Pauli_matrices) and [Clifford operations](https://en.wikipedia.org/wiki/Clifford_gates) on <abbr title="A qubit is the quantum version of a bit. It is the unit of a quantum computer.">qubits</abbr>.
It uses only bits and whole numbers, so no answer has a rounding error.

**What you can do with it:**

- Read a Pauli string from text such as `-XZI`, and write it back: [parse_pauli](#parse_pauli), [write_pauli](#write_pauli).
- Multiply two Pauli strings and get the exact phase: [product](#product).
- Test if two Pauli strings <abbr title="Two Pauli strings commute when the order of their product does not matter.">commute</abbr>: [commutes](#commutes), [symplectic_inner_product](#symplectic_inner_product).
- Measure and locate an error: [weight](#weight), [support](#support).
- Build a Clifford operation gate by gate: [apply_h](#apply_h), [apply_cx](#apply_cx), [apply_circuit](#apply_circuit).
- Follow a Pauli string through a circuit, forward or backward: [conjugate](#conjugate), [propagate_pauli](#propagate_pauli), [propagate_pauli_back](#propagate_pauli_back).
- Join, undo or shorten operations: [compose](#compose), [inverse](#inverse), [invert_circuit](#invert_circuit), [cancel_inverse_pairs](#cancel_inverse_pairs).
- Turn a table back into a list of gates, or make a random operation: [synthesize](#synthesize), [random_clifford](#random_clifford).

**Who uses it:**

- Researchers in <abbr title="Methods that protect the fragile state of a quantum computer from noise.">quantum error correction</abbr> check which errors a code can detect. They follow each error through the circuit that reads the code.
- Authors of [quantum circuit](https://en.wikipedia.org/wiki/Quantum_circuit) <abbr title="A program that follows a quantum circuit on an ordinary computer.">simulators</abbr> store a whole Clifford operation as a small table. They update the table gate by gate instead of storing a huge state.
- Compiler writers shorten circuits. They remove gates that undo each other and rebuild a circuit from a table.
- Teachers and students get exact worked examples, with no rounding errors to explain.

**Main topics:**

- [Pauli matrices](https://en.wikipedia.org/wiki/Pauli_matrices): the four simple operations `I`, `X`, `Y` and `Z` on one qubit. A Pauli string has one of them for each qubit.
- [Clifford gates](https://en.wikipedia.org/wiki/Clifford_gates): quantum steps that turn each Pauli string into another Pauli string. H, S and CX are examples.
- [Quantum logic gates](https://en.wikipedia.org/wiki/Quantum_logic_gate) and [quantum circuits](https://en.wikipedia.org/wiki/Quantum_circuit): the simple steps, and the lists of them in time order.
- [Symplectic vector spaces](https://en.wikipedia.org/wiki/Symplectic_vector_space): the bit rule that tells if two Pauli strings commute.
- [Gottesman-Knill theorem](https://en.wikipedia.org/wiki/Gottesman%E2%80%93Knill_theorem): the reason why a table of `2n` rows is enough to follow a Clifford circuit on an ordinary computer.
- [Gaussian elimination](https://en.wikipedia.org/wiki/Gaussian_elimination): the method that turns a table back into gates.
- [Gram-Schmidt process](https://en.wikipedia.org/wiki/Gram%E2%80%93Schmidt_process): the method that draws a random Clifford operation.

**A small example.** The string `XYZ` times the string `ZZI` is `+YXZ`. The library gives the <abbr title="The sign that goes with a Pauli string: +1, +i, -1 or -i.">phase</abbr> exactly, `+1` in this case. Also, an [H gate](https://en.wikipedia.org/wiki/Quantum_logic_gate#Hadamard_gate) on the identity <abbr title="A table that stores a Clifford operation: what it does to each single X and Z.">tableau</abbr> of 1 qubit turns the image of `X` into `Z`.

![The letters I, X, Y and Z as pairs of bits, and the string XYZ as two bit rows.](../images/pauli-letters-and-bits.svg)

## Words to know

- **[Qubit](https://en.wikipedia.org/wiki/Qubit):** the quantum version of a [bit](https://en.wikipedia.org/wiki/Bit). The library counts qubits from 0.
- **[Pauli string](https://en.wikipedia.org/wiki/Pauli_matrices):** one letter for each qubit. The letters are `I` (do nothing), `X`, `Y` and `Z`. Example: `XZI`.
- **[Phase](https://en.wikipedia.org/wiki/Phase_factor):** a sign that goes with a Pauli string. It is `+1`, `+i`, `-1` or `-i`, where `i` is the [imaginary unit](https://en.wikipedia.org/wiki/Imaginary_unit). In text it is `+`, `+i`, `-` or `-i`.
- **[Clifford operation](https://en.wikipedia.org/wiki/Clifford_gates):** a quantum step that turns each Pauli string into another Pauli string. Gates such as H, S and CX are Clifford operations.
- **[Gate](https://en.wikipedia.org/wiki/Quantum_logic_gate):** one simple step on one or two qubits.
- **[Circuit](https://en.wikipedia.org/wiki/Quantum_circuit):** a list of gates, in time order.
- **Tableau:** a table that stores a Clifford operation. It holds the result of the operation for each single-qubit `X` and `Z`. The first `n` rows are the images of `X_0 .. X_(n-1)`. The next `n` rows are the images of `Z_0 .. Z_(n-1)`.
- **[Conjugation](https://en.wikipedia.org/wiki/Conjugation_(group_theory)):** the way a Clifford operation changes a Pauli string. For an operation `C` and a string `P` it is `C P C^dagger`, where `C^dagger` is the [conjugate transpose](https://en.wikipedia.org/wiki/Conjugate_transpose) of `C`.
- **[Weight](https://en.wikipedia.org/wiki/Hamming_weight):** the number of qubits where a Pauli string is not `I`.
- **[Support](https://en.wikipedia.org/wiki/Support_(mathematics)):** the list of qubits where a Pauli string is not `I`.
- **[Commute](https://en.wikipedia.org/wiki/Commutative_property):** two Pauli strings commute when the order of their product does not matter. Otherwise they [anticommute](https://en.wikipedia.org/wiki/Anticommutativity): the order changes the sign.
- **[Symplectic](https://en.wikipedia.org/wiki/Symplectic_vector_space):** a rule for the bits of a tableau. A tableau from a real Clifford operation obeys it.
- **[Hermitian](https://en.wikipedia.org/wiki/Hermitian_matrix):** here, a Pauli string with phase `+1` or `-1`. It has no `i` in its sign.
- **[Exclusive or](https://en.wikipedia.org/wiki/Exclusive_or):** the bit rule `0+0=0`, `0+1=1`, `1+0=1`, `1+1=0`. The library uses it to multiply Pauli strings.
- **[Word](https://en.wikipedia.org/wiki/Word_(computer_architecture)):** a block of 64 bits. You give the library storage made of words.
- **Storage:** the memory that you own. The library writes its results into it. The library never allocates memory.
- **Random source (`rng`):** a function that gives a random 64-bit word each time that you call it. The library has no random generator of its own.

In every function, a qubit count `n` is from 1 to 16384 unless a line says more. A size error means that your storage has the wrong length.

## How the parts fit together

![A map of the function groups: sizes, Pauli strings, tableau, gates, use of the tableau, synthesis, random functions and text output.](../images/how-the-parts-fit.svg)

- **Sizes** ([words](#words), [tableau_bits_len](#tableau_bits_len), [tableau_signs_len](#tableau_signs_len)) tell you how much storage to make. Call them first.
- **Pauli strings** ([Pauli::new](#paulinew), [Pauli::identity](#pauliidentity)) wrap your storage. Then [product](#product), [commutes](#commutes), [weight](#weight) and [support](#support) work on them.
- **Text** ([parse_pauli](#parse_pauli), [parse_tableau](#parse_tableau), [write_pauli](#write_pauli), [write_tableau](#write_tableau)) reads and writes both kinds of data. Use it at the edges of your program.
- **Gates** ([apply_h](#apply_h) and the others, [apply_gate](#apply_gate), [apply_circuit](#apply_circuit)) change a tableau. Start from the identity tableau and add gates. Each gate goes after the ones that are already there.
- **Conjugation and composition** ([conjugate](#conjugate), [compose](#compose), [inverse](#inverse)) use a finished tableau. Use [propagate_pauli](#propagate_pauli) when you have only a gate list and a few strings.
- **Synthesis** ([synthesis_bound](#synthesis_bound), [synthesize](#synthesize)) goes the other way, from a tableau back to a gate list. [invert_circuit](#invert_circuit) and [cancel_inverse_pairs](#cancel_inverse_pairs) then work on the list.
- **Random** ([random_clifford](#random_clifford), [random_pauli](#random_pauli)) fills a tableau or a string for tests. In the Excel add-in these functions take only `n` (qubits, 1 to 16384) and draw from the random source of the browser, so a result changes at each recalculation; an `n` that is not a whole number from 1 to 16384 gives `#NUM!`. Example: `=PAULI.WEIGHT(PAULI.RANDOM_PAULI_NONIDENTITY(1))` gives `1`.

The usual order of calls: make storage, then a tableau, then gates, then use the tableau or turn it back into gates, then write the result.

When a function has real-number inputs, `name` takes `f64`, `name_f32` takes `f32` and rounds one time, `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios. A ratio result is exact when the calculation uses whole-number operations and every intermediate value fits; a 64-bit integer that `f64` cannot hold exactly is an error. For example, `7_u32` is the measured integer 7 and `(1, 3)` is the exact ratio 1/3. The current crate functions do not take real-number inputs. The complete list is in `docs/number-forms.tsv`.

## Sizes and storage
### words
**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.
**Inputs:** `n`, the number of qubits (any whole number from 0). **Result:** the number of words, `n` divided by 64, rounded up. **It fails when:** never. **Method:** It divides `n` by 64 and rounds up.

**More detail:** A computer stores bits in blocks of 64 bits called words. One bit for each of `n` qubits needs `ceil(n / 64)` words: 1 word for 1 to 64 qubits, 2 words for 65 qubits, and 256 words for the largest size of 16384 qubits. The value for `n = 0` is 0.

**How it fits:** Call it first, then pass the result to [Pauli::new](#paulinew) or [Pauli::identity](#pauliidentity) as the size of `x` and `z`. A tableau needs more storage: see [tableau_bits_len](#tableau_bits_len).

**Sources:** definition; method `docs/methods/pauli.md#words`; complete.

### tableau_bits_len
**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the number of words, 4 times `n` times `words(n)`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`). **Method:** It checks `n` and then multiplies.

**More detail:** A tableau has `2n` rows. Each row has an `x` part and a `z` part of `words(n)` words each. So the `bits` storage needs `2n * 2 * words(n) = 4 n words(n)` words. For 1 qubit the answer is 4. For 65 qubits it is 520. The number counts `u64` words, not bits and not bytes.

**How it fits:** Use it together with [tableau_signs_len](#tableau_signs_len) to make the two arrays that a tableau needs. [words](#words) gives the size of one row part.

**Sources:** definition; method `docs/methods/tableau.md#tableau_bits_len`; complete.

### tableau_signs_len
**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the number of words, `words(2n)`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`). **Method:** It checks `n` and then rounds `2n` bits up to words.

**More detail:** Each of the `2n` rows has one sign, `+` or `-`, kept as one bit. So the signs of a tableau need `2n` bits, which is `words(2n)` words. One word is enough for up to 32 qubits, and 16384 qubits need 512 words.

**How it fits:** Use it with [tableau_bits_len](#tableau_bits_len) to size the storage for a tableau. [parse_tableau](#parse_tableau) and `Tableau::identity` take both arrays.

**Sources:** definition; method `docs/methods/tableau.md#tableau_signs_len`; complete.

### is_symplectic
**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.
**Inputs:** `n`, the number of qubits (1 to 16384); `bits`, exactly `tableau_bits_len(n)` words, with no bit set at or above `n`. **Result:** `true` if the rows obey the symplectic rule, else `false`. **It fails when:** `n` is out of range, a bit at or above `n` is set, or `bits` has the wrong length. **Method:** It checks the commutation of each pair of rows with bit operations.

**More detail:** A real Clifford operation sends `X_0 .. X_(n-1), Z_0 .. Z_(n-1)` to `2n` Pauli strings that obey one rule. For each pair of rows, the [symplectic](https://en.wikipedia.org/wiki/Symplectic_vector_space) product is 1 when the pair is the image of `X_j` and `Z_j`, and 0 for every other pair. The function checks this rule for every pair of rows. A table that fails the rule gives `false`, not an error. The function looks at the bits only and does not look at the signs.

**How it fits:** Use it to check bits that you read from outside, before you build a tableau. [parse_tableau](#parse_tableau) runs the same check for you. The rule uses [symplectic_inner_product](#symplectic_inner_product) on each pair.

**Sources:** derived; method `docs/methods/tableau.md#is_symplectic`; complete.

## Pauli strings
### Pauli::new
**In plain words:** Makes a Pauli string from bits that you already have. Use it when your data is in bit form.
**Inputs:** `n`, the number of qubits (1 to 16384); `phase`; `x` and `z`, bit storage of exactly `words(n)` words each (qubit 0 is the lowest bit; a `Y` sets both bits). **Result:** a Pauli string that uses your storage. **It fails when:** `n` is out of range, a bit at or above `n` is set (invalid input), or `x` or `z` has the wrong length (size mismatch). **Method:** It checks the sizes and the unused bits, then keeps the storage.

**More detail:** A [Pauli string](https://en.wikipedia.org/wiki/Pauli_matrices) is a phase and one letter for each qubit. The library keeps the letters as two bit rows, `x` and `z`: `I` is `x=0, z=0`, `X` is `x=1, z=0`, `Z` is `x=0, z=1` and `Y` is `x=1, z=1`. Qubit 0 is the lowest bit of the first word. For example, `x = 0b011` and `z = 0b110` on 3 qubits is the string `XYZ`. The function does not copy your bits. It keeps your storage.

**How it fits:** Use [Pauli::identity](#pauliidentity) when you want a clean string, and [parse_pauli](#parse_pauli) when your data is text. Then use [product](#product), [commutes](#commutes) or [weight](#weight) on the result.

**Sources:** definition; method `docs/methods/pauli.md#paulinew`; complete.

### Pauli::identity
**In plain words:** Makes the string of all `I` letters with phase `+1`. Use it to get a clean string to write a result into.
**Inputs:** `n`, the number of qubits (1 to 16384); `x` and `z`, writable storage of `words(n)` words each. **Result:** the identity string; your storage is cleared. **It fails when:** `n` is out of range or the storage has the wrong length. **Method:** It checks the sizes and sets all bits to 0.

**More detail:** The identity string has the letter `I` on every qubit and phase `+1`. The function sets every word of `x` and `z` to 0 and keeps the storage. It is a good first step before you call [product](#product), because `product` writes its answer into a string that you already have.

**How it fits:** [words](#words) tells you how large `x` and `z` must be. [Pauli::new](#paulinew) makes a string from bits that you already have.

**Sources:** definition; method `docs/methods/pauli.md#pauliidentity`; complete.

### weight
**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.
**Inputs:** `p`, a Pauli string. **Result:** a count from 0 to the number of qubits; the phase does not matter and a `Y` counts once. **It fails when:** never. **Method:** It counts the qubits where the `x` bit or the `z` bit is set.

**More detail:** The weight of a Pauli string is the number of qubits where the letter is not `I`. It is the [Hamming weight](https://en.wikipedia.org/wiki/Hamming_weight) of the bits `x OR z`. A `Y` counts once, even though it sets two bits. In error correction the weight of an error is the number of qubits that it hits. For `XYZ` the weight is 3 and for `ZZI` it is 2.

**How it fits:** [support](#support) lists the same qubits one by one. Use [product](#product) first when you want the weight of a combined error.

**Sources:** definition; method `docs/methods/pauli.md#weight`; complete.

### support
**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.
**Inputs:** `p`, a Pauli string. **Result:** the qubit numbers, from low to high, one at a time. **It fails when:** never. **Method:** It scans the combined `x` and `z` bits for set bits.

**More detail:** The [support](https://en.wikipedia.org/wiki/Support_(mathematics)) of a Pauli string is the set of qubits where the letter is not `I`. The function gives them one at a time, from the lowest qubit to the highest, and it uses no extra memory. For `ZZI` the support is qubits 0 and 1. The number of items is the [weight](#weight).

**How it fits:** Use it with [weight](#weight) to measure and locate an error. [pauli_to_z_circuit](#pauli_to_z_circuit) uses the lowest support qubit as its target.

**Sources:** definition; method `docs/methods/pauli.md#support`; complete.

### product
**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits; `out`, a Pauli string for the result with that same number. **Result:** `out` holds `a` times `b`, with the correct phase. **It fails when:** `b` or `out` has a different number of qubits than `a` (size mismatch). **Method:** It combines the bits with exclusive or and counts the phase turns from the letters.

**More detail:** Pauli letters multiply by simple rules: `X Y = iZ`, `Y Z = iX` and `Z X = iY`, and the reverse order gives `-i` instead of `i`. So the product of two Pauli strings is again a Pauli string, times a phase `+1`, `+i`, `-1` or `-i`. The function adds the bits with [exclusive or](https://en.wikipedia.org/wiki/Exclusive_or) and counts the phase turns from the letters, so the phase is exact. The order matters: `a b` and `b a` differ by a sign when the strings anticommute. For example, `XYZ` times `ZZI` is `+YXZ`.

**How it fits:** Make the three strings first with [Pauli::identity](#pauliidentity) or [parse_pauli](#parse_pauli). Use [commutes](#commutes) to test if the order of the product matters.

**Sources:** derived; method `docs/methods/pauli.md#product`; complete.

### commutes
**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits. **Result:** `true` if they commute, `false` if they anticommute. **It fails when:** `b` has a different number of qubits than `a` (size mismatch). **Method:** It computes the symplectic inner product and tests whether it is 0.

**More detail:** Two Pauli strings either [commute](https://en.wikipedia.org/wiki/Commutative_property) (`a b = b a`) or [anticommute](https://en.wikipedia.org/wiki/Anticommutativity) (`a b = -b a`). They commute when the letters differ, with both letters not `I`, on an even number of qubits. For example, `X` and `Z` on one qubit anticommute, but `XX` and `ZZ` commute. Checks that commute can be measured together without disturbing each other.

**How it fits:** It tests whether [symplectic_inner_product](#symplectic_inner_product) is 0. Use [product](#product) when you also need the phase of the product.

**Sources:** derived; method `docs/methods/pauli.md#commutes`; complete.

### symplectic_inner_product
**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits. **Result:** 0 or 1. **It fails when:** `b` has a different number of qubits than `a` (size mismatch). **Method:** It takes the parity of the bits of `x_a` with `z_b` and of `z_a` with `x_b`.

**More detail:** The [symplectic](https://en.wikipedia.org/wiki/Symplectic_vector_space) inner product is a bit rule. It is the number of qubits where `a` has `x` and `b` has `z`, plus the number where `a` has `z` and `b` has `x`, taken [mod 2](https://en.wikipedia.org/wiki/Parity_(mathematics)). The result 0 means commute and 1 means anticommute. A number is useful when you fill a matrix of commutation bits, for example for a code.

**How it fits:** [commutes](#commutes) gives the same answer as a true or false value. [is_symplectic](#is_symplectic) uses this product on pairs of tableau rows.

**Sources:** derived; method `docs/methods/pauli.md#symplectic_inner_product`; complete.

## Text
### parse_pauli
**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.
**Inputs:** `s`, the text: an optional sign (`+`, `-`, `+i`, `-i` or `i`) and then 1 to 16384 letters from `I`, `X`, `Y`, `Z` (upper case, no spaces); `x` and `z`, storage of `words(n)` words each, where `n` is the letter count. **Result:** a Pauli string in your storage. **It fails when:** the text has a bad byte or no letter (parse error with the position), it has more than 16384 letters (invalid input `n`), or the storage is too short (buffer too small); nothing is written. **Method:** It reads the sign and then sets the `x` and `z` bits for each letter.

**More detail:** The text form has an optional sign and then one letter for each qubit. The leftmost letter is qubit 0. Lower case letters are not allowed. For example, `+iXYZI` gives the phase `i` and the bits `x = 0b0011`, `z = 0b0110`. The function writes the bits into the storage that you give it and writes nothing if it finds an error.

**How it fits:** [write_pauli](#write_pauli) is the reverse. For a whole Clifford operation use [parse_tableau](#parse_tableau). In Rust, the module `text` also has `parse_pauli_sparse` (factors such as `X0*Z5`) and `parse_pauli_reversed` (qubit 0 is the last letter).

**Sources:** definition; method `docs/methods/text.md#parse_pauli`; complete.

### write_pauli
**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.
**Inputs:** `p`, a Pauli string; `w`, a text writer that takes the output. **Result:** the sign (`+`, `+i`, `-` or `-i`) and one letter for each qubit, sent to `w`. **It fails when:** the writer `w` cannot take the next character. **Method:** It writes the sign from the phase and then one letter for each qubit.

**More detail:** The output is the sign and then one letter for each qubit, with qubit 0 first. The phase is `+`, `+i`, `-` or `-i`. For example, a string with phase `i` and letters `XYZI` becomes `+iXYZI`. The writer `w` is any text writer, so the function needs no allocator.

**How it fits:** [parse_pauli](#parse_pauli) reads this text back. Use it to show the result of [product](#product), [conjugate](#conjugate) or [propagate_pauli](#propagate_pauli).

**Sources:** definition; method `docs/methods/text.md#write_pauli`; complete.

### parse_tableau
**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.
**Inputs:** `s`, the text: `2n` rows with commas between them, each a sign and `n` letters (at most 16384); `bits` and `signs`, storage of `tableau_bits_len(n)` and `tableau_signs_len(n)` words. **Result:** a tableau that uses your storage. **It fails when:** the text is bad (parse error with the position), `n` is above 16384 (invalid input), the storage is too short (buffer too small), or the rows are not symplectic. **Method:** It checks the whole text first, then sets the bits and signs, then checks the symplectic rule.

**More detail:** A tableau has `2n` rows. The first `n` rows are the images of `X_0 .. X_(n-1)` and the next `n` rows are the images of `Z_0 .. Z_(n-1)`. In text the rows have commas between them, and each row is a sign and `n` letters. For example, `+Z,+X` is the Hadamard gate on one qubit: `X` becomes `Z` and `Z` becomes `X`. The function checks the text first and then checks the [symplectic](https://en.wikipedia.org/wiki/Symplectic_vector_space) rule.

**How it fits:** [write_tableau](#write_tableau) is the reverse. Use [tableau_bits_len](#tableau_bits_len) and [tableau_signs_len](#tableau_signs_len) to size the storage, and [parse_pauli](#parse_pauli) for one string.

**Sources:** definition; method `docs/methods/tableau_text.md#parse_tableau`; complete.

### write_tableau
**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.
**Inputs:** `t`, a tableau; `w`, a text writer. **Result:** the rows as text, separated by commas, each with a sign and one letter for each qubit. **It fails when:** the writer `w` cannot take the next character. **Method:** It writes each row as a sign and letters.

**More detail:** The text lists the `2n` rows, the images of `X_0 .. X_(n-1)` first and then the images of `Z_0 .. Z_(n-1)`. Each row is a sign and `n` letters, with qubit 0 first. The text of the Hadamard gate on one qubit is `+Z,+X`. The writer `w` is any text writer.

**How it fits:** [parse_tableau](#parse_tableau) reads the text back. It matches [write_pauli](#write_pauli), which writes one row.

**Sources:** definition; method `docs/methods/tableau_text.md#write_tableau`; complete.

## Gates
Each gate function changes a tableau. After the call, the tableau describes the old operation followed by the new gate. A qubit number `q` is from 0 to `n - 1`. On failure the tableau does not change. A qubit number that is too large, or two equal qubits in a two-qubit gate, is invalid input.

![A table of what the gates H, S, X, Y and Z do to the letters X, Y and Z, and what CX does.](../images/gates-on-pauli-letters.svg)

### apply_h
**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It swaps the `x` and `z` bits of qubit `q` in each row and flips the sign when both are set.

**More detail:** The [Hadamard gate](https://en.wikipedia.org/wiki/Quantum_logic_gate#Hadamard_gate) swaps the roles of `X` and `Z`: `X` becomes `Z`, `Z` becomes `X` and `Y` becomes `-Y`. A tableau stores what an operation does to each single `X` and `Z`. To add a gate after the stored operation, the function applies the gate to every one of the `2n` rows. The new gate comes after the old operation.

**How it fits:** Use [apply_s](#apply_s) for the phase gate and [apply_cx](#apply_cx) for a two-qubit gate. [apply_gate](#apply_gate) picks the gate from data.

**Sources:** derived; method `docs/methods/single.md#apply_h`; complete.

### apply_s
**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It adds the `x` bit to the `z` bit of qubit `q` in each row and flips the sign when both are set.

**More detail:** The [phase gate](https://en.wikipedia.org/wiki/Quantum_logic_gate#Phase_shift_gates) S turns `X` into `Y`, `Y` into `-X` and keeps `Z`. A tableau stores what an operation does to each single `X` and `Z`. To add a gate after the stored operation, the function applies the gate to every one of the `2n` rows. S is not its own inverse: two S gates make a `Z` gate.

**How it fits:** [apply_s_dag](#apply_s_dag) undoes it.

**Sources:** derived; method `docs/methods/single.md#apply_s`; complete.

### apply_s_dag
**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It uses the same bit change as S with the sign rule for the inverse.

**More detail:** This is the inverse of the S gate: it turns `X` into `-Y`, `Y` into `X` and keeps `Z`. A tableau stores what an operation does to each single `X` and `Z`. To add a gate after the stored operation, the function applies the gate to every one of the `2n` rows.

**How it fits:** It undoes [apply_s](#apply_s). [invert_circuit](#invert_circuit) uses it when it reverses a circuit.

**Sources:** derived; method `docs/methods/single.md#apply_s_dag`; complete.

### apply_x
**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It flips the sign of each row that has `Z` or `Y` on qubit `q`.

**More detail:** The [Pauli `X` gate](https://en.wikipedia.org/wiki/Quantum_logic_gate#Pauli-X_gate) flips a qubit like a bit. Under conjugation it keeps `X` and turns `Y` into `-Y` and `Z` into `-Z`. So it changes only signs: it flips the sign of each row that has `Z` or `Y` on the qubit. A tableau stores what an operation does to each single `X` and `Z`. To add a gate after the stored operation, the function applies the gate to every one of the `2n` rows.

**How it fits:** [apply_y](#apply_y) and [apply_z](#apply_z) are the other two Pauli gates. [synthesize](#synthesize) uses these gates to fix the signs at the end.

**Sources:** derived; method `docs/methods/single.md#apply_x`; complete.

### apply_y
**In plain words:** Adds the Pauli `Y` gate to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It flips the sign of each row that has `X` or `Z` on qubit `q`.

**More detail:** The [Pauli `Y` gate](https://en.wikipedia.org/wiki/Quantum_logic_gate#Pauli-Y_gate) keeps `Y` and turns `X` into `-X` and `Z` into `-Z`. It changes only signs: it flips the sign of each row that has `X` or `Z` on the qubit. A tableau stores what an operation does to each single `X` and `Z`. To add a gate after the stored operation, the function applies the gate to every one of the `2n` rows.

**How it fits:** See [apply_x](#apply_x) and [apply_z](#apply_z) for the other Pauli gates.

**Sources:** derived; method `docs/methods/single.md#apply_y`; complete.

### apply_z
**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It flips the sign of each row that has `X` or `Y` on qubit `q`.

**More detail:** The [Pauli `Z` gate](https://en.wikipedia.org/wiki/Quantum_logic_gate#Pauli-Z_gate) is the phase flip. It keeps `Z` and turns `X` into `-X` and `Y` into `-Y`. It changes only signs: it flips the sign of each row that has `X` or `Y` on the qubit. A tableau stores what an operation does to each single `X` and `Z`. To add a gate after the stored operation, the function applies the gate to every one of the `2n` rows.

**How it fits:** See [apply_x](#apply_x) and [apply_y](#apply_y). Two [apply_s](#apply_s) gates in a row make one `Z` gate.

**Sources:** derived; method `docs/methods/single.md#apply_z`; complete.

### apply_cx
**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.
**Inputs:** `t`, the tableau; `control` and `target`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `control` equals `target`. **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

**More detail:** The [controlled-NOT gate](https://en.wikipedia.org/wiki/Controlled_NOT_gate) acts on two qubits. `X` on the control spreads to the target (`X_c` becomes `X_c X_t`), and `Z` on the target spreads to the control (`Z_t` becomes `Z_c Z_t`). A tableau stores what an operation does to each single `X` and `Z`. To add a gate after the stored operation, the function applies the gate to every one of the `2n` rows. The two qubits must be different.

**How it fits:** [apply_cz](#apply_cz) and [apply_swap](#apply_swap) are the other two-qubit gates. [synthesize](#synthesize) uses CX to clear rows.

**Sources:** derived; method `docs/methods/two.md#apply_cx`; complete.

### apply_cz
**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.
**Inputs:** `t`, the tableau; `a` and `b`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `a` equals `b`. **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

**More detail:** The controlled-Z gate flips the phase when both qubits are set. It treats the two qubits in the same way, so their order does not matter. Under conjugation `X_a` becomes `X_a Z_b` and `X_b` becomes `Z_a X_b`. A tableau stores what an operation does to each single `X` and `Z`. To add a gate after the stored operation, the function applies the gate to every one of the `2n` rows.

**How it fits:** [apply_cx](#apply_cx) is the controlled-NOT gate. [apply_gate](#apply_gate) can apply either from a `Gate` value.

**Sources:** derived; method `docs/methods/two.md#apply_cz`; complete.

### apply_swap
**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.
**Inputs:** `t`, the tableau; `a` and `b`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `a` equals `b`. **Method:** It swaps the bits of the two qubits in each row.

**More detail:** The swap gate exchanges the states of two qubits. In a tableau this swaps the bits of the two qubits in every row, and no sign changes. A tableau stores what an operation does to each single `X` and `Z`. To add a gate after the stored operation, the function applies the gate to every one of the `2n` rows.

**How it fits:** [synthesize](#synthesize) uses swap to move a letter into place. The two qubits must be different, like for [apply_cx](#apply_cx).

**Sources:** derived; method `docs/methods/two.md#apply_swap`; complete.

## Circuits
### apply_gate
**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.
**Inputs:** `t`, the tableau; `gate`, one value of `Gate` (`H`, `S`, `SDag`, `X`, `Y`, `Z`, `Cx`, `Cz` or `Swap`) with qubit numbers from 0 to `n - 1`. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or the two qubits of a two-qubit gate are equal (invalid input `gate`). **Method:** It checks the gate and calls the function for that gate.

**More detail:** A `Gate` is a value such as `H(0)`, `S(1)` or `Cx(0, 1)`. The function checks that the qubit numbers are valid and then calls the matching function, for example [apply_h](#apply_h) for `H`. This is useful when the gates come from a file, from a list, or from a user. Nine kinds of gate are possible: `H`, `S`, `SDag`, `X`, `Y`, `Z`, `Cx`, `Cz` and `Swap`.

**How it fits:** [apply_circuit](#apply_circuit) applies a whole list. [invert_circuit](#invert_circuit) and [cancel_inverse_pairs](#cancel_inverse_pairs) work on lists of the same `Gate` values.

**Sources:** definition; method `docs/methods/circuit.md#circuitapply_gate`; complete.

### apply_circuit
**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.
**Inputs:** `t`, the tableau; `gates`, a list of `Gate` values with qubit numbers from 0 to `n - 1`. **Result:** the tableau is updated by all gates, in order. **It fails when:** any gate has a qubit number that is too large or two equal qubits (invalid input `gate`); the tableau does not change. **Method:** It checks each gate and then applies them in order.

**More detail:** A [quantum circuit](https://en.wikipedia.org/wiki/Quantum_circuit) is a list of gates in time order. The function first checks every gate. Only when all gates are valid does it apply them, one after the other, so a bad list never leaves a half-changed tableau. The result is the tableau of the whole circuit.

**How it fits:** It calls [apply_gate](#apply_gate) for each gate. To go the other way, from a tableau back to a circuit, use [synthesize](#synthesize).

**Sources:** definition; method `docs/methods/circuit.md#circuitapply_circuit`; complete.

## Conjugation and composition
### conjugate
**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.
**Inputs:** `t`, a tableau; `p`, a Pauli string with the same number of qubits; `out`, a Pauli string for the result with that same number. **Result:** `out` holds the changed string, with its exact phase. **It fails when:** `p` or `out` has a different number of qubits than `t` (size mismatch); `out` does not change. **Method:** It multiplies the rows of the tableau that match the letters of `p`.

**More detail:** In quantum computing, `C P C^dagger` is the [conjugation](https://en.wikipedia.org/wiki/Conjugation_(group_theory)) of the string `P` by the operation `C`. It tells you what the string becomes after the operation. For a Clifford operation the answer is again a Pauli string. The function writes `P` as a product of the single-qubit `X` and `Z` letters and multiplies the matching rows of the tableau. The phase is exact. The cost is at most `2n` row products.

**How it fits:** Build the tableau first with [apply_circuit](#apply_circuit) or [parse_tableau](#parse_tableau). [propagate_pauli](#propagate_pauli) gives the same answer from a gate list without a tableau, and [conjugate_inverse](#conjugate_inverse) goes backward.

**Sources:** derived; method `docs/methods/compose.md#conjugate`; complete.

### compose
**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.
**Inputs:** `first` and `second`, tableaux with the same number of qubits; `out`, a tableau for the result with that same number. **Result:** `out` holds the operation "first, then second". **It fails when:** `second` or `out` has a different number of qubits than `first` (size mismatch); `out` does not change. **Method:** It conjugates each row of `first` by `second`.

**More detail:** If `C` is the first operation and `D` runs second, the combined operation is `D C`. The function writes its tableau. Row `r` of the result is the string `conjugate(second, row r of first)`, so each row of `first` is carried through `second`. Order matters: `compose(a, b)` is not the same as `compose(b, a)` in general.

**How it fits:** It uses [conjugate](#conjugate) for each row. Instead of composing, you can also call [apply_circuit](#apply_circuit) again on the same tableau.

**Sources:** derived; method `docs/methods/compose.md#compose`; complete.

### inverse
**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.
**Inputs:** `t`, a tableau; `out`, a tableau for the result with the same number of qubits. **Result:** `out` holds the inverse operation. **It fails when:** `out` has a different number of qubits than `t` (size mismatch); `out` does not change. **Method:** It transposes the symplectic bit matrix and fixes the signs.

**More detail:** The inverse of a Clifford operation `C` is the operation that undoes it. The bits of a tableau form a [symplectic matrix](https://en.wikipedia.org/wiki/Symplectic_matrix) `M`, and the bits of the inverse are the matrix `Omega M^T Omega`, where `M^T` is the [transpose](https://en.wikipedia.org/wiki/Transpose) and `Omega` swaps the `x` half and the `z` half. The signs need a second pass, because each row of the inverse is built from a product of rows of `t`. The cost is about `n^2 words(n)`.

**How it fits:** [conjugate_inverse](#conjugate_inverse) pulls a Pauli string back without building the inverse tableau. [invert_circuit](#invert_circuit) inverts a gate list instead of a tableau.

**Sources:** derived; method `docs/methods/inverse.md#inverse`; complete.

## Synthesis and random operations
### synthesis_bound
**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the largest number of gates that `synthesize` can write, `(5 n^2 + 7 n) / 2`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`). **Method:** It checks `n` and evaluates the formula with whole numbers.

**More detail:** The synthesis method uses at most `5 (n - j)` gates in its step `j`, and at most `n` more at the end. The sum is `5 n (n + 1) / 2 + n = (5 n^2 + 7 n) / 2`. For 1 qubit this is 6 and for 2 qubits it is 17. The value is an upper limit. The real number of gates is often smaller.

**How it fits:** Call it before [synthesize](#synthesize) to size the `gates` list. [tableau_bits_len](#tableau_bits_len) sizes the `work` tableau.

**Sources:** derived; method `docs/methods/synthesis.md#synthesis_bound`; complete.

### synthesize
**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.
**Inputs:** `t`, the tableau to build; `work`, scratch storage for a tableau with the same number of qubits; `gates`, an output list of at least `synthesis_bound(n)` entries. **Result:** the number `m` of gates written to `gates[..m]`; applied in order to the identity they give `t`; `work` ends as the identity. **It fails when:** `work` has a different number of qubits than `t` (size mismatch), or `gates` is too short (buffer too small); nothing is written. **Method:** It clears the rows one qubit at a time with Hadamard, S, CX and swap gates, and it records each gate.

**More detail:** Synthesis turns a tableau back into a circuit. The method is [Gaussian elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) on the rows: for each qubit it uses Hadamard, S, CX and swap gates to make the row of `X_j` and the row of `Z_j` simple, and at the end it uses `X`, `Y` or `Z` gates to fix the signs. Each gate that it uses is applied to `work` and written down, and the list is turned around into time order. Applying the list to the identity gives back `t`. The list is not always the shortest one.

**How it fits:** Call [synthesis_bound](#synthesis_bound) first to size `gates`. [apply_circuit](#apply_circuit) is the reverse, and you can check the result with it.

**Sources:** derived; method `docs/methods/synthesis.md#synthesize`; complete.

### random_clifford
**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.
**Inputs:** `out`, a tableau of 1 to 16384 qubits that takes the result; `rng`, a function that gives a random 64-bit word each time that you call it. **Result:** `out` holds a random operation. **It fails when:** a row is still not allowed after 1000 draws (invalid input `rng`); then `out` is the identity. A good random source almost never does this. **Method:** It draws each row at random until it has the correct commutation with the rows before it.

**More detail:** A random Clifford operation is useful to test code on many different circuits. The function draws the rows one after the other with a symplectic version of the [Gram-Schmidt process](https://en.wikipedia.org/wiki/Gram%E2%80%93Schmidt_process). With a uniform source of 64-bit words, every Clifford operation (up to a global phase) is equally likely: 24 operations for 1 qubit and 11520 for 2 qubits. You give the random source `rng`, because the library has no generator of its own.

**How it fits:** Make the output with `Tableau::identity` first. Then use [synthesize](#synthesize) to turn the random tableau into gates, or [conjugate](#conjugate) to test it on strings. [random_pauli](#random_pauli) makes a random string.


The MATLAB and Octave package exposes `ricemath.pauli.apply_h`, `apply_s`, `apply_s_dag`,
`apply_x`, `apply_y`, `apply_z`, `apply_swap`, `support` and `tableau_row`.
The C state function `state_apply_circuit` uses the MATLAB name
`ricemath.pauli.apply_circuit(tableau, gates)`.
See the [MATLAB and Octave page](../matlab.md) for calls and examples.

**Sources:** algorithm; method `docs/methods/random.md#random_clifford`; not complete yet.

## Stabilizer states and measurement

**Languages that have these functions now:** Rust, Go (`go/state.go`, a native port), JavaScript and WebAssembly (`wasm/`, camelCase members such as `measureZ`), the Excel Office add-in (`excel/`, ids such as `MEASURE_Z`), the C library (`rm_pauli_` names), Python (ctypes backend), C#, Java and Fortran. Ada has no folder in this repository, so it has no port. COBOL (`cobol/`, called from `cobol/tests/state.cob`) and the Excel XLL (`excel-xll/`, ids such as `PAULI.MEASURE_Z`) have them too. The XLL functions make their own work memory, so they take no work range. The pyo3 module, Perl, MATLAB and Octave, and R do not have them on this page yet; each page will name the reason when its task is done.

These functions are in the module `ricemath_pauli::state` (not at the crate root). A state of `n` qubits is `n` destabilizer rows and `n` stabilizer rows with signs, in the storage of a tableau. The caller gives all memory. Outcome `false` is the eigenvalue +1; `true` is -1. A measurement is random (probability 1/2 for each outcome) or fixed (probability 1). The crate has no floating point, so there are no `_u`, `_propagate` or `_f32` versions.

### zero_state
**In plain words:** Makes the state of `n` qubits that are all `|0>`.
**Inputs:** `n`, 1 to 16384 qubits; `bits` and `signs`, caller storage of `tableau_bits_len(n)` and `tableau_signs_len(n)` words. **Result:** a `State` over that storage. **It fails when:** `n` is out of range or a storage length is wrong.
```rust
use ricemath_pauli::state::zero_state;
let (bits, signs) = (&mut [0u64; 4], &mut [0u64; 1]);
let s = zero_state(1, &mut bits[..], &mut signs[..]).unwrap();
assert_eq!(s.tableau().bits(), &[1, 0, 0, 1][..]);
```

**Sources:** definition; method `docs/methods/state.md#zero_state`; complete.

### state_work_len
**In plain words:** Tells how many words of work memory the measurement functions need (`4 words(n)`).
**Inputs:** `n`. **Result:** the length. **It fails when:** `n` is out of range.
```rust
use ricemath_pauli::state::state_work_len;
assert_eq!(state_work_len(65), Ok(8));
```

**Sources:** definition; method `docs/methods/state.md#state_work_len`; complete.

### apply_gate and apply_circuit (state)
**In plain words:** Run one gate, or a list of gates in time order, on a state.
**Inputs:** the state and a `Gate` or a slice of gates. **Result:** the state changes. **It fails when:** a qubit index is not less than `n`, or a two-qubit gate has equal qubits; then nothing changes.
```rust
use ricemath_pauli::{Gate, state::{apply_circuit, zero_state}};
let (bits, signs) = (&mut [0u64; 8], &mut [0u64; 1]);
let mut s = zero_state(2, &mut bits[..], &mut signs[..]).unwrap();
apply_circuit(&mut s, &[Gate::H(0), Gate::Cx(0, 1)]).unwrap(); // Bell state
```

### measure_z
**In plain words:** Measures one qubit in the Z basis. If the result is not certain, it is the bit that you give, and the state collapses to match.
**Inputs:** the state; `qubit`, 0 to `n-1`; `random_bit`; `work` of `state_work_len(n)` words. **Result:** `Measurement { outcome, random }`. **It fails when:** `qubit >= n` or `work` is too short.
```rust
use ricemath_pauli::state::{measure_z, zero_state};
let (bits, signs) = (&mut [0u64; 4], &mut [0u64; 1]);
let mut s = zero_state(1, &mut bits[..], &mut signs[..]).unwrap();
let m = measure_z(&mut s, 0, true, &mut [0u64; 4]).unwrap();
assert!(!m.outcome && !m.random);
```

**Sources:** algorithm; method `docs/methods/state.md#measure_z`; not complete yet.

### measure_pauli
**In plain words:** Measures any Hermitian Pauli string (phase +1 or -1).
**Inputs:** the state; `pauli` with `n` qubits; `random_bit`; `work`. **Result:** `Measurement`. **It fails when:** the string has another qubit count or phase `+i`/`-i`, or `work` is too short.
```rust
use ricemath_pauli::{Gate, Pauli, Phase, state::{apply_circuit, measure_pauli, zero_state}};
let (bits, signs) = (&mut [0u64; 8], &mut [0u64; 1]);
let mut s = zero_state(2, &mut bits[..], &mut signs[..]).unwrap();
apply_circuit(&mut s, &[Gate::H(0), Gate::Cx(0, 1)]).unwrap();
let xx = Pauli::new(2, Phase::ONE, &[0b11u64][..], &[0u64][..]).unwrap();
let m = measure_pauli(&mut s, &xx, false, &mut [0u64; 8]).unwrap();
assert!(!m.outcome && !m.random);
```

**Sources:** algorithm; method `docs/methods/state.md#measure_pauli`; not complete yet.

### expectation
**In plain words:** Gives the mean value of a Hermitian Pauli string on the state: -1, 0 or 1. The state does not change.
**Inputs:** the state, `pauli`, `work`. **Result:** `-1`, `0` or `1`. **It fails when:** as `measure_pauli`.
```rust
use ricemath_pauli::{Pauli, Phase, state::{expectation, zero_state}};
let (bits, signs) = (&mut [0u64; 4], &mut [0u64; 1]);
let s = zero_state(1, &mut bits[..], &mut signs[..]).unwrap();
let z = Pauli::new(1, Phase::MINUS_ONE, &[0u64][..], &[1u64][..]).unwrap();
assert_eq!(expectation(&s, &z, &mut [0u64; 4]), Ok(-1));
```

**Sources:** algorithm; method `docs/methods/state.md#expectation`; not complete yet.

### reset_z
**In plain words:** Sets a qubit to `|0>`: it measures Z and flips the qubit if the result was -1.
**Inputs:** as `measure_z`. **Result:** the measurement that was made. **It fails when:** as `measure_z`.
```rust
use ricemath_pauli::{Gate, state::{apply_gate, reset_z, zero_state}};
let (bits, signs) = (&mut [0u64; 4], &mut [0u64; 1]);
let mut s = zero_state(1, &mut bits[..], &mut signs[..]).unwrap();
apply_gate(&mut s, Gate::X(0)).unwrap();
let m = reset_z(&mut s, 0, false, &mut [0u64; 4]).unwrap();
assert!(m.outcome && !m.random);
```

**Sources:** algorithm; method `docs/methods/state.md#reset_z`; not complete yet.

### stabilizer_canonical_form and canonical_rows_len
**In plain words:** Writes the stabilizer rows in one fixed reduced form, so two equal states give equal output.
**Inputs:** the state; `rows` of `canonical_rows_len(n)` words; `signs` of `ceil(n/64)` words. **Result:** the rows and signs are written. **It fails when:** a length is wrong.
```rust
use ricemath_pauli::{Gate, state::{apply_circuit, stabilizer_canonical_form, zero_state}};
let (bits, signs) = (&mut [0u64; 8], &mut [0u64; 1]);
let mut s = zero_state(2, &mut bits[..], &mut signs[..]).unwrap();
apply_circuit(&mut s, &[Gate::H(0), Gate::Cx(0, 1)]).unwrap();
let (mut rows, mut sg) = ([0u64; 4], [0u64; 1]);
stabilizer_canonical_form(&s, &mut rows, &mut sg).unwrap();
assert_eq!(rows, [0b11, 0, 0, 0b11]); // XX, then ZZ
```

### states_equal
**In plain words:** Tells if two states of the same size are the same state.
**Inputs:** two states, `work`. **Result:** `true` or `false`. **It fails when:** the sizes differ or `work` is too short.
```rust
use ricemath_pauli::state::{states_equal, zero_state};
let (b1, s1, b2, s2) = (&mut [0u64; 4], &mut [0u64; 1], &mut [0u64; 4], &mut [0u64; 1]);
let a = zero_state(1, &mut b1[..], &mut s1[..]).unwrap();
let b = zero_state(1, &mut b2[..], &mut s2[..]).unwrap();
assert_eq!(states_equal(&a, &b, &mut [0u64; 4]), Ok(true));
```

**Sources:** algorithm; method `docs/methods/state.md#states_equal`; not complete yet.

## Additional operations and binding helpers

### pauli_to_z_bound
**In plain words:** Tells you the largest number of gates needed to turn a nonidentity Pauli string into one Z letter.

**More detail:** The circuit of [pauli_to_z_circuit](#pauli_to_z_circuit) uses at most 3 gates for each qubit that the string touches. So `3 n` gates are always enough. The value is for `n` from 1 to 16384. For 65 qubits it is 195.

**How it fits:** Call it before [pauli_to_z_circuit](#pauli_to_z_circuit) to size the gate list. [synthesis_bound](#synthesis_bound) does the same for [synthesize](#synthesize).

**Sources:** definition; method `docs/methods/synthesis.md#pauli_to_z_bound`; complete.

### conjugate_inverse
**In plain words:** Tells you how a Pauli string changes when you undo a Clifford operation.

**More detail:** This is `C^dagger P C`: the string that the operation `C` turns into `P`. It is the backward version of [conjugate](#conjugate). The function does this without building the inverse tableau. It needs scratch storage `work` of `2 * words(n)` words for a middle result.

**How it fits:** Use it instead of [inverse](#inverse) followed by [conjugate](#conjugate) when you have only one string to pull back.

**Sources:** derived; method `docs/methods/inverse.md#conjugate_inverse`; complete.

### invert_circuit
**In plain words:** Gives you the circuit that undoes a list of gates.

**More detail:** To undo a circuit, you undo each gate and run them in the opposite order. The inverse of `S` is `SDag`, and the inverse of `SDag` is `S`. Every other gate is its own inverse. For example, the list `H, S` becomes `SDag, H`. The output list must have exactly as many places as the input list.

**How it fits:** Apply the original and the inverted list with [apply_circuit](#apply_circuit) to get the identity. [cancel_inverse_pairs](#cancel_inverse_pairs) removes pairs that undo each other.

**Sources:** derived; method `docs/methods/circuit.md#invert_circuit`; complete.

### cancel_inverse_pairs
**In plain words:** Removes adjacent gates that undo each other. It can find more pairs after a removal.

**More detail:** Two gates that undo each other waste time. The function goes through the list. For each gate it finds the last kept gate that shares a qubit. It removes that gate when it is the inverse, and otherwise it keeps the new gate. Gates on other qubits do not block a pair, so `H(0), S(1), H(0)` becomes `S(1)`. The function returns the length of the kept front part, and the rest of the list has no defined content. It takes constant extra memory and time that grows with the square of the list length.

**How it fits:** Run it on a list from [invert_circuit](#invert_circuit) or from [synthesize](#synthesize) before you call [apply_circuit](#apply_circuit).

**Sources:** derived; method `docs/methods/circuit.md#cancel_inverse_pairs`; complete.

### propagate_pauli
**In plain words:** Follows a Pauli string forward through a circuit.

**More detail:** To follow an error through a circuit, you can conjugate it gate by gate. This function does that for the string `p`, from the first gate to the last, and the result is `C p C^dagger`. It does not need a tableau and takes time that grows with the number of gates. It checks all gates before it changes `p`. For example, `X` followed by an `H` gate becomes `Z`.

**How it fits:** [conjugate](#conjugate) gives the same answer from a tableau, which is better when you have many strings. [propagate_pauli_back](#propagate_pauli_back) goes the other way.

**Sources:** derived; method `docs/methods/circuit.md#propagate_pauli`; complete.

### propagate_pauli_back
**In plain words:** Follows a Pauli string backward through a circuit.

**More detail:** This is the backward version of [propagate_pauli](#propagate_pauli): the result is `C^dagger p C`. The function applies the inverse of each gate, from the last gate to the first. Use it to find which string at the start of a circuit gives your string at the end. The pair of calls with the same gate list gives back the first string.

**How it fits:** [conjugate_inverse](#conjugate_inverse) does the same with a tableau. [invert_circuit](#invert_circuit) builds the reversed gate list.

**Sources:** derived; method `docs/methods/circuit.md#propagate_pauli_back`; complete.

### pauli_to_z_circuit
**In plain words:** Builds gates that turn a nonidentity Pauli string into one positive Z letter.

**More detail:** This builds a circuit that turns a Pauli string into the single letter `Z`, with sign `+`, on its lowest support qubit. It turns every `X` into `Z` with an `H` gate. It turns every `Y` into `Z` with `SDag` and then `H`. It then uses `CX` gates to move all the `Z` letters onto the target qubit, and an `X` gate to fix a `-` sign. The string must have phase `+1` or `-1` and must not be the identity. The function returns the number of gates and the target qubit.

**How it fits:** Size the list with [pauli_to_z_bound](#pauli_to_z_bound). Check the result by applying the list to the string with [propagate_pauli](#propagate_pauli).

**Sources:** derived; method `docs/methods/synthesis.md#pauli_to_z_circuit`; complete.

### random_pauli
**In plain words:** Makes a random Pauli string with a real sign. Each string, including the identity, is equally likely.

**More detail:** A Pauli string with a real sign has `2 * 4^n` possible values. The function picks one of them with equal probability when your words are uniform. It reads `words(n)` words for `x`, `words(n)` words for `z` and then one word for the sign. The identity is one of the possible results.

**How it fits:** [random_pauli_nonidentity](#random_pauli_nonidentity) leaves out the identity. [random_clifford](#random_clifford) makes a random operation instead of a string.

**Sources:** definition; method `docs/methods/random.md#random_pauli`; complete.

### random_pauli_nonidentity
**In plain words:** Makes a random Pauli string with a real sign and at least one letter other than I.

**More detail:** This is the same idea as [random_pauli](#random_pauli), but a draw with only `I` letters is thrown away and drawn again. The result is one of the `2 * (4^n - 1)` strings that have at least one other letter, each equally likely. After 1000 failed draws the function stops with an error and leaves the identity.

**How it fits:** Use it to get a random error that does something. [weight](#weight) of the result is at least 1.

**Sources:** derived; method `docs/methods/random.md#random_pauli_nonidentity`; complete.

### error_kind
**In plain words:** Gives the error category number from an encoded C status code.

**More detail:** The C library returns one integer status code. The lowest 8 bits hold the kind of error. This function gives you `code & 255`. The value 0 means no error. Other values are 1 invalid input, 2 size mismatch, 3 not symplectic, 4 parse, 5 buffer too small, 6 null pointer, 7 panic, and 8 unknown error.

**How it fits:** [error_kind_name](#error_kind_name) turns the same number into text. Call it on the code that any other C function returns.

### error_kind_name
**In plain words:** Gives the error category as text from an encoded C status code.

**More detail:** The text is one of `ok`, `invalid_input`, `size_mismatch`, `not_symplectic`, `parse`, `buffer_too_small`, `null_pointer`, `panic` and `unknown_error`, and `unknown` for any other kind. The text is static: do not free it. It ends with a 0 byte, as C strings do.

**How it fits:** It names the number that [error_kind](#error_kind) gives. Use it in messages and logs.

### version
**In plain words:** Gives the version of the C library that the gateway uses.

**More detail:** The text is the version number of the library, in the form `major.minor.patch`. It is static, ends with a 0 byte and must not be freed. Use it to check which build you have loaded. In the Windows XLL, call `PAULI.VERSION()` with no arguments to get this text.

**How it fits:** It needs no other function. The C names of the other functions in this page start with `rm_pauli_`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
