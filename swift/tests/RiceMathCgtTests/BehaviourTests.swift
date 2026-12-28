import RiceMathCgt
import XCTest

final class BehaviourTests: XCTestCase {
    func testErrorKindFieldAndReason() {
        XCTAssertThrowsError(try nimInverse(0)) { error in
            guard let e = error as? CgtError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "a")
            XCTAssertEqual(e.reason, "the nimber 0 has no inverse")
            XCTAssertEqual(e.code, 257)
            XCTAssertEqual(errorKind(e.code), .invalidInput)
            XCTAssertEqual(errorKindName(e.code), "INVALID_INPUT")
        }
    }

    func testRejectedArgumentsNameTheField() {
        XCTAssertThrowsError(try nimDiscreteLog(2, 0)) { error in
            XCTAssertEqual((error as? CgtError)?.kind, .invalidInput)
        }
        XCTAssertThrowsError(try mooreNimIsPPosition([1], k: 0)) { error in
            XCTAssertEqual((error as? CgtError)?.field, "k")
        }
    }

    func testEmptyInputsAreAccepted() throws {
        XCTAssertFalse(try nimWinningMove([]).found)
        XCTAssertTrue(try laskerNimIsPPosition([]))
        XCTAssertEqual(try greenTreeValue([]), 0)
        XCTAssertEqual(try blueRedStringValue([]), Dyadic(num: 0))
        XCTAssertEqual(try octalGrundy("0.77", count: 0), [])
    }

    func testValues() throws {
        let move = try nimWinningMove([3, 4, 5])
        XCTAssertTrue(move.found)
        XCTAssertEqual(move.heap, 0)
        XCTAssertEqual(move.size, 1)
        XCTAssertEqual(try octalGrundy("0.77", count: 6), [0, 1, 2, 3, 1, 4])
        XCTAssertEqual(try signExpansion(Dyadic(num: 3, exp: 1)), [1, 1, -1])
        XCTAssertEqual(try fromSignExpansion([1, 1, -1]), Dyadic(num: 3, exp: 1))
        XCTAssertEqual(try simplestBetween(), Dyadic(num: 0))
        XCTAssertEqual(try nimProduct(2, 2), 3)
        XCTAssertFalse(version().isEmpty)
    }

    func testThermographOfAWholeNumber() throws {
        let g = try thermographOfNumber(Dyadic(num: 2))
        XCTAssertEqual(g.mast, Dyadic(num: 2))
        XCTAssertLessThanOrEqual(g.left.count, 32)
    }

    func testFourThreads() async throws {
        func work(_ seed: Int) -> [UInt64] {
            (0..<2000).map { i in
                let a = UInt64(seed * 1000 + i)
                return (try? nimProduct(a, a &+ 7)) ?? 0
            }
        }
        let results = await withTaskGroup(of: (Int, [UInt64]).self) { group in
            for seed in 1...4 { group.addTask { (seed, work(seed)) } }
            var all: [(Int, [UInt64])] = []
            for await part in group { all.append(part) }
            return all
        }
        XCTAssertEqual(results.count, 4)
        for (seed, values) in results {
            XCTAssertEqual(values, work(seed), "thread \(seed) disagrees with the single thread result")
        }
    }
}
