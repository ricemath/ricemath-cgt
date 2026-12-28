import XCTest

final class CoverageTests: XCTestCase {
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = headerNames(try readText(try requiredPath("RICEMATH_CGT_HEADER")))
        XCTAssertFalse(names.isEmpty, "the header gives no function name")
        let dir = try requiredPath("RICEMATH_CGT_SOURCES")
        let files = try FileManager.default.contentsOfDirectory(atPath: dir).filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "no Swift source in \(dir)")
        let source = try files.map { try readText(dir + "/" + $0) }.joined(separator: "\n")
        let excluded = excludedNames(try readText(try requiredPath("RICEMATH_CGT_EXCLUDED")))
        let missing = uncovered(names: names, source: source, excluded: excluded)
        XCTAssertTrue(missing.isEmpty, "no Swift call and no line in not-in-this-package.tsv for: \(missing.joined(separator: ", "))")
    }

    func testAMissingFunctionIsNamed() {
        let missing = uncovered(names: ["nim_product", "brand_new_call"], source: "rm_cgt_nim_product(a)", excluded: [])
        XCTAssertEqual(missing, ["brand_new_call"])
        let excluded = uncovered(names: ["brand_new_call"], source: "", excluded: ["brand_new_call"])
        XCTAssertTrue(excluded.isEmpty)
    }

    func testNameParserReadsTheHeaderStyle() {
        let text = "/* doc. */\nint32_t rm_cgt_nim_square(uint64_t a, uint64_t *out);\nconst char * rm_cgt_version(void);\ntypedef struct rm_cgt_pair {\n"
        XCTAssertEqual(headerNames(text), ["nim_square", "version"])
        XCTAssertEqual(camel("misere_nim_is_p_position"), "misereNimIsPPosition")
    }

    func testPageHasALineForEveryFunction() throws {
        let page = try readText(try requiredPath("RICEMATH_CGT_README"))
        XCTAssertFalse(page.split(separator: "\n").contains("<!-- package: in preparation -->"))
        for section in ["## Install", "## Example", "## Functions", "## Release notes"] {
            XCTAssertTrue(page.contains(section), "the page has no section \(section)")
        }
        guard let start = page.range(of: "## Functions") else { return XCTFail("the page has no function section") }
        let table = String(page[start.upperBound...])
        let names = headerNames(try readText(try requiredPath("RICEMATH_CGT_HEADER")))
        let excluded = excludedNames(try readText(try requiredPath("RICEMATH_CGT_EXCLUDED")))
        let missing = names.filter { !table.contains("### \(camel($0))") && !excluded.contains($0) }
        XCTAssertTrue(missing.isEmpty, "the page has no line for: \(missing.joined(separator: ", "))")
    }
}
