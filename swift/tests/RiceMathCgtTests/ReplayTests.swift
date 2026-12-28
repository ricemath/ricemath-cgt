import Foundation
import RiceMathCgt
import XCTest

/// Replays the exact data that the Java tests replay. Every result is exact, so the tolerance is zero.
/// The library has no `float` form: there is no second replay in `float`.
final class ReplayTests: XCTestCase {
    // The data stores a whole number in an argument slot as the bits of a double.
    private func number(_ bits: UInt64) -> Int {
        let d = Double(bitPattern: bits)
        if d.isNaN { return 0 }
        return Int(max(-2_147_483_648, min(2_147_483_647, d)))
    }
    private func numeric(_ value: Int) -> UInt64 { Double(value).bitPattern }
    private func flag(_ value: Bool) -> UInt64 { numeric(value ? 1 : 0) }
    private func dyadic(_ a: [UInt64], _ offset: Int) -> Dyadic {
        Dyadic(num: Int64(bitPattern: a[offset]), exp: UInt32(truncatingIfNeeded: number(a[offset + 1])))
    }
    private func wide(_ a: [UInt64], _ offset: Int) -> U128 { U128(lo: a[offset], hi: a[offset + 1]) }
    private func ints(_ a: [UInt64], _ offset: Int) -> [UInt32] {
        a.dropFirst(offset).map { UInt32(truncatingIfNeeded: number($0)) }
    }
    private func text(_ a: [UInt64]) -> String {
        String(String.UnicodeScalarView(a.dropFirst().compactMap { Unicode.Scalar(UInt8(truncatingIfNeeded: number($0))) }))
    }
    private func slots(_ d: Dyadic) -> [UInt64] { [UInt64(bitPattern: d.num), numeric(Int(d.exp))] }
    private func slots(_ m: NimMove) -> [UInt64] { [flag(m.found), numeric(m.heap), m.size] }
    private func slots(_ n: U128) -> [UInt64] { [n.lo, n.hi] }
    private func slots(_ p: Period) -> [UInt64] { [numeric(p.start), numeric(p.period)] }
    private func grundy(_ v: [UInt32]) -> [UInt64] { v.map { numeric(Int($0)) } }

    private func call(_ name: String, _ a: [UInt64]) throws -> [UInt64] {
        switch name {
        case "nim_product": return [try nimProduct(a[0], a[1])]
        case "nim_square": return [try nimSquare(a[0])]
        case "nim_power": return [try nimPower(a[0], a[1])]
        case "nim_inverse": return [try nimInverse(a[0])]
        case "nim_sqrt": return [try nimSqrt(a[0])]
        case "nim_trace": return [try nimTrace(a[0])]
        case "nim_order": return [try nimOrder(a[0])]
        case "nim_discrete_log": return [try nimDiscreteLog(a[0], a[1])]
        case "nim_is_primitive": return [flag(try nimIsPrimitive(a[0]))]
        case "nim_product_128": return slots(try nimProduct128(wide(a, 0), wide(a, 2)))
        case "nim_square_128": return slots(try nimSquare128(wide(a, 0)))
        case "nim_power_128": return slots(try nimPower128(wide(a, 0), wide(a, 2)))
        case "nim_inverse_128": return slots(try nimInverse128(wide(a, 0)))
        case "nim_winning_move": return slots(try nimWinningMove(a))
        case "staircase_nim_winning_move": return slots(try staircaseNimWinningMove(a))
        case "lasker_nim_grundy": return [try laskerNimGrundy(a[0])]
        case "lasker_nim_is_p_position": return [flag(try laskerNimIsPPosition(a))]
        case "misere_nim_is_p_position": return [flag(try misereNimIsPPosition(a))]
        case "moore_nim_is_p_position":
            return [flag(try mooreNimIsPPosition(Array(a.dropFirst()), k: UInt32(truncatingIfNeeded: number(a[0]))))]
        case "green_tree_value": return [try greenTreeValue(ints(a, 0))]
        case "green_graph_value": return [try greenGraphValue(ints(a, 0))]
        case "blue_red_string_value": return slots(try blueRedStringValue(a.map { number($0) != 0 }))
        case "from_sign_expansion":
            return slots(try fromSignExpansion(a.map { Int8(truncatingIfNeeded: number($0)) }))
        case "birthday": return [try birthday(dyadic(a, 0))]
        case "simplest_between":
            return slots(try simplestBetween(
                lo: number(a[0]) == 0 ? nil : dyadic(a, 1),
                hi: number(a[3]) == 0 ? nil : dyadic(a, 4)))
        case "subtraction_period": return slots(try subtractionPeriod(ints(a, 0)))
        case "subtraction_grundy": return grundy(try subtractionGrundy(ints(a, 1), count: number(a[0])))
        case "octal_grundy": return grundy(try octalGrundy(text(a), count: number(a[0])))
        case "hex_grundy": return grundy(try hexGrundy(text(a), count: number(a[0])))
        case "octal_period":
            let r = try octalPeriod(text(a), count: number(a[0]))
            return [flag(r.found)] + slots(Period(start: r.start, period: r.period)) + grundy(r.values)
        case "sign_expansion":
            return try signExpansion(dyadic(a, 0), capacity: number(a[2])).map { numeric(Int($0)) }
        case "canonical_options":
            let o = try canonicalOptions(dyadic(a, 0))
            return [flag(o.left != nil), flag(o.right != nil)]
                + slots(o.left ?? Dyadic(num: 0)) + slots(o.right ?? Dyadic(num: 0))
        case "thermograph_of_number":
            let g = try thermographOfNumber(dyadic(a, 0))
            var out = slots(g.mast) + slots(g.temperature) + [numeric(g.left.count), numeric(g.right.count)]
            for point in g.left + g.right { out += slots(point.temperature) + slots(point.value) }
            return out
        case "wythoff_pair":
            let p = try wythoffPair(a[0])
            return [p.a, p.b]
        case "wythoff_winning_move":
            let p = try wythoffWinningMove(a[0], a[1])
            return [flag(p.found), p.a, p.b]
        case "is_wythoff_p_position": return [flag(try isWythoffPPosition(a[0], a[1]))]
        default: throw TestFault("unmapped function: \(name)")
        }
    }

    private func parse(_ text: String) -> [UInt64] {
        text == "-" ? [] : text.split(separator: ",").map { UInt64($0, radix: 16)! }
    }

    /// Returns a message when the row disagrees, and nil when it agrees.
    private func replay(_ fields: [String]) throws -> String? {
        var actual: [UInt64] = []
        var status: Int32 = 0
        var field = "-"
        do { actual = try call(fields[2], parse(fields[4])) } catch let error as CgtError {
            status = error.code
            field = error.field.isEmpty ? "-" : error.field
        }
        if status == Int32(fields[6]) && field == fields[7] && actual == parse(fields[5]) { return nil }
        return "\(fields[2]) \(fields[3]): status=\(status), field=\(field), result=\(actual)"
    }

    func testReplayOfTheJavaData() throws {
        let data = try readText(try requiredPath("RICEMATH_CGT_REPLAY"))
        var lines = data.split(separator: "\n", omittingEmptySubsequences: true).map(String.init)
        let last = try XCTUnwrap(lines.popLast())
        var count = 0
        var skipped = 0
        var functions = Set<String>()
        var good: [String]?
        var failures: [String] = []
        for line in lines {
            let fields = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            XCTAssertTrue(fields.count == 8 && fields[0] == "R", "malformed row")
            if fields.count != 8 { continue }
            count += 1
            if fields[2] == "thermograph" { skipped += 1; continue }
            functions.insert(fields[2])
            if let message = try replay(fields) { failures.append(message) }
            if fields[6] == "0" && fields[5] != "-" && good == nil { good = fields }
        }
        XCTAssertEqual(last, "END \(count)", "the stream has a wrong row count")
        XCTAssertTrue(failures.isEmpty, "\(failures.count) rows disagree, first: \(failures.prefix(5))")
        XCTAssertGreaterThan(count - skipped, 0)

        // A corrupted expected result must be refused.
        var changed = try XCTUnwrap(good)
        var wrong = parse(changed[5])
        wrong[0] ^= 1
        changed[5] = wrong.map { String(format: "%016llx", $0) }.joined(separator: ",")
        XCTAssertNotNil(try replay(changed), "the comparator accepted a wrong result")

        // A function with no replay data is named here with its reason. It is not a failure.
        let names = headerNames(try readText(try requiredPath("RICEMATH_CGT_HEADER")))
        for name in names where !functions.contains(name) {
            print("replay: no data for \(name): the data has no rows for this function; the unit tests cover it")
        }
        if skipped > 0 { print("replay: \(skipped) rows of the thermograph accessors are not replayed: the data has no call for them") }
        print("Swift exact replay: \(count - skipped) rows, \(functions.count) functions")
    }
}
