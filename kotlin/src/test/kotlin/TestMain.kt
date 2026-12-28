import com.ricemath.pauli.kotlin.*
import java.nio.file.Files
import java.nio.file.Path

/** One table of a replay file: the column names and the rows. */
class Table(private val columns: List<String>, val rows: List<List<String>>) {
    fun get(row: List<String>, column: String): String = row[columns.indexOf(column)]
}

fun check(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

fun readTable(name: String): Table {
    val data = Files.readAllLines(Path.of("tests/fixtures", name)).filter { !it.startsWith("#") && it.isNotEmpty() }
    return Table(data[0].split("\t"), data.drop(1).map { it.split("\t") })
}

fun camel(name: String): String {
    val b = StringBuilder()
    var up = false
    for (c in name) {
        if (c == '_') up = true else { b.append(if (up) c.uppercaseChar() else c); up = false }
    }
    return b.toString()
}

fun headerNames(): List<String> {
    val header = Files.readString(Path.of("capi/include/ricemath_pauli.h"))
    val re = Regex("^(?:int32_t|const char \\*) rm_pauli_(\\w+)\\(", RegexOption.MULTILINE)
    return re.findAll(header).map { it.groupValues[1] }.toList()
}

fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty(), "no function found in the C headers")
    val methods = Class.forName("com.ricemath.pauli.kotlin.PauliKt").declaredMethods.map { it.name }.toSet()
    val reasons = Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv"))
        .filter { it.isNotBlank() && !it.startsWith("#") }
        .associate { l -> l.substringBefore('\t') to l.substringAfter('\t', "") }
    val missing = names.filter { camel(it) !in methods && reasons[it].isNullOrBlank() }
    check(missing.isEmpty(), "no Kotlin call and no line in kotlin/not-in-this-package.tsv: $missing")
    println("coverage: ${names.size} header functions, ${reasons.size} with a reason")
}

fun gateOf(text: String): Gate {
    val w = text.split(" ")
    val kind = when (w[0]) {
        "H" -> GATE_H; "S" -> GATE_S; "SDG" -> GATE_S_DAG; "X" -> GATE_X; "Y" -> GATE_Y
        "Z" -> GATE_Z; "CX" -> GATE_CX; "CZ" -> GATE_CZ; "SWAP" -> GATE_SWAP
        else -> throw IllegalArgumentException(text)
    }
    return Gate(kind, w[1].toLong(), if (w.size > 2) w[2].toLong() else 0L)
}

fun qubits(q: LongArray): String = if (q.isEmpty()) "-" else q.joinToString(",")

fun replay() {
    var rows = 0
    val failed = mutableListOf<String>()
    fun row(file: String, cells: List<String>, expected: String, f: () -> String) {
        rows++
        val got = try { f() } catch (e: PauliException) { "ERROR" } catch (e: RuntimeException) { "CRASH $e" }
        if (got != expected) failed.add("$file ${cells.joinToString(" | ")} => $got")
    }
    val gates = readTable("gates.tsv")
    for (r in gates.rows) row("gates", r, gates.get(r, "o")) {
        val t = parseTableau(gates.get(r, "tableau"))
        val g = gateOf(gates.get(r, "gate"))
        val viaGate = applyGate(t, g)
        check(viaGate == applyCircuit(t, arrayOf(g)), "gate and circuit differ")
        viaGate.toString()
    }
    val paulis = readTable("paulis.tsv")
    for (r in paulis.rows) row("paulis", r, paulis.get(r, "o")) {
        val a = parsePauli(paulis.get(r, "a"))
        val bt = paulis.get(r, "b")
        when (val f = paulis.get(r, "function")) {
            "product" -> product(a, parsePauli(bt)).toString()
            "commutes" -> commutes(a, parsePauli(bt)).toString()
            "symplectic_inner_product" -> symplecticInnerProduct(a, parsePauli(bt)).toString()
            "support" -> qubits(support(a))
            "weight" -> weight(a).toString()
            else -> throw IllegalArgumentException(f)
        }
    }
    val ops = readTable("ops.tsv")
    for (r in ops.rows) row("ops", r, ops.get(r, "o")) {
        val a = parseTableau(ops.get(r, "a"))
        when (val f = ops.get(r, "function")) {
            "conjugate" -> conjugate(a, parsePauli(ops.get(r, "b"))).toString()
            "compose" -> compose(a, parseTableau(ops.get(r, "b"))).toString()
            "inverse" -> inverse(a).toString()
            else -> throw IllegalArgumentException(f)
        }
    }
    val sizes = readTable("sizes.tsv")
    for (r in sizes.rows) row("sizes", r, sizes.get(r, "o")) {
        val n = sizes.get(r, "n").toLong()
        when (val f = sizes.get(r, "function")) {
            "words" -> words(n).toString()
            "tableau_bits_len" -> tableauBitsLen(n).toString()
            "tableau_signs_len" -> tableauSignsLen(n).toString()
            "synthesis_bound" -> synthesisBound(n).toString()
            else -> throw IllegalArgumentException(f)
        }
    }
    val text = readTable("text.tsv")
    for (r in text.rows) row("text", r, text.get(r, "o")) {
        when (val f = text.get(r, "function")) {
            "parse_pauli" -> parsePauli(text.get(r, "input")).toString()
            "parse_tableau" -> parseTableau(text.get(r, "input")).toString()
            else -> throw IllegalArgumentException(f)
        }
    }
    if (failed.isNotEmpty()) {
        failed.take(20).forEach { System.err.println(it) }
        throw AssertionError("failed rows: ${failed.size} of $rows")
    }
    println("replay: $rows rows agree with the fixtures (exact text; the library has no double or float form, so there is no tolerance)")
    val replayed = setOf("parse_pauli", "parse_tableau", "words", "tableau_bits_len", "tableau_signs_len", "synthesis_bound",
        "product", "commutes", "symplectic_inner_product", "support", "weight", "conjugate", "compose", "inverse") +
        gates.rows.map { "apply_gate" }
    val without = headerNames().filter { it !in replayed }
    println("no replay data, so not replayed (not a failure): ${without.joinToString(", ")}; the Java tests StateTest and ErrorTest cover the state and error cases")
}

fun errors() {
    try {
        parsePauli("QQ")
        throw AssertionError("parsePauli(\"QQ\") did not throw")
    } catch (e: PauliException) {
        check(e.kind().name == "PARSE", "kind is ${e.kind()}")
    }
    try {
        tableauBitsLen(0)
        throw AssertionError("tableauBitsLen(0) did not throw")
    } catch (e: PauliException) {
        check(e.kind().name == "INVALID_INPUT", "kind is ${e.kind()}")
    }
    try {
        randomPauli(2) { throw IllegalStateException("source failed") }
        throw AssertionError("a failing source did not stop the call")
    } catch (e: IllegalStateException) {
        check(e.message == "source failed", "message is ${e.message}")
    }
    val bell = stateApplyCircuit(zeroState(2), arrayOf(Gate(GATE_H, 0, 0), Gate(GATE_CX, 0, 1)))
    check(expectation(bell, parsePauli("XX")) == 1, "expectation of XX")
    val m = measureZ(bell, 0)
    check(!m.outcome && m.random, "measurement of a Bell state")
    println("errors: ok")
}

fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    check(!text.contains("<!-- package: in preparation -->"), "page is marked in preparation")
    check(text.contains("\n## Release notes"), "no Release notes")
    val missing = headerNames().filter { n ->
        val k = camel(n)
        !text.contains("`$k(") && !text.contains("`$n`")
    }
    check(missing.isEmpty(), "page does not name: $missing")
    println("page: ok")
}

fun main(args: Array<String>) {
    when (val name = args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("unknown test: $name")
    }
}
