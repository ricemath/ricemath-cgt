import Foundation
import XCTest

/// Reads a path from an environment variable that `swift/gate.sh` sets. A missing variable is a failure.
func requiredPath(_ name: String) throws -> String {
    guard let value = ProcessInfo.processInfo.environment[name], !value.isEmpty else {
        throw TestFault("the environment variable \(name) is not set")
    }
    return value
}

func readText(_ path: String) throws -> String {
    guard let data = FileManager.default.contents(atPath: path) else {
        throw TestFault("cannot read the file \(path)")
    }
    return String(decoding: data, as: UTF8.self)
}

struct TestFault: Error, CustomStringConvertible {
    let description: String
    init(_ description: String) { self.description = description }
}

/// The names of the C functions in the header, without the prefix `rm_cgt_`.
func headerNames(_ header: String) -> [String] {
    var names: [String] = []
    for line in header.split(separator: "\n") {
        guard let range = line.range(of: "rm_cgt_"), line.contains("("),
              !line.hasPrefix("typedef"), !line.hasPrefix("#"), !line.hasPrefix("/*"),
              !line.hasPrefix("} ") else { continue }
        let rest = line[range.upperBound...]
        let name = rest.prefix { $0.isLetter || $0.isNumber || $0 == "_" }
        if !name.isEmpty, rest.dropFirst(name.count).hasPrefix("(") { names.append(String(name)) }
    }
    return names
}

/// `nim_is_p_position` becomes `nimIsPPosition`.
func camel(_ name: String) -> String {
    let parts = name.split(separator: "_")
    return String(parts[0]) + parts.dropFirst().map { $0.prefix(1).uppercased() + $0.dropFirst() }.joined()
}

/// The functions that have no call in the wrapper source and no line in the table of exclusions.
func uncovered(names: [String], source: String, excluded: Set<String>) -> [String] {
    names.filter { !source.contains("rm_cgt_\($0)(") && !excluded.contains($0) }
}

func excludedNames(_ table: String) -> Set<String> {
    var out = Set<String>()
    for line in table.split(separator: "\n") where !line.hasPrefix("#") {
        let fields = line.split(separator: "\t", omittingEmptySubsequences: false)
        if fields.count >= 2, !fields[0].isEmpty { out.insert(String(fields[0])) }
    }
    return out
}
