"""Write README.md from docs/pages/functions.md and the data below. Worker tool; run from the repository root."""
import re, sys
sys.path.insert(0, "tools")
import check_pages as cp
BASE = cp.BASE
fm = open("docs/pages/functions.md", encoding="utf-8").read()
plain, method = {}, {}
for part in re.split(r"^### ", fm, flags=re.M)[1:]:
    lines = part.split("\n")
    name = lines[0].strip()
    plain[name] = next(l[len("**In plain words:**"):].strip() for l in lines if l.startswith("**In plain words:**"))
    method[name] = re.search(r"\*\*Method:\*\* (.*?)$", part, re.M).group(1).strip()

TAB = ("t", "`&mut Tableau<S>`", "none", "The tableau to change.", "1 to 16384 qubits.")
TABR = ("t", "`&Tableau<A>`", "none", "The tableau to read.", "1 to 16384 qubits.")
Q = ("q", "`usize`", "qubit index", "The qubit to change.", "0 to `n - 1`.")
PA = lambda nm, ty="`&Pauli<A>`": (nm, ty, "none", "A Pauli string.", "Same qubit count as the other strings.")
E_Q = [("`InvalidInput`", "`q` is not below the qubit count.", "Use a qubit index from 0 to `n - 1`. The tableau does not change.")]
E_Q2 = [("`InvalidInput`", "A qubit index is too large, or the two indices are equal.", "Use two different indices from 0 to `n - 1`. The tableau does not change.")]
E_SIZE = lambda who: [("`SizeMismatch`", f"{who} has another qubit count.", "Make all values use the same qubit count.")]
TXT = "let mut s = String::new();\nwrite_tableau(&t, &mut s)?;\nprintln!(\"{s}\");"
TI1 = "let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;"
TI2 = "let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;"


def ex(uses, body):
    return "use ricemath_pauli::{" + uses + "};\n" + body


def gate1(f):
    return dict(sig=f"pub fn {f}<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>",
                inputs=[TAB, Q], result="`()`. The tableau in `t` holds the result.", errors=E_Q,
                ex=ex(f"Tableau, write_tableau, {f}", f"{TI1}\n{f}(&mut t, 0)?;\n{TXT}"))


def gate2(f, a, b):
    return dict(sig=f"pub fn {f}<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, {a}: usize, {b}: usize) -> Result<(), Error>",
                inputs=[TAB, (a, "`usize`", "qubit index", "The first qubit.", "0 to `n - 1`."),
                        (b, "`usize`", "qubit index", "The second qubit.", "0 to `n - 1`. Not equal to the first.")],
                result="`()`. The tableau in `t` holds the result.", errors=E_Q2,
                ex=ex(f"Tableau, write_tableau, {f}", f"{TI2}\n{f}(&mut t, 0, 1)?;\n{TXT}"))


PX = "let mut x = [0u64; 1];\nlet mut z = [0u64; 1];\nlet p = parse_pauli(\"{}\", &mut x, &mut z)?;\n"


def two_p(s1, s2):
    return ("let mut xa = [0u64; 1];\nlet mut za = [0u64; 1];\nlet mut xb = [0u64; 1];\nlet mut zb = [0u64; 1];\n"
            f"let a = parse_pauli(\"{s1}\", &mut xa, &mut za)?;\nlet b = parse_pauli(\"{s2}\", &mut xb, &mut zb)?;\n")


WS = "let mut s = String::new();\nwrite_pauli(&{}, &mut s)?;\nprintln!(\"{{s}}\");"
F = {}
F["words"] = dict(sig="pub const fn words(n: usize) -> usize",
                  inputs=[("n", "`usize`", "bits or qubits", "A bit count.", "Any `usize`.")],
                  result="`usize`, in `u64` words. It is `n` divided by 64, rounded up.", errors=[],
                  ex="use ricemath_pauli::words;\nprintln!(\"{}\", words(100));")
F["tableau_bits_len"] = dict(sig="pub fn tableau_bits_len(n: usize) -> Result<usize, Error>",
                             inputs=[("n", "`usize`", "qubits", "The qubit count.", "1 to 16384.")],
                             result="`usize`, in `u64` words: `4 * n * words(n)`.",
                             errors=[("`InvalidInput`", "`n` is 0 or more than 16384.", "Use 1 to 16384 qubits.")],
                             ex="use ricemath_pauli::tableau_bits_len;\nprintln!(\"{}\", tableau_bits_len(3)?);")
F["tableau_signs_len"] = dict(sig="pub fn tableau_signs_len(n: usize) -> Result<usize, Error>",
                              inputs=[("n", "`usize`", "qubits", "The qubit count.", "1 to 16384.")],
                              result="`usize`, in `u64` words: `words(2 * n)`.",
                              errors=[("`InvalidInput`", "`n` is 0 or more than 16384.", "Use 1 to 16384 qubits.")],
                              ex="use ricemath_pauli::tableau_signs_len;\nprintln!(\"{}\", tableau_signs_len(3)?);")
F["is_symplectic"] = dict(sig="pub fn is_symplectic(n: usize, bits: &[u64]) -> Result<bool, Error>",
                          inputs=[("n", "`usize`", "qubits", "The qubit count.", "1 to 16384."),
                                  ("bits", "`&[u64]`", "`u64` words", "The row bits of a tableau.", "Exactly `tableau_bits_len(n)` words. No bit set at or above `n`.")],
                          result="`bool`. `true` when the rows obey the symplectic rule. `false` when they do not.",
                          errors=[("`InvalidInput`", "`n` is out of range, or a bit at or above `n` is set.", "Use 1 to 16384 qubits and clear the unused bits."),
                                  ("`SizeMismatch`", "`bits` has the wrong length.", "Give exactly `tableau_bits_len(n)` words.")],
                          ex="use ricemath_pauli::{Tableau, is_symplectic};\nlet t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;\nprintln!(\"{}\", is_symplectic(2, t.bits())?);")
F["Pauli::new"] = dict(sig="pub fn new(n: usize, phase: Phase, x: S, z: S) -> Result<Pauli<S>, Error>\nwhere\n    S: AsRef<[u64]>",
                       inputs=[("n", "`usize`", "qubits", "The qubit count.", "1 to 16384."),
                               ("phase", "`Phase`", "none", "The phase `i^k`.", "`Phase::ONE`, `Phase::I`, `Phase::MINUS_ONE` or `Phase::MINUS_I`."),
                               ("x", "`S`", "`u64` words", "The x bits. Qubit 0 is the lowest bit.", "Exactly `words(n)` words. No bit set at or above `n`."),
                               ("z", "`S`", "`u64` words", "The z bits. A `Y` sets both the x bit and the z bit.", "Exactly `words(n)` words. No bit set at or above `n`.")],
                       result="A `Pauli<S>` that uses your storage. Read it with `n()`, `phase()`, `x()` and `z()`. `letter(q)` gives a `Letter` (`I`, `X`, `Y` or `Z`).\n  `Phase` holds `k` modulo 4. Its constants are `ONE`, `I`, `MINUS_ONE` and `MINUS_I`.",
                       errors=[("`InvalidInput`", "`n` is out of range, or a bit at or above `n` is set.", "Use 1 to 16384 qubits and clear the unused bits."),
                               ("`SizeMismatch`", "`x` or `z` has the wrong length.", "Give exactly `words(n)` words to each.")],
                       ex="use ricemath_pauli::{Pauli, Phase, write_pauli};\nlet p = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;\n" + WS.format("p"))
F["Pauli::identity"] = dict(sig="pub fn identity(n: usize, x: S, z: S) -> Result<Pauli<S>, Error>\nwhere\n    S: AsRef<[u64]> + AsMut<[u64]>",
                            inputs=[("n", "`usize`", "qubits", "The qubit count.", "1 to 16384."),
                                    ("x", "`S`", "`u64` words", "Storage for the x bits. The call clears it.", "Exactly `words(n)` words."),
                                    ("z", "`S`", "`u64` words", "Storage for the z bits. The call clears it.", "Exactly `words(n)` words.")],
                            result="A `Pauli<S>` with phase `+1` and letter `I` on each qubit.",
                            errors=[("`InvalidInput`", "`n` is out of range.", "Use 1 to 16384 qubits."),
                                    ("`SizeMismatch`", "`x` or `z` has the wrong length.", "Give exactly `words(n)` words to each.")],
                            ex="use ricemath_pauli::{Pauli, write_pauli};\nlet p = Pauli::identity(4, [7u64], [7u64])?;\n" + WS.format("p"))
F["weight"] = dict(sig="pub fn weight<S: AsRef<[u64]>>(p: &Pauli<S>) -> usize",
                   inputs=[("p", "`&Pauli<S>`", "none", "A Pauli string.", "None.")],
                   result="`usize`, in qubits. It counts the letters that are not `I`.", errors=[],
                   ex="use ricemath_pauli::{parse_pauli, weight};\n" + PX.format("-XIZY") + "println!(\"{}\", weight(&p));")
F["support"] = dict(sig="pub fn support<S: AsRef<[u64]>>(p: &Pauli<S>) -> Support<'_>",
                    inputs=[("p", "`&Pauli<S>`", "none", "A Pauli string.", "None.")],
                    result="`Support`, an iterator. It gives the qubit indices (`usize`) of the letters that are not `I`, from low to high.", errors=[],
                    ex="use ricemath_pauli::{parse_pauli, support};\n" + PX.format("-XIZY") + "let list: Vec<usize> = support(&p).collect();\nprintln!(\"{list:?}\");")
F["product"] = dict(sig="pub fn product<A, B, S>(a: &Pauli<A>, b: &Pauli<B>, out: &mut Pauli<S>) -> Result<(), Error>",
                    inputs=[PA("a"), PA("b", "`&Pauli<B>`"), ("out", "`&mut Pauli<S>`", "none", "Where the result goes.", "Same qubit count as `a`.")],
                    result="`()`. `out` holds `a` times `b`, with the exact phase.", errors=E_SIZE("`b` or `out`"),
                    ex="use ricemath_pauli::{Pauli, parse_pauli, product, write_pauli};\n" + two_p("+XYZ", "+ZZI") + "let mut out = Pauli::identity(3, [0u64; 1], [0u64; 1])?;\nproduct(&a, &b, &mut out)?;\n" + WS.format("out"))
F["commutes"] = dict(sig="pub fn commutes<A, B>(a: &Pauli<A>, b: &Pauli<B>) -> Result<bool, Error>",
                     inputs=[PA("a"), PA("b", "`&Pauli<B>`")],
                     result="`bool`. `true` when the strings commute. `false` when they anticommute.", errors=E_SIZE("`b`"),
                     ex="use ricemath_pauli::{commutes, parse_pauli};\n" + two_p("+XX", "+ZZ") + "println!(\"{}\", commutes(&a, &b)?);")
F["symplectic_inner_product"] = dict(sig="pub fn symplectic_inner_product<A, B>(a: &Pauli<A>, b: &Pauli<B>) -> Result<u8, Error>",
                                     inputs=[PA("a"), PA("b", "`&Pauli<B>`")],
                                     result="`u8`, in bits. It is 0 when the strings commute and 1 when they anticommute.", errors=E_SIZE("`b`"),
                                     ex="use ricemath_pauli::{parse_pauli, symplectic_inner_product};\n" + two_p("+XI", "+ZI") + "println!(\"{}\", symplectic_inner_product(&a, &b)?);")
F["parse_pauli"] = dict(sig="pub fn parse_pauli<'a>(s: &str, x: &'a mut [u64], z: &'a mut [u64]) -> Result<Pauli<&'a mut [u64]>, Error>",
                        inputs=[("s", "`&str`", "text", "The Pauli string as text.", "An optional sign (`+`, `-`, `+i`, `-i` or `i`), then 1 to 16384 upper case letters `I`, `X`, `Y`, `Z`. No spaces."),
                                ("x", "`&mut [u64]`", "`u64` words", "Storage for the x bits.", "At least `words(n)` words, with `n` the letter count."),
                                ("z", "`&mut [u64]`", "`u64` words", "Storage for the z bits.", "At least `words(n)` words.")],
                        result="A `Pauli<&mut [u64]>` in your storage. The first letter is qubit 0.",
                        errors=[("`Parse`", "The text has a bad byte or no letter. `position` is a byte offset.", "Correct the text at that byte."),
                                ("`InvalidInput`", "The text has more than 16384 letters.", "Use at most 16384 letters."),
                                ("`BufferTooSmall`", "`x` or `z` is too short.", "Give at least `words(n)` words to each. Nothing is written.")],
                        ex="use ricemath_pauli::{parse_pauli, write_pauli};\n" + PX.format("+iXYZI") + "let mut s = String::new();\nwrite_pauli(&p, &mut s)?;\nprintln!(\"{s} {:?}\", p.phase());")
F["write_pauli"] = dict(sig="pub fn write_pauli<S: AsRef<[u64]>, W: core::fmt::Write>(p: &Pauli<S>, w: &mut W) -> core::fmt::Result",
                        inputs=[("p", "`&Pauli<S>`", "none", "The Pauli string to write.", "None."), ("w", "`&mut W`", "none", "A text sink that implements `core::fmt::Write`.", "None.")],
                        result="`core::fmt::Result`. The sink gets the sign (`+`, `+i`, `-` or `-i`) and one letter for each qubit, qubit 0 first.",
                        errors=[("`core::fmt::Error`", "The sink cannot take the next character. This is not a crate `Error`.", "Give the sink more room, or use another sink.")],
                        ex="use ricemath_pauli::{Pauli, Phase, write_pauli};\nlet p = Pauli::new(2, Phase::MINUS_I, [0b01u64], [0b10u64])?;\n" + WS.format("p"))
F["parse_tableau"] = dict(sig="pub fn parse_tableau<'a>(s: &str, bits: &'a mut [u64], signs: &'a mut [u64]) -> Result<Tableau<&'a mut [u64]>, Error>",
                          inputs=[("s", "`&str`", "text", "`2n` rows with commas between them.", "Each row is a sign and `n` letters. At most 16384 qubits."),
                                  ("bits", "`&mut [u64]`", "`u64` words", "Storage for the row bits.", "At least `tableau_bits_len(n)` words."),
                                  ("signs", "`&mut [u64]`", "`u64` words", "Storage for the row signs.", "At least `tableau_signs_len(n)` words.")],
                          result="A `Tableau<&mut [u64]>` in your storage. Rows `0` to `n - 1` are the images of the X generators. Rows `n` to `2n - 1` are the images of the Z generators. Read it with `n()`, `bits()`, `signs()` and `row(r)`.",
                          errors=[("`Parse`", "The text is bad. `position` is a byte offset.", "Correct the text at that byte."),
                                  ("`InvalidInput`", "`n` is above 16384.", "Use at most 16384 qubits."),
                                  ("`BufferTooSmall`", "A buffer is too short.", "Give the lengths that the two `*_len` functions return."),
                                  ("`NotSymplectic`", "The rows are not a symplectic basis. The buffers are already written.", "Correct the rows.")],
                          ex="use ricemath_pauli::{parse_tableau, write_tableau};\nlet mut bits = [0u64; 4];\nlet mut signs = [0u64; 1];\nlet t = parse_tableau(\"+Z,+X\", &mut bits, &mut signs)?;\nlet mut s = String::new();\nwrite_tableau(&t, &mut s)?;\nprintln!(\"{} {s}\", t.n());")
F["write_tableau"] = dict(sig="pub fn write_tableau<S: AsRef<[u64]>, W: core::fmt::Write>(t: &Tableau<S>, w: &mut W) -> core::fmt::Result",
                          inputs=[("t", "`&Tableau<S>`", "none", "The tableau to write.", "None."), ("w", "`&mut W`", "none", "A text sink that implements `core::fmt::Write`.", "None.")],
                          result="`core::fmt::Result`. The sink gets the `2n` rows, separated by commas. Each row is a sign and one letter for each qubit.",
                          errors=[("`core::fmt::Error`", "The sink cannot take the next character. This is not a crate `Error`.", "Give the sink more room, or use another sink.")],
                          ex="use ricemath_pauli::{Tableau, write_tableau};\n" + TI2.replace("let mut", "let") + "\n" + TXT)
for f in ["apply_h", "apply_s", "apply_s_dag", "apply_x", "apply_y", "apply_z"]:
    F[f] = gate1(f)
F["apply_cx"] = gate2("apply_cx", "control", "target")
F["apply_cz"] = gate2("apply_cz", "a", "b")
F["apply_swap"] = gate2("apply_swap", "a", "b")
F["apply_gate"] = dict(sig="pub fn apply_gate<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, gate: Gate) -> Result<(), Error>",
                       inputs=[TAB, ("gate", "`Gate`", "none", "One gate.", "Qubit indices from 0 to `n - 1`.")],
                       result="`()`. The tableau in `t` holds the result.\n  `Gate` is an enum: `H(q)`, `S(q)`, `SDag(q)`, `X(q)`, `Y(q)`, `Z(q)`, `Cx(control, target)`, `Cz(a, b)` and `Swap(a, b)`. Each field is a `usize` qubit index.",
                       errors=[("`InvalidInput`", "A qubit index is too large, or the two indices of a two-qubit gate are equal.", "Use valid indices. The tableau does not change.")],
                       ex="use ricemath_pauli::{Gate, Tableau, apply_gate, write_tableau};\n" + TI2 + "\napply_gate(&mut t, Gate::Cx(0, 1))?;\n" + TXT)
F["apply_circuit"] = dict(sig="pub fn apply_circuit<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, gates: &[Gate]) -> Result<(), Error>",
                          inputs=[TAB, ("gates", "`&[Gate]`", "gates", "The gates, in time order.", "Qubit indices from 0 to `n - 1`.")],
                          result="`()`. The tableau in `t` holds the result of all gates.",
                          errors=[("`InvalidInput`", "Some gate has a bad index, or equal indices.", "Correct the list. The call checks all gates first, so the tableau does not change.")],
                          ex="use ricemath_pauli::{Gate, Tableau, apply_circuit, write_tableau};\n" + TI2 + "\napply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)])?;\n" + TXT)
BUILD = TI2 + "\napply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)])?;\n"
F["conjugate"] = dict(sig="pub fn conjugate<A, B, S>(t: &Tableau<A>, p: &Pauli<B>, out: &mut Pauli<S>) -> Result<(), Error>",
                      inputs=[TABR, ("p", "`&Pauli<B>`", "none", "The Pauli string to change.", "Same qubit count as `t`."), ("out", "`&mut Pauli<S>`", "none", "Where the result goes.", "Same qubit count as `t`.")],
                      result="`()`. `out` holds `C p C^dagger`, with the exact phase.", errors=E_SIZE("`p` or `out`"),
                      ex="use ricemath_pauli::{Gate, Pauli, Tableau, apply_circuit, conjugate, parse_pauli, write_pauli};\n" + BUILD + "let mut xp = [0u64; 1];\nlet mut zp = [0u64; 1];\nlet p = parse_pauli(\"+XI\", &mut xp, &mut zp)?;\nlet mut out = Pauli::identity(2, [0u64; 1], [0u64; 1])?;\nconjugate(&t, &p, &mut out)?;\n" + WS.format("out"))
F["compose"] = dict(sig="pub fn compose<A, B, S>(first: &Tableau<A>, second: &Tableau<B>, out: &mut Tableau<S>) -> Result<(), Error>",
                    inputs=[("first", "`&Tableau<A>`", "none", "The operation that runs first.", "1 to 16384 qubits."), ("second", "`&Tableau<B>`", "none", "The operation that runs second.", "Same qubit count as `first`."), ("out", "`&mut Tableau<S>`", "none", "Where the result goes.", "Same qubit count as `first`.")],
                    result="`()`. `out` holds the operation \"first, then second\".", errors=E_SIZE("`second` or `out`"),
                    ex="use ricemath_pauli::{Tableau, apply_h, apply_s, compose, write_tableau};\nlet mut first = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;\napply_h(&mut first, 0)?;\nlet mut second = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;\napply_s(&mut second, 0)?;\nlet mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;\ncompose(&first, &second, &mut t)?;\n" + TXT)
F["inverse"] = dict(sig="pub fn inverse<A: AsRef<[u64]>, S: AsRef<[u64]> + AsMut<[u64]>>(t: &Tableau<A>, out: &mut Tableau<S>) -> Result<(), Error>",
                    inputs=[TABR, ("out", "`&mut Tableau<S>`", "none", "Where the result goes.", "Same qubit count as `t`.")],
                    result="`()`. `out` holds the inverse operation, up to a global phase.", errors=E_SIZE("`out`"),
                    ex="use ricemath_pauli::{Tableau, apply_s, inverse, write_tableau};\nlet mut s_gate = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;\napply_s(&mut s_gate, 0)?;\nlet mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;\ninverse(&s_gate, &mut t)?;\n" + TXT)
F["synthesis_bound"] = dict(sig="pub fn synthesis_bound(n: usize) -> Result<usize, Error>",
                            inputs=[("n", "`usize`", "qubits", "The qubit count.", "1 to 16384.")],
                            result="`usize`, in gates: `(5 n^2 + 7 n) / 2`.",
                            errors=[("`InvalidInput`", "`n` is 0 or more than 16384.", "Use 1 to 16384 qubits.")],
                            ex="use ricemath_pauli::synthesis_bound;\nprintln!(\"{}\", synthesis_bound(2)?);")
F["synthesize"] = dict(sig="pub fn synthesize<A: AsRef<[u64]>, S: AsRef<[u64]> + AsMut<[u64]>>(t: &Tableau<A>, work: &mut Tableau<S>, gates: &mut [Gate]) -> Result<usize, Error>",
                       inputs=[TABR, ("work", "`&mut Tableau<S>`", "none", "Scratch tableau. It ends as the identity.", "Same qubit count as `t`."), ("gates", "`&mut [Gate]`", "gates", "Output list.", "At least `synthesis_bound(n)` entries.")],
                       result="`usize`, in gates. It is the number `m` of gates in `gates[..m]`. Applied in order to the identity, they give `t`.",
                       errors=[("`SizeMismatch`", "`work` has another qubit count than `t`.", "Make `work` use the same qubit count."), ("`BufferTooSmall`", "`gates` has fewer than `synthesis_bound(n)` entries. Nothing is written.", "Make `gates` longer.")],
                       ex="use ricemath_pauli::{Gate, Tableau, apply_circuit, synthesize};\n" + BUILD + "let mut work = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;\nlet mut gates = [Gate::H(0); 17];\nlet m = synthesize(&t, &mut work, &mut gates)?;\nprintln!(\"{m} {:?}\", &gates[..m]);")
F["random_clifford"] = dict(sig="pub fn random_clifford<S, R>(out: &mut Tableau<S>, rng: &mut R) -> Result<(), Error>\nwhere\n    S: AsRef<[u64]> + AsMut<[u64]>,\n    R: FnMut() -> u64",
                            inputs=[("out", "`&mut Tableau<S>`", "none", "Takes the result.", "1 to 16384 qubits."), ("rng", "`&mut R`", "`u64` words", "A function that gives one random word each call.", "Independent, uniform words give a uniform result.")],
                            result="`()`. `out` holds a random Clifford operation. Each operation is equally likely.",
                            errors=[("`InvalidInput`", "One row is still not allowed after 1000 draws. `out` is then the identity.", "Use a better random source.")],
                            ex="use ricemath_pauli::{Tableau, is_symplectic, random_clifford, write_tableau};\nlet mut state = 0x9E37_79B9_7F4A_7C15u64;\nlet mut rng = move || {\n    state ^= state << 13;\n    state ^= state >> 7;\n    state ^= state << 17;\n    state\n};\n" + TI2 + "\nrandom_clifford(&mut t, &mut rng)?;\nprintln!(\"{}\", is_symplectic(2, t.bits())?);\n" + TXT)

ORDER = ["words", "tableau_bits_len", "tableau_signs_len", "is_symplectic", "Pauli::new", "Pauli::identity", "weight", "support", "product", "commutes", "symplectic_inner_product", "parse_pauli", "write_pauli", "parse_tableau", "write_tableau", "apply_h", "apply_s", "apply_s_dag", "apply_x", "apply_y", "apply_z", "apply_cx", "apply_cz", "apply_swap", "apply_gate", "apply_circuit", "conjugate", "compose", "inverse", "synthesis_bound", "synthesize", "random_clifford"]
assert set(ORDER) == set(F) == set(plain), set(plain) ^ set(ORDER)


def anchor(n):
    return "#" + re.sub(r"[^a-z0-9_-]", "", n.lower())


def fix_use(code):
    def sort(m):
        items = sorted((i.strip() for i in m.group(1).split(",")), key=lambda i: (i[0].islower(), i))
        one = "use ricemath_pauli::{" + ", ".join(items) + "};"
        if len(one) <= 100:
            return one
        lines, cur = [], "   "
        for i in items:
            if len(cur) + len(i) + 2 > 100:
                lines.append(cur)
                cur = "   "
            cur += " " + i + ","
        lines.append(cur)
        return "use ricemath_pauli::{\n" + "\n".join(lines) + "\n};"
    return re.sub(r"use ricemath_pauli::\{([^}]*)\};", sort, code, count=1)


def section(n):
    d = F[n]
    d["ex"] = fix_use(d["ex"])
    o = [f"### `{n}`\n", f"- **In plain words:** {plain[n]}", "- **Call:**\n", "```rust", d["sig"], "```\n",
         "- **Inputs:**\n", "| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    o += ["| `%s` | %s | %s | %s | %s |" % r for r in d["inputs"]]
    o += ["", f"- **Result:** {d['result']}", "- **Errors:**" + ("" if d["errors"] else " none. This function never fails.")]
    if d["errors"]:
        o += ["", "| Error | Cause | What to correct |", "|---|---|---|"] + ["| %s | %s | %s |" % e for e in d["errors"]]
    o += ["", "- **Example:**\n", "```rust", d["ex"].rstrip("\n"), "```\n", "```text", "PENDING", "```\n", f"- **Method:** {method[n]}\n"]
    return "\n".join(o)


sects = "\n".join(section(n) for n in ORDER)
idx = ["| Function | What it does |", "|---|---|"] + ["| [`%s`](%s) | %s |" % (n, anchor(n), plain[n].split(". ")[0].rstrip(".") + ".") for n in ORDER]
GUIDES = [("Multiply Pauli strings and test commutation", "multiply-pauli-strings"), ("Parse and write Pauli strings and Clifford tableaux", "parse-pauli-strings-and-clifford-tableaux"), ("Apply Clifford gates and circuits", "apply-clifford-gates-and-circuits"), ("Conjugate Pauli strings and compose Clifford tableaux", "conjugate-pauli-strings-and-compose-clifford-tableaux"), ("Synthesize Clifford circuits", "synthesize-clifford-circuits"), ("Sample uniform random Clifford tableaux", "sample-uniform-random-clifford-tableaux")]
guides = "\n".join(f"- [{t}]({BASE}docs/guide/{s}.md)" for t, s in GUIDES)
desc = re.search(r"## In plain words\n\n(.*?)\n\n## Words to know", fm, re.S).group(1)
wtk = re.search(r"## Words to know\n\n(.*?)\n\nIn every function", fm, re.S).group(1)
IDX = "\n".join(idx)
README = f"""# ricemath-pauli

{cp.LANGUAGES_LINE}

{desc}

This crate is the Rust version of the library.
It uses the binary symplectic representation, Clifford elimination and symplectic Gram-Schmidt sampling.

- `no_std` without default features.
- No allocation: you supply all storage.
- No unsafe code.
- No dependencies.
- No `f32` or `f64` API: results use bits and integers, with exact phases and no tolerance.

Words to know:

{wtk}

## Install

Run this command in your project:

```sh
cargo add ricemath-pauli
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-pauli = "0.1"
```

- Releases: 0.1.0 and 0.1.1, both on crates.io, both from 2026-12-08.
- Rust version: 1.85 or later (edition 2024).
- Platforms: the code uses only bits and integers, so it does not depend on the machine. The release check is set up for Linux (x86_64 and aarch64), macOS (arm64), Windows (x86_64), and two other processor types (s390x and riscv64) under emulation. See the [platform notes]({BASE}docs/platforms.md).
- For `no_std`, set `default-features = false` on the dependency.
- Import the names that you need. Example: `use ricemath_pauli::{{Pauli, Phase, commutes, product}};`

For other languages, use the Languages line at the top of this page.

## Quick start

This program multiplies `XYZ` by `ZZI` and prints the result. Qubit 0 is the first letter and the lowest bit.

```rust
use ricemath_pauli::{{Pauli, parse_pauli, product, write_pauli}};

fn main() -> Result<(), ricemath_pauli::Error> {{
    let mut xa = [0u64; 1];
    let mut za = [0u64; 1];
    let mut xb = [0u64; 1];
    let mut zb = [0u64; 1];
    let a = parse_pauli("+XYZ", &mut xa, &mut za)?;
    let b = parse_pauli("+ZZI", &mut xb, &mut zb)?;
    let mut out = Pauli::identity(3, [0u64; 1], [0u64; 1])?;
    product(&a, &b, &mut out)?;
    let mut text = String::new();
    write_pauli(&out, &mut text).ok();
    println!("{{text}}");
    Ok(())
}}
```

```text
PENDING
```

This program asks for the product of two strings with different qubit counts. It shows the error.

```rust
use ricemath_pauli::{{Pauli, parse_pauli, product}};

fn main() {{
    let mut xa = [0u64; 1];
    let mut za = [0u64; 1];
    let mut xb = [0u64; 1];
    let mut zb = [0u64; 1];
    let a = parse_pauli("+XYZ", &mut xa, &mut za).unwrap();
    let b = parse_pauli("+ZZ", &mut xb, &mut zb).unwrap();
    let mut out = Pauli::identity(3, [0u64; 1], [0u64; 1]).unwrap();
    if let Err(error) = product(&a, &b, &mut out) {{
        println!("error: {{error}}");
    }}
}}
```

```text
PENDING
```

## Functions

These guides show how to do common tasks:

{guides}

Algebraic results have no unit. Sizes count qubits, gates, bits or `u64` words. Text positions count bytes.
For a function that changes storage, `()` means success. The result is then in your storage.
A qubit count `n` is from 1 to 16384 unless a line says more. Qubit 0 is the lowest bit.
`Result<T>` means `Result<T, Error>`. The index links to one section for each function.
The section of the first function that uses a type describes that type.
The `single` module has the square-root X and Y gates and their adjoints. The crate root does not export them as free functions.

{IDX}

{sects}
## Errors

`Error` is non-exhaustive. It implements `Display` and `core::error::Error`. It has these variants:

| Error | Fields | When it occurs |
|---|---|---|
| `InvalidInput` | `name`, `reason` | Invalid qubit count or index, equal indices for a two-qubit gate, or set padding bits in a constructor or in the symplectic check. `random_clifford` also rejects a source after 1000 failed draws for one row and resets the output to identity. |
| `SizeMismatch` | `name`, `expected`, `found` | A constructor or `is_symplectic` gets storage of the wrong length. Two values have different qubit counts. Synthesis work has another qubit count. |
| `NotSymplectic` | none | `Tableau::new` or `parse_tableau` gets rows that are not a symplectic basis. `is_symplectic` returns `Ok(false)` for such rows. |
| `Parse` | `position`, `reason` | `parse_pauli` or `parse_tableau` gets invalid text. `position` is a byte offset. |
| `BufferTooSmall` | `needed`, `found` | A parse buffer is too short, or synthesis has fewer than `synthesis_bound(n)` gate slots. |

- Text parsers check syntax, qubit count and buffer lengths, in that order.
- `parse_tableau` then checks the symplectic rule. If that check fails, the buffers are already written.
- Writers return the `core::fmt::Error` of the sink, not the `Error` of the crate.
- Gate and circuit functions check their inputs before they change the tableau.

## Number types

- The crate has no `f32` and no `f64`. No result is a floating-point number, so there is no rounding and no tolerance.
- Counts and indices are `usize`. Storage is `u64` words. Bit results are `u8` or `bool`.
- Pauli strings and tableaux hold 1 to `MAX_QUBITS = 16384` qubits.
- A Pauli uses exactly `words(n)` words in each of x and z. Clear the unused bits.
- The phase is `i^k`, with k modulo 4. The bits `(x, z) = (1, 1)` mean Y = `i X Z`.
- A tableau stores the images of the X generators first, then the Z generators. The sign bits are separate.
- `Tableau::new` and `Tableau::identity` make a tableau. `Tableau::row` gives the image of one generator.
- The crate root also exports `Letter`, `Phase`, `Support`, `Gate`, `Error`, `MAX_QUBITS` and `VERSION`.
- You supply storage, text sinks, and for random sampling the independent uniform `u64` words.

## Accuracy

The results are exact, so there is no numerical error. The largest error is 0.
The [validation report]({BASE}docs/validation-report.json) lists the checks for each function.

- Each result was compared with an independent calculation: dense numpy matrices (up to 4 qubits), exact sympy values, and a separate bit-level model.
- The comparisons use exact equality, with no tolerance.
- `product` has 666 reference cases and 3 error cases. `is_symplectic` has 12256 cases. Synthesis has 12112 cases.
- Larger sizes use the bit-level model. Tests of group laws, inverse laws and synthesis rebuilds also run.
- The random sampler has statistical checks, not error bounds: 24000 samples at 1 qubit (chi-squared 25) and 1152000 samples at 2 qubits (chi-squared 11304).
- No comparison with another stabilizer package and no speed test is recorded.

## Sources

- Tableau method: Aaronson and Gottesman (2004), "Improved simulation of stabilizer circuits". It is named for the method. No source text was read.
- Synthesis: elimination, written from the definitions. The gate bound is `(5 n^2 + 7 n) / 2`.
- Random sampling: symplectic Gram-Schmidt, written from the definitions. Koenig and Smolin (2014) is a related reference. It was not read.
- Bravyi and Maslov (2021) is a related reference. Its method is not used. It was not read.
- numpy 2.3.5 and sympy 1.14.0 (both BSD-3-Clause) give the reference values for the checks. Only their documentation was used.
- No code of another stabilizer package was read or copied.

See [PROVENANCE.md]({BASE}PROVENANCE.md) for the citation table, the "Read" column and the details.

## Release notes

### Rust 0.1.1 (2026-12-08)

- Release of the crate `ricemath-pauli` on crates.io, on the same day as 0.1.0.

### Rust 0.1.0 (2026-12-08)

- First release of the crate `ricemath-pauli` on crates.io.
- Pauli strings and Clifford tableaux of qubits, on storage that you own. The crate has no dependency, no floating point, no memory allocation and no unsafe code.
- Types: `Error`, `Phase`, `Letter`, `Pauli`, `Tableau` and `Gate`.
- Pauli strings: `words`, `weight`, `support`, `product`, `commutes`, `symplectic_inner_product`.
- Tableaux: `tableau_bits_len`, `tableau_signs_len`, `is_symplectic`, `parse_tableau`, `write_tableau`.
- Text: `parse_pauli`, `write_pauli`.
- Gates: `apply_h`, `apply_s`, `apply_s_dag`, `apply_x`, `apply_y`, `apply_z`, `apply_cx`, `apply_cz`, `apply_swap`, `apply_gate`, `apply_circuit`.
- Clifford operations: `conjugate`, `compose`, `inverse`, `synthesis_bound`, `synthesize`, `random_clifford`.

See the full [CHANGELOG.md]({BASE}CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-pauli/issues).

{cp.FOOTER}
"""
open("README.md", "w", encoding="utf-8").write(README)
