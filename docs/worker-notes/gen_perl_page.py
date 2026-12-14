import re, sys
sys.path.insert(0, 'tools')
import check_pages as c

master = c.read('docs/pages/functions.md')
M = {}
for part in re.split(r"^### ", master, flags=re.M)[1:]:
    lines = part.split("\n")
    name = lines[0].strip()
    plain = next(l for l in lines if l.startswith("**In plain words:**"))[len("**In plain words:**"):].strip()
    rest = next((l for l in lines if l.startswith("**Inputs:**")), "")
    m = re.match(r"\*\*Inputs:\*\* (.*?) \*\*Result:\*\* (.*?) \*\*It fails when:\*\* (.*?) \*\*Method:\*\* (.*)$", rest)
    M[name] = (plain,) + (m.groups() if m else ("", "", "", ""))
intro = master.split("## In plain words\n")[1].split("\n## ")[0].strip()

T1 = "parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] )"
T2 = "parse_tableau( '+XI,+IX,+ZI,+IZ', [ (0) x 8 ], [0] )"
def P(s): return "parse_pauli( '%s', [0], [0] )" % s
NL = '"\\n"'
EX = {}
for g in "h s s_dag x y z sqrt_x sqrt_x_dag sqrt_y sqrt_y_dag".split():
    EX["apply_" + g] = ("parse_tableau apply_%s write_tableau" % g, ["my $t = %s;" % T1, "apply_%s( $t, 0 );" % g, 'print write_tableau($t), %s;' % NL])
for g in "cx cz swap cy iswap iswap_dag sqrt_xx sqrt_xx_dag sqrt_yy sqrt_yy_dag sqrt_zz sqrt_zz_dag".split():
    EX["apply_" + g] = ("parse_tableau apply_%s write_tableau" % g, ["my $t = %s;" % T2, "apply_%s( $t, 0, 1 );" % g, 'print write_tableau($t), %s;' % NL])
def one(i, imp, body): EX[i] = (imp, body)
def pr(e): return 'print %s, %s;' % (e, NL)
one("words", "words", [pr("words(130)")])
one("tableau_bits_len", "tableau_bits_len", [pr("tableau_bits_len(3)")])
one("tableau_signs_len", "tableau_signs_len", [pr("tableau_signs_len(3)")])
one("synthesis_bound", "synthesis_bound", [pr("synthesis_bound(3)")])
one("pauli_to_z_bound", "pauli_to_z_bound", [pr("pauli_to_z_bound(3)")])
one("is_symplectic", "parse_tableau is_symplectic", ["my $t = %s;" % T1, pr("is_symplectic( 1, $t->{bits} )")])
one("weight", "parse_pauli weight", ["my $p = %s;" % P('+XZI'), pr("weight($p)")])
one("support", "parse_pauli support", ["my $p = %s;" % P('+XZI'), pr("join( q{ }, @{ support($p) } )")])
one("product", "parse_pauli product write_pauli", ["my $a   = %s;" % P('+XZ'), "my $b   = %s;" % P('+ZZ'), "my $out = %s;" % P('+II'), "product( $a, $b, $out );", pr("write_pauli($out)")])
one("commutes", "parse_pauli commutes", ["my $a = %s;" % P('+XZ'), "my $b = %s;" % P('+ZX'), pr("commutes( $a, $b )")])
one("symplectic_inner_product", "parse_pauli symplectic_inner_product", ["my $a = %s;" % P('+XZ'), "my $b = %s;" % P('+ZX'), pr("symplectic_inner_product( $a, $b )")])
one("parse_pauli", "parse_pauli", ["my $p = %s;" % P('-iXYZ'), pr("join( q{ }, $p->{n}, $p->{phase}, $p->{x}[0], $p->{z}[0] )")])
one("write_pauli", "parse_pauli write_pauli", ["my $p = %s;" % P('+iXYZI'), pr("write_pauli($p)")])
one("parse_pauli_sparse", "parse_pauli_sparse", ["my $p = parse_pauli_sparse( '-iX0*Y64', 65, [ 0, 0 ], [ 0, 0 ] );", pr("join( q{ }, $p->{n}, $p->{phase}, $p->{x}[0], $p->{x}[1], $p->{z}[1] )")])
one("write_pauli_sparse", "parse_pauli write_pauli_sparse", ["my $p = %s;" % P('+iXIZ'), pr("write_pauli_sparse($p)")])
one("parse_pauli_reversed", "parse_pauli_reversed write_pauli", ["my $p = parse_pauli_reversed( '-XZI', [0], [0] );", pr("write_pauli($p)")])
one("write_pauli_reversed", "parse_pauli write_pauli_reversed", ["my $p = %s;" % P('-XZI'), pr("write_pauli_reversed($p)")])
one("parse_tableau", "parse_tableau write_tableau", ["my $t = %s;" % T1.replace("+X,+Z", "+Z,+X"), pr("$t->{n} . q{ } . write_tableau($t)")])
one("write_tableau", "parse_tableau write_tableau", ["my $t = %s;" % T2, pr("write_tableau($t)")])
one("apply_gate", "parse_tableau apply_gate write_tableau", ["my $t = %s;" % T1, "apply_gate( $t, { kind => 0, a => 0 } );", pr("write_tableau($t)")])
one("apply_circuit", "parse_tableau apply_circuit write_tableau", ["my $t = %s;" % T2, "apply_circuit( $t, [ { kind => 0, a => 0 }, { kind => 6, a => 0, b => 1 } ] );", pr("write_tableau($t)")])
one("conjugate", "parse_tableau parse_pauli conjugate write_pauli", ["my $t = %s;" % T1.replace("+X,+Z", "+Z,+X"), "my $p = %s;" % P('+X'), "my $out = %s;" % P('+I'), "conjugate( $t, $p, $out );", pr("write_pauli($out)")])
one("compose", "parse_tableau compose write_tableau", ["my $first  = %s;" % T1.replace("+X,+Z", "+Z,+X"), "my $second = %s;" % T1.replace("+X,+Z", "+Y,+Z"), "my $out    = %s;" % T1, "compose( $first, $second, $out );", pr("write_tableau($out)")])
one("inverse", "parse_tableau inverse write_tableau", ["my $t = %s;" % T1.replace("+X,+Z", "+Y,+Z"), "my $out = %s;" % T1, "inverse( $t, $out );", pr("write_tableau($out)")])
one("conjugate_inverse", "parse_tableau parse_pauli conjugate_inverse write_pauli", ["my $t = %s;" % T1.replace("+X,+Z", "+Y,+Z"), "my $p = %s;" % P('+X'), "my $out = %s;" % P('+I'), "conjugate_inverse( $t, $p, $out, [ 0, 0 ] );", pr("write_pauli($out)")])
RNG = ["my $state = 88172645463325252;", "my $rng   = sub {", "    $state ^= $state << 13;", "    $state ^= $state >> 7;", "    $state ^= $state << 17;", "    return $state;", "};"]
one("random_clifford", "parse_tableau random_clifford write_tableau", RNG + ["my $out = %s;" % T1, "random_clifford( $out, $rng );", pr("write_tableau($out)")])
one("random_pauli", "parse_pauli random_pauli write_pauli", RNG + ["my $out = %s;" % P('+III'), "random_pauli( $out, $rng );", pr("write_pauli($out)")])
one("random_pauli_nonidentity", "parse_pauli random_pauli_nonidentity write_pauli", RNG + ["my $out = %s;" % P('+III'), "random_pauli_nonidentity( $out, $rng );", pr("write_pauli($out)")])
GL = 'join( q{ }, map { "$_->{kind}:$_->{a}" } @{$out} )'
one("invert_circuit", "invert_circuit", ["my $gates = [ { kind => 1, a => 0 }, { kind => 6, a => 0, b => 1 } ];", "my $out   = [ undef, undef ];", "invert_circuit( 2, $gates, $out );", pr(GL)])
one("cancel_inverse_pairs", "cancel_inverse_pairs", ["my $gates = [ { kind => 0, a => 0 }, { kind => 0, a => 0 }, { kind => 1, a => 0 } ];", "my $count = cancel_inverse_pairs( 1, $gates );", pr('$count . q{ } . join( q{ }, map { "$_->{kind}:$_->{a}" } @{$gates}[ 0 .. $count - 1 ] )')])
one("propagate_pauli", "parse_pauli propagate_pauli write_pauli", ["my $p = %s;" % P('+X'), "propagate_pauli( [ { kind => 0, a => 0 } ], $p );", pr("write_pauli($p)")])
one("propagate_pauli_back", "parse_pauli propagate_pauli_back write_pauli", ["my $p = %s;" % P('+X'), "propagate_pauli_back( [ { kind => 0, a => 0 } ], $p );", pr("write_pauli($p)")])
one("synthesize", "parse_tableau synthesize", ["my $t     = %s;" % T1.replace("+X,+Z", "+Z,+X"), "my $work  = %s;" % T1, "my $out   = [ (undef) x 6 ];", "my $count = synthesize( $t, $work, $out );", pr('$count . q{ } . join( q{ }, map { "$_->{kind}:$_->{a}" } @{$out}[ 0 .. $count - 1 ] )')])
one("pauli_to_z_circuit", "parse_pauli pauli_to_z_circuit", ["my $p = %s;" % P('+XZ'), "my $out = [ (undef) x 16 ];", "my ( $count, $target ) = @{ pauli_to_z_circuit( $p, $out ) };", pr('join( q{ }, $count, $target, map { "$_->{kind}:$_->{a}" } @{$out}[ 0 .. $count - 1 ] )')])

RES = {}
cur = None
for l in open(sys.argv[1]).read().split("\n"):
    if l.startswith("=== "):
        cur = l[4:]; RES[cur] = ""
    elif cur and l.startswith("test "):
        cur = None
    elif cur is not None:
        RES[cur] += l + "\n"
for k in RES: RES[k] = RES[k].rstrip("\n") + "\n"

PM = {
 "n": ("integer", "qubits", "Number of qubits.", "1 to 16384"),
 "t": ("hash reference", "none", "A tableau `{n, bits, signs}`.", "`n` from 1 to 16384"),
 "first": ("hash reference", "none", "A tableau. It runs first.", "Same `n` as `second`"),
 "second": ("hash reference", "none", "A tableau. It runs second.", "Same `n` as `first`"),
 "p": ("hash reference", "none", "A Pauli string `{n, x, z, phase}`.", "`n` from 1 to 16384"),
 "a": ("hash reference", "none", "A Pauli string.", "Same `n` as `b`"),
 "b": ("hash reference", "none", "A Pauli string.", "Same `n` as `a`"),
 "out": ("hash reference", "none", "Storage for the result. Do not share it with an input.", "Same `n` as the inputs"),
 "q": ("integer", "qubit index", "The qubit that the gate acts on.", "0 to `n - 1`"),
 "s": ("string", "text", "The text to read.", "See the plain words above"),
 "x": ("array reference", "64-bit words", "Storage for the `x` bits.", "`words(n)` words"),
 "z": ("array reference", "64-bit words", "Storage for the `z` bits.", "`words(n)` words"),
 "bits": ("array reference", "64-bit words", "The tableau bits, or storage for them.", "`tableau_bits_len(n)` words"),
 "signs": ("array reference", "64-bit words", "Storage for the tableau signs.", "`tableau_signs_len(n)` words"),
 "work": ("array reference", "64-bit words", "Scratch storage.", "See the function"),
 "w": ("scalar reference (optional)", "text", "A scalar that also receives the text.", "Optional"),
 "gate": ("hash reference", "none", "A gate `{kind, a, b}`.", "`kind` 0 to 8; qubit indexes below `n`"),
 "gates": ("array reference", "none", "A list of gates.", "Qubit indexes below `n`"),
 "rng": ("code reference", "64-bit words", "A function that returns a random unsigned 64-bit word each time.", "Independent uniform words"),
}
SIG = {}
for l in re.search(r"<<'API';\n(.*?)\nAPI", open('perl/lib/Math/RiceMath/Pauli.pm').read(), re.S).group(1).split("\n"):
    f = l.split("|"); SIG[f[0]] = f[2].split()
SIG["synthesize"] = ["t", "work", "gates"]; SIG["synthesis_bound"] = ["n"]
SIG["pauli_to_z_bound"] = ["n"]; SIG["pauli_to_z_circuit"] = ["p", "gates"]

SQ = "It updates the bits of qubit `q` in each row and flips the sign by the gate rule."
TWOB = "It updates the bits of both qubits in each row and flips the sign by the gate rule."
QERR = "`q` is not less than the number of qubits (InvalidInput, field `q`)."
AERR = "A qubit number is too large, or the two qubits are equal (InvalidInput)."
OWN = {
 "conjugate_inverse": ("Tells you what the inverse of a Clifford operation does to a Pauli string. Use it when you have the tableau of an operation but need to undo it.", "`out` holds the changed string, with its exact phase.", "`p` or `out` has a different number of qubits than `t` (SizeMismatch), or `work` is too short (BufferTooSmall).", "It runs the inverse of the tableau on the string, with `work` as scratch storage."),
 "random_pauli": ("Makes a random Pauli string, where each string is equally likely. Use it to test a program with random errors.", "`out` holds a random Pauli string.", "`out` is not valid (InvalidInput or SizeMismatch). An exception from `rng` passes through unchanged.", "It draws random words and clears the padding bits."),
 "random_pauli_nonidentity": ("Makes a random Pauli string that is not all `I`. Each such string is equally likely. Use it to make a random error that surely does something.", "`out` holds a random Pauli string that is not the identity.", "`out` is not valid (InvalidInput or SizeMismatch). An exception from `rng` passes through unchanged.", "It draws strings until one is not the identity."),
 "parse_pauli_sparse": ("Reads a Pauli string from sparse text such as `-iX0*Y64`. Sparse text lists only the qubits that are not `I`. Use it for strings with many qubits.", "A Pauli string of `n` qubits in your storage.", "The text is bad (Parse, with the byte offset in `index`), `n` is out of range (InvalidInput), or the storage is too short (BufferTooSmall).", "It reads the sign and then each letter with its qubit number."),
 "write_pauli_sparse": ("Writes a Pauli string as sparse text such as `+iX0*Z2`. Use it to show a string with many qubits.", "The text.", "The text does not fit in the buffer (BufferTooSmall).", "It writes the sign and then each letter that is not `I` with its qubit number."),
 "parse_pauli_reversed": ("Reads a Pauli string from text with qubit 0 last, such as `-XZI`. Use it for text from tools that write qubit 0 on the right.", "A Pauli string in your storage.", "The text is bad (Parse), has more than 16384 letters (InvalidInput), or the storage is too short (BufferTooSmall).", "It reads the letters from the end of the text to the start."),
 "write_pauli_reversed": ("Writes a Pauli string with qubit 0 last, such as `-IZX`. Use it for tools that write qubit 0 on the right.", "The text.", "The text does not fit in the buffer (BufferTooSmall).", "It writes the sign and then the letters from the last qubit to qubit 0."),
 "apply_sqrt_x": ("Adds the square root of X gate to a tableau. Two of these gates in a row make an X gate.", "", QERR, SQ),
 "apply_sqrt_x_dag": ("Adds the inverse of the square root of X gate. It undoes `apply_sqrt_x`.", "", QERR, SQ),
 "apply_sqrt_y": ("Adds the square root of Y gate to a tableau. Two of these gates in a row make a Y gate.", "", QERR, SQ),
 "apply_sqrt_y_dag": ("Adds the inverse of the square root of Y gate. It undoes `apply_sqrt_y`.", "", QERR, SQ),
 "apply_cy": ("Adds the controlled-Y gate. It applies Y to the target qubit when the control qubit is set.", "", AERR, TWOB),
 "apply_iswap": ("Adds the iSWAP gate. It swaps two qubits and adds a phase of `i` when the two differ.", "", AERR, TWOB),
 "apply_iswap_dag": ("Adds the inverse of the iSWAP gate. It undoes `apply_iswap`.", "", AERR, TWOB),
 "invert_circuit": ("Writes the inverse of a circuit. The inverse runs the inverse of each gate, in reverse order. Use it to undo a circuit.", "", "A gate is not valid (InvalidInput), or `out` has too few entries (BufferTooSmall).", "It reads the gates from the last to the first and writes the inverse of each."),
 "cancel_inverse_pairs": ("Removes gates that undo the gate next to them, such as two H gates in a row. Use it to make a circuit shorter.", "", "A gate is not valid (InvalidInput).", "It scans the list with a stack and drops each gate that is the inverse of the one before it."),
 "propagate_pauli": ("Follows a Pauli string forward through a circuit. Use it to see what an error becomes at the end of the circuit.", "", "A gate is not valid or the qubit count differs (InvalidInput or SizeMismatch).", "It conjugates the string by each gate in order."),
 "propagate_pauli_back": ("Follows a Pauli string backward through a circuit. Use it to find the error at the start that gives a known error at the end.", "", "A gate is not valid or the qubit count differs (InvalidInput or SizeMismatch).", "It conjugates the string by the inverse of each gate, from the last gate to the first."),
 "pauli_to_z_bound": ("Tells you how many gate entries `pauli_to_z_circuit` may need. Use it to size the `gates` array.", "", "`n` is 0 or more than 16384 (InvalidInput, field `n`).", "It computes the bound from `n`."),
 "pauli_to_z_circuit": ("Builds a short circuit that turns a Pauli string into a single `Z` on one qubit. Use it to find the gates that measure a Pauli string.", "", "`p` is the identity or has an imaginary phase (InvalidInput), or `gates` is too short (BufferTooSmall).", "It uses H, S and CX gates to move all letters onto one qubit."),
}
for g, nm in (("xx", "XX"), ("yy", "YY"), ("zz", "ZZ")):
    OWN["apply_sqrt_" + g] = ("Adds the square root of the %s gate to a tableau. Two of these gates in a row make a %s gate." % (nm, nm), "", AERR, TWOB)
    OWN["apply_sqrt_%s_dag" % g] = ("Adds the inverse of the square root of the %s gate. It undoes `apply_sqrt_%s`." % (nm, g), "", AERR, TWOB)

old = c.read('docs/perl.md')
ORDER = re.findall(r"^\| `(\w+)` \|", old, re.M)
GROUPS = [
 ("Sizes and storage", "words tableau_bits_len tableau_signs_len is_symplectic synthesis_bound pauli_to_z_bound"),
 ("Pauli strings", "weight support product commutes symplectic_inner_product"),
 ("Text", "parse_pauli write_pauli parse_pauli_sparse write_pauli_sparse parse_pauli_reversed write_pauli_reversed parse_tableau write_tableau"),
 ("Gates on a tableau", " ".join(f for f in ORDER if f.startswith("apply_") and f not in ("apply_gate", "apply_circuit"))),
 ("Circuits", "apply_gate apply_circuit invert_circuit cancel_inverse_pairs propagate_pauli propagate_pauli_back synthesize pauli_to_z_circuit"),
 ("Clifford operations", "conjugate compose inverse conjugate_inverse"),
 ("Random values", "random_clifford random_pauli random_pauli_nonidentity"),
]
allf = [f for _, fs in GROUPS for f in fs.split()]
assert sorted(allf) == sorted(ORDER), (set(allf) ^ set(ORDER))

RETURN = {
 "words": "Integer, in 64-bit words.", "tableau_bits_len": "Integer, in 64-bit words.", "tableau_signs_len": "Integer, in 64-bit words.",
 "synthesis_bound": "Integer, in gates.", "pauli_to_z_bound": "Integer, in gates.",
 "is_symplectic": "Integer, 1 when the rows obey the symplectic rule, else 0.",
 "weight": "Integer, in qubits.", "support": "Array reference of qubit indexes, ascending.",
 "commutes": "Integer, 1 when the strings commute, else 0.", "symplectic_inner_product": "Integer, the bit 0 or 1. It is 0 when the strings commute.",
 "write_pauli": "String. A scalar reference `w` also receives it.", "write_pauli_sparse": "String. A scalar reference `w` also receives it.",
 "write_pauli_reversed": "String. A scalar reference `w` also receives it.", "write_tableau": "String, the rows with commas between them. A scalar reference `w` also receives it.",
 "parse_pauli": "Hash reference `{n, x, z, phase}`. `n` is the qubit count, `x` and `z` are your arrays, and `phase` is 0 to 3 (the exponent of `i`).",
 "parse_pauli_sparse": "Hash reference `{n, x, z, phase}`, as for `parse_pauli`.", "parse_pauli_reversed": "Hash reference `{n, x, z, phase}`, as for `parse_pauli`.",
 "parse_tableau": "Hash reference `{n, bits, signs}`. `bits` and `signs` are your arrays.",
 "cancel_inverse_pairs": "Integer, the number of gates that remain at the start of `gates`.",
 "synthesize": "Integer, the number of gates written to the start of `gates`.",
 "pauli_to_z_circuit": "Array reference `[count, target]`: `count` is the number of gates written, and `target` is the qubit index that holds the `Z`.",
 "invert_circuit": "The `out` array reference, with the inverse gates. Each gate is a hash reference `{kind, a, b}`.",
}
def result_line(f):
    if f in RETURN: return RETURN[f]
    if f.startswith("apply_"): return "The updated tableau hash reference `$t`. Its `bits` and `signs` change."
    if f in ("product", "conjugate", "conjugate_inverse", "random_pauli", "random_pauli_nonidentity"): return "The updated `$out` Pauli hash reference."
    if f in ("compose", "inverse", "random_clifford"): return "The updated `$out` tableau hash reference."
    if f in ("propagate_pauli", "propagate_pauli_back"): return "The updated `$p` Pauli hash reference."
    return "The updated hash reference."

def table(f):
    rows = []
    for a in SIG[f]:
        ty, un, me, li = PM[a] if a in PM else ("integer", "qubit index", "A qubit that the gate acts on.", "0 to `n - 1`")
        if a in ("control", "target"):
            ty, un, me, li = "integer", "qubit index", "The %s qubit." % a, "0 to `n - 1`; `control` and `target` differ"
        if a in ("a", "b") and (f.startswith("apply_")):
            ty, un, me, li = "integer", "qubit index", "A qubit that the gate acts on.", "0 to `n - 1`; `a` and `b` differ"
        if f == "words" and a == "n": li = "0 or more"
        if f == "is_symplectic" and a == "bits": li = "`tableau_bits_len(n)` words; no bit at or above `n`"
        if f in ("invert_circuit",) and a == "out": ty, me = "array reference", "Storage for the inverse gates: one `undef` entry for each gate."
        if f in ("invert_circuit", "cancel_inverse_pairs") and a == "gates": ty = "array reference"
        if f in ("synthesize", "pauli_to_z_circuit") and a == "gates":
            me = "Output list: `undef` entries that receive gates."; li = "At least `%s(n)` entries" % ("synthesis_bound" if f == "synthesize" else "pauli_to_z_bound")
        if f == "synthesize" and a == "work": ty, me, li = "hash reference", "A scratch tableau with the same `n`. It ends as the identity.", "Same `n` as `t`"
        if f == "conjugate_inverse" and a == "work": ty, me, li = "array reference", "Scratch words.", "At least `2 * words(n)` words"
        if f in ("propagate_pauli", "propagate_pauli_back") and a == "p": me = "The Pauli string. It is changed in place."
        if f == "parse_pauli_sparse" and a == "n": me, li = "Number of qubits of the string.", "1 to 16384"
        if f in ("tableau_bits_len", "tableau_signs_len", "synthesis_bound", "pauli_to_z_bound", "invert_circuit", "cancel_inverse_pairs") and a == "n": li = "1 to 16384"
        if f.startswith("parse_") and a in ("x", "z"): li = "`words(n)` words each, equal length"
        rows.append("| `$%s` | %s | %s | %s | %s |" % (a, ty, un, me, li))
    return "| Name | Type | Unit | Meaning | Limits |\n| --- | --- | --- | --- | --- |\n" + "\n".join(rows)

def section(f):
    if f in M:
        plain, ins, res, fails, meth = M[f]
    else:
        plain, res, fails, meth = OWN[f]
    fails = fails.strip(); meth = meth.strip()
    if f == "words": fails = "never."
    if not meth.endswith("."): meth += "."
    out = ["### `%s`" % f, "", "**In plain words:** " + plain, ""]
    out += ["- **Call:** `%s( %s )`" % (f, ", ".join("$" + a for a in SIG[f])), ""]
    out += ["- **Inputs:**", "", table(f), ""]
    out += ["- **Result:** " + result_line(f), ""]
    if fails == "never.":
        out += ["- **Errors:** none. This function never fails.", ""]
    else:
        out += ["- **Errors:** It throws when: %s Each error is an exception object: see [Errors](#errors). Correct the input and call again." % fails, ""]
    imp, body = EX[f]
    code = ["use 5.020;", "use strict;", "use warnings;", "use Math::RiceMath::Pauli qw(%s);" % imp, ""] + body
    out += ["- **Example:**", "", "<!-- example: %s -->" % f, "", "```perl"] + code + ["```", "", "```text", RES[f].rstrip("\n"), "```", ""]
    out += ["- **Method:** " + meth, ""]
    return "\n".join(out)

for f in ORDER: assert f in EX and f in RES, f

QS1 = """use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_pauli product write_pauli weight);

my $x   = parse_pauli( '+X', [0], [0] );
my $z   = parse_pauli( '+Z', [0], [0] );
my $out = parse_pauli( '+I', [0], [0] );
product( $x, $z, $out );
print 'product ', write_pauli($out), "\\n";
print 'weight ',  weight($out),      "\\n";"""
QS2 = """use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli qw(parse_tableau apply_h);

my $tableau = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
my $ok      = eval { apply_h( $tableau, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::Pauli::Error');
    print 'error ', $error->kind_name, ' field ', $error->field, ' position ', $error->position, "\\n";
}"""

script = c.read('perl/examples/example.pl')
tech_why = old.split("## Why this route")[1].split("## Setup")[0].strip()
lint = old.split("## Lint and tests")[1].split("## Example")[0].strip()
exp_out = old.split("<!-- expected output of perl/examples/example.pl -->")[1].split("```text\n")[1].split("```")[0]
rows = {m[0]: (m[1].strip(), m[2].strip()) for m in re.findall(r"^\| `(\w+)` \| ([^|]*)\| ([^|]*)\|", old, re.M)}

P_ = []
a = P_.append
a("# Math::RiceMath::Pauli, for Perl\n")
a(c.LANGUAGES_LINE + "\n")
a(intro + "\n")
a("""## Install

`Math::RiceMath::Pauli` 0.1.1 is in this repository. It is not on CPAN and in no other package registry. You build it from a checkout.

- **Perl:** 5.20 or later.
- **Perl module:** `FFI::Platypus` 2.00 or later. This is the only module that the library needs when it runs. `Test2::V0` is needed only to run the tests.
- **Platforms:** Linux and macOS. The loader looks for `target/release/libricemath_pauli_capi.so` on Linux and `target/release/libricemath_pauli_capi.dylib` on macOS.
- **Rust:** a Rust toolchain, to build the C library that the module calls.

From the repository root, build the C library and run the example:

```sh
nice -n 10 cargo build --offline --locked --release -j 2 -p ricemath-pauli-capi
perl -Iperl/lib perl/examples/example.pl
```

To use another library path, set the variable `RICEMATH_PAULI_LIB` to the full path of the shared library. This also works after you install the Perl distribution outside the checkout. The distribution tarball does not hold the C library. The module loads `FFI::Platypus` and the library at the first function call, not at `use` time.

The module exports no name by default. Ask for each name that you need. This is the import line:

```perl
use Math::RiceMath::Pauli qw(parse_pauli write_pauli);
```
""")
a("## Quick start\n")
a("This program gets a result. It multiplies `X` by `Z`:\n")
a("<!-- example: quick-result -->\n\n```perl\n" + QS1 + "\n```\n\n```text\nproduct -iY\nweight 1\n```\n")
a("This program shows an error. Qubit 1 does not exist in a 1-qubit tableau, so the call throws an exception:\n")
a("<!-- example: quick-error -->\n\n```perl\n" + QS2 + "\n```\n\n```text\nerror invalid_input field q position 1\n```\n")
a("## Functions\n")
a("""Function arguments are positional. Use these words to read the sections:

- **Qubit count `n`:** from 1 to 16384 for a quantum value.
- **Qubit index:** a whole number from 0. Qubit 0 is the first qubit.
- **Word:** an unsigned 64-bit integer. You own the arrays of words. The library writes its results into them.
- **Pauli hash reference:** `{n => ..., x => [...], z => [...], phase => ...}`. Each array has `words(n)` words with the padding bits clear. The phase is the exponent of `i`, from 0 through 3. Qubit 0 is the lowest bit. The pair `(x,z) = (1,1)` is `Y`.
- **Tableau hash reference:** `{n => ..., bits => [...], signs => [...]}`. `bits` has `tableau_bits_len(n)` words and `signs` has `tableau_signs_len(n)` words. The rows are the X generator images first, then the Z generator images, with the x words before the z words.
- **Gate:** `{kind => ..., a => ..., b => ...}`. Kinds 0 to 8 are H, S, S adjoint, X, Y, Z, CX, CZ and SWAP. An omitted index is 0. For a list of gates that a function writes, make an array of `undef` entries first. Only the returned count of entries holds gates.
- **Text:** normal text puts qubit 0 first. Reversed text puts it last. Sparse text names only the qubits that are not `I`.
- **Random source `rng`:** a code reference that returns independent uniform unsigned 64-bit words. If it throws, the exception passes through unchanged and no further call to it is made.
- **Output arguments:** a function that changes your storage returns the changed hash reference. Do not use one array as both input and output. A predicate returns the integer 0 or 1.
""")
a("| Function | Arguments | Result |\n| --- | --- | --- |")
for f in ORDER: a("| [`%s`](#%s) | %s | %s |" % (f, f, rows[f][0], rows[f][1]))
a("")
for g, fs in GROUPS:
    a("## %s\n" % g if False else "")
    for f in fs.split():
        a(section(f))
a("""## Errors

Catch an error with `eval`. Save `$@` at once. Check `->isa` before you use an accessor. The library throws these classes. Each is a subclass of `Math::RiceMath::Pauli::Error`:

| Class | `kind` | Cause |
| --- | --- | --- |
| `InvalidInput` | 1 | An argument is out of range, such as a qubit index that is too large. |
| `SizeMismatch` | 2 | Two values have different qubit counts, or an array has the wrong length. |
| `NotSymplectic` | 3 | The rows of a tableau break the symplectic rule. |
| `Parse` | 4 | The text is bad. `index` is the byte offset. |
| `BufferTooSmall` | 5 | Your output storage is too short. |
| `NullPointer` | 6 | A null pointer reached the C library. |
| `Panic` | 7 | The core library stopped on an internal fault. |
| `UnknownError` | 8 | A status code that this module does not know. |

The fields of the exception object are accessors:

- `status`: the C status code.
- `kind` and `kind_name`: the number and the name from the table.
- `field`: the name of the input that is wrong.
- `reason`: the cause, in words.
- `position`: the zero-based number of the C argument.
- `expected`, `found`, `index`, `expected_value` and `found_value`: optional details. They are `undef` when C gives none. `index` is the byte offset of a parse error. It is not the same as `position`.

The text of the exception holds its kind, its field and its reason. When a call fails, the output storage may have changed.

`Math::RiceMath::Pauli::Error::LibraryNotFound` is thrown when the shared library is missing. It names the place that was set by `RICEMATH_PAULI_LIB` and the default place. It has no C detail fields. An exception from a random callback is not wrapped. You get the original exception.

```perl
my $ok = eval { apply_h( $tableau, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Pauli::Error::InvalidInput') ) {
        print $error->field, "\\n";    # q
    }
}
```

## Number types

- **Counts and indexes:** whole numbers. A qubit count is 1 to 16384.
- **Words:** unsigned 64-bit integers. Perl needs a 64-bit build for this.
- **Phase:** an integer from 0 to 3. It is the power of `i`.
- **Predicates:** the integers 0 and 1.
- **Text:** strings.
- **No floating point:** the library has no function that takes or gives a floating-point number. It has no single-precision form.

## Accuracy

The library uses whole numbers and bits only, so its answers are exact. There is no rounding and no tolerance. The tests compare each result of the Perl module with the result of the Rust core on the same input, word by word, and they compare the error details too. The largest difference is 0. The examples on this page are also run by a test, and the printed text must be equal.

## Release notes

Newest first. The full list is in [CHANGELOG.md](""" + c.BASE + """CHANGELOG.md).

### Unreleased

- The guides list the five error kinds of the core library. They also say which functions each language binding has.
- The C library `capi/` has a static and a shared library with a generated header. The Perl module calls it. It is in this repository and in no package registry. Build it from a checkout.
- Perl module `Math::RiceMath::Pauli` 0.1.1 is in the folder `perl/`. It is not on CPAN.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-pauli/issues).

""")
body = "\n".join(P_)
tech = ("## Technical notes\n\nThis part is for people who maintain the binding.\n\n### How the binding is made\n\n"
        + tech_why.replace("[C library](c-api.md)", "[C library](%sdocs/c-api.md)" % c.BASE)
        + "\n\n### Lint and tests\n\n" + lint.replace("this document", "this page")
        + "\n\n### Example script\n\nThe script `perl/examples/example.pl` is below. The test `20-docs.t` checks that this block equals the script.\n\n```perl\n"
        + script + "```\n\n<!-- expected output of perl/examples/example.pl -->\n\n```text\n" + exp_out + "```\n\n")
body = body + "\n" + tech + c.FOOTER + "\n"
open('docs/perl.md', 'w').write(body)
