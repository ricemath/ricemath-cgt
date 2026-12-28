import com.ricemath.cgt.CgtException
import com.ricemath.cgt.kotlin.*
import java.io.File
import kotlin.system.exitProcess

private class TestFailure(message: String) : RuntimeException(message)

private fun check(ok: Boolean, message: String) {
    if (!ok) throw TestFailure(message)
}

private fun camel(c: String): String {
    val parts = c.removePrefix("rm_cgt_").split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar { ch -> ch.uppercaseChar() } }
}

private fun headerNames(header: String): List<String> {
    val names = Regex("""\brm_cgt_([a-z0-9_]+)\s*\(""").findAll(File(header).readText())
        .map { "rm_cgt_" + it.groupValues[1] }.toSortedSet().toList()
    check(names.isNotEmpty(), "no function name found in $header")
    return names
}

private fun notInPackage(path: String): Map<String, String> {
    val out = HashMap<String, String>()
    for (line in File(path).readLines()) {
        if (line.isBlank() || line.startsWith("#")) continue
        val cells = line.split("\t", limit = 2)
        check(cells.size == 2 && cells[1].isNotBlank(), "bad line in $path: $line")
        out[cells[0]] = cells[1]
    }
    return out
}

/** Names that the wrapper calls: every `JavaCgt.name(` of the main sources. */
private fun wrapperCalls(dir: String): Set<String> {
    val files = File(dir).walkTopDown().filter { it.extension == "kt" }.toList()
    check(files.isNotEmpty(), "no Kotlin source in $dir")
    return files.flatMap { f -> Regex("""JavaCgt\.([A-Za-z0-9]+)\(""").findAll(f.readText()).map { it.groupValues[1] }.toList() }.toSet()
}

private fun coverage(args: List<String>) {
    val (header, dir, tsv) = args
    val skipped = notInPackage(tsv)
    val calls = wrapperCalls(dir)
    val missing = headerNames(header).filter { camel(it) !in calls && it !in skipped }
    check(missing.isEmpty(), "no Kotlin call and no line in $tsv for: ${missing.joinToString(", ")}")
    println("Kotlin coverage: PASS (${calls.size} calls, ${skipped.size} not in this package)")
}

private fun parse(text: String): LongArray =
    if (text == "-") LongArray(0) else text.split(",").map { java.lang.Long.parseUnsignedLong(it, 16) }.toTypedArray().toLongArray()

private fun number(bits: Long): Int = java.lang.Double.longBitsToDouble(bits).toInt()
private fun numeric(v: Long): Long = java.lang.Double.doubleToRawLongBits(v.toDouble())
private fun flag(b: Boolean): LongArray = longArrayOf(numeric(if (b) 1 else 0))
private fun dyadic(a: LongArray, o: Int) = Dyadic(a[o], number(a[o + 1]))
private fun wide(a: LongArray, o: Int) = U128(a[o], a[o + 1])
private fun ints(a: LongArray, o: Int) = a.drop(o).map { number(it) }.toIntArray()
private fun slots(d: Dyadic) = longArrayOf(d.num(), numeric(d.exp().toLong()))
private fun slots(m: NimMove) = longArrayOf(numeric(if (m.found()) 1 else 0), numeric(m.heap()), m.size())
private fun slots(n: U128) = longArrayOf(n.lo(), n.hi())
private fun slots(p: Period) = longArrayOf(numeric(p.start()), numeric(p.period()))
private fun grundy(a: IntArray) = a.map { numeric(it.toLong()) }.toLongArray()
private fun text(a: LongArray) = a.drop(1).map { number(it).toChar() }.joinToString("")

/** Calls the wrapper for one row of the replay data. Returns null when the function has no wrapper call. */
private fun call(name: String, a: LongArray): LongArray? = when (name) {
    "nim_product" -> longArrayOf(nimProduct(a[0], a[1]))
    "nim_square" -> longArrayOf(nimSquare(a[0]))
    "nim_power" -> longArrayOf(nimPower(a[0], a[1]))
    "nim_inverse" -> longArrayOf(nimInverse(a[0]))
    "nim_sqrt" -> longArrayOf(nimSqrt(a[0]))
    "nim_trace" -> longArrayOf(nimTrace(a[0]))
    "nim_order" -> longArrayOf(nimOrder(a[0]))
    "nim_discrete_log" -> longArrayOf(nimDiscreteLog(a[0], a[1]))
    "nim_is_primitive" -> flag(nimIsPrimitive(a[0]))
    "nim_product_128" -> slots(nimProduct128(wide(a, 0), wide(a, 2)))
    "nim_square_128" -> slots(nimSquare128(wide(a, 0)))
    "nim_power_128" -> slots(nimPower128(wide(a, 0), wide(a, 2)))
    "nim_inverse_128" -> slots(nimInverse128(wide(a, 0)))
    "nim_winning_move" -> slots(nimWinningMove(a))
    "staircase_nim_winning_move" -> slots(staircaseNimWinningMove(a))
    "lasker_nim_grundy" -> longArrayOf(laskerNimGrundy(a[0]))
    "lasker_nim_is_p_position" -> flag(laskerNimIsPPosition(a))
    "misere_nim_is_p_position" -> flag(misereNimIsPPosition(a))
    "moore_nim_is_p_position" -> flag(mooreNimIsPPosition(a.copyOfRange(1, a.size), number(a[0])))
    "green_tree_value" -> longArrayOf(greenTreeValue(ints(a, 0)))
    "green_graph_value" -> longArrayOf(greenGraphValue(ints(a, 0)))
    "blue_red_string_value" -> slots(blueRedStringValue(ByteArray(a.size) { number(a[it]).toByte() }))
    "from_sign_expansion" -> slots(fromSignExpansion(ByteArray(a.size) { number(a[it]).toByte() }))
    "birthday" -> longArrayOf(birthday(dyadic(a, 0)))
    "simplest_between" -> slots(simplestBetween(if (number(a[0]) == 0) null else dyadic(a, 1), if (number(a[3]) == 0) null else dyadic(a, 4)))
    "subtraction_period" -> slots(subtractionPeriod(ints(a, 0)))
    "octal_grundy" -> grundy(octalGrundy(text(a), number(a[0])))
    "hex_grundy" -> grundy(hexGrundy(text(a), number(a[0])))
    "subtraction_grundy" -> grundy(subtractionGrundy(ints(a, 1), number(a[0])))
    "octal_period" -> {
        val r = octalPeriod(text(a), number(a[0]))
        longArrayOf(numeric(if (r.period.found()) 1 else 0)) + slots(r.period) + grundy(r.values)
    }
    "sign_expansion" -> signExpansion(dyadic(a, 0), number(a[2])).map { numeric(it.toLong()) }.toLongArray()
    "canonical_options" -> {
        val o = canonicalOptions(dyadic(a, 0))
        longArrayOf(numeric(if (o.hasLeft()) 1 else 0), numeric(if (o.hasRight()) 1 else 0)) + slots(o.left()) + slots(o.right())
    }
    "thermograph_of_number" -> {
        val g = thermographOfNumber(dyadic(a, 0))
        var r = slots(g.mast()) + slots(g.temperature()) + longArrayOf(numeric(g.left().size.toLong()), numeric(g.right().size.toLong()))
        for (wall in listOf(g.left(), g.right())) for (p in wall) r += slots(p.temperature()) + slots(p.value())
        r
    }
    "wythoff_pair" -> wythoffPair(a[0]).let { longArrayOf(it.a(), it.b()) }
    "wythoff_winning_move" -> wythoffWinningMove(a[0], a[1]).let { longArrayOf(numeric(if (it.found()) 1 else 0), it.a(), it.b()) }
    "is_wythoff_p_position" -> flag(isWythoffPPosition(a[0], a[1]))
    else -> null
}

private fun replayRow(f: List<String>): Boolean {
    var actual = LongArray(0)
    var status = 0
    var field = "-"
    try {
        actual = call(f[2], parse(f[4])) ?: return false
    } catch (e: CgtException) {
        status = e.code()
        field = e.field().ifEmpty { "-" }
    }
    check(status == f[6].toInt() && field == f[7] && actual.contentEquals(parse(f[5])),
        "${f[2]} ${f[3]}: status=$status, field=$field, result=${actual.toList()}")
    return true
}

/** The tolerance is zero: every result is an exact integer, as in the Java replay. There is no float form. */
private fun replay(args: List<String>) {
    val lines = File(args[0]).readLines()
    check(lines.size > 1, "the replay data is empty")
    var count = 0
    val seen = HashSet<String>()
    val noCall = sortedSetOf<String>()
    var good: List<String>? = null
    for (line in lines.dropLast(1)) {
        val f = line.split("\t")
        check(f.size == 8 && f[0] == "R", "malformed replay row")
        if (replayRow(f)) {
            count++; seen.add(f[2])
            if (f[6] == "0" && f[5] != "-") good = f
        } else noCall.add(f[2])
    }
    check(lines.last() == "END ${lines.size - 1}", "stream row count")
    check(good != null && count > 0, "no successful row")
    val wrong = parse(good!![5]).also { it[0] = it[0] xor 1 }
    val changed = good.toMutableList().also { it[5] = wrong.joinToString(",") { x -> String.format("%016x", x) } }
    var rejected = false
    try { replayRow(changed) } catch (e: TestFailure) { rejected = true }
    check(rejected, "the comparator accepted a wrong result")
    for (n in noCall) println("no replay data: $n (the replay data holds the whole-curve rows of the C function thermograph; the package has no call that matches them)")
    println("Kotlin replay: PASS ($count rows, ${seen.size} functions, double only: the library has no float form)")
}

private fun errors() {
    val e = try { nimInverse(0); null } catch (x: CgtException) { x }
    check(e != null, "nimInverse(0) must fail")
    check(e!!.kind() == CgtException.Kind.INVALID_INPUT && e.field() == "a", "kind or field of the error")
    check(e.reason().isNotEmpty(), "the error has no reason")
    check(errorKind(e.code()) == e.kind() && errorKindName(e.code()).isNotEmpty(), "error decoding")
    val bad = try { octalGrundy("0.70", 4); null } catch (x: CgtException) { x }
    check(bad != null && bad.field() == "code", "a bad octal code must fail for code")
    check(nimProduct(2, 3) == 1L, "nimProduct(2, 3)")
    check(version().isNotEmpty(), "version")
    println("Kotlin errors: PASS")
}

private fun page(args: List<String>) {
    val (readme, header, tsv) = args
    val text = File(readme).readText()
    check(text.lines().none { it == "<!-- package: in preparation -->" }, "the page still says in preparation")
    check("## Release notes" in text && "## Install" in text && "## Example" in text, "a section is missing")
    val skipped = notInPackage(tsv)
    val table = text.substringAfter("## Functions")
    val missing = headerNames(header).filter { camel(it) !in table && it !in skipped }
    check(missing.isEmpty(), "the page has no line for: ${missing.joinToString(", ")}")
    println("Kotlin page: PASS")
}

fun main(args: Array<String>) {
    try {
        val rest = args.drop(1)
        when (args.firstOrNull()) {
            "coverage" -> coverage(rest)
            "replay" -> replay(rest)
            "errors" -> errors()
            "page" -> page(rest)
            else -> throw TestFailure("unknown test: ${args.firstOrNull()}")
        }
    } catch (e: Exception) {
        System.err.println("FAIL: ${e.message}")
        exitProcess(1)
    }
}
