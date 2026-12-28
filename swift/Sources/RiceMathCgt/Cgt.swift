import CRiceMathCgt

// MARK: - Errors

/// The category of a rejected call.
public enum CgtErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5

    /// The name that the C library uses for this kind, for example `INVALID_INPUT`.
    public var name: String {
        switch self {
        case .invalidInput: return "INVALID_INPUT"
        case .noValue: return "NO_VALUE"
        case .nullPointer: return "NULL_POINTER"
        case .panic: return "PANIC"
        case .unknownError: return "UNKNOWN_ERROR"
        }
    }
}

/// The error that a rejected call throws.
public struct CgtError: Error, Sendable, Equatable {
    /// The encoded C status: kind + 256 * (argument position + 1).
    public let code: Int32
    public let kind: CgtErrorKind
    /// The name of the input that the call rejected. It can be empty.
    public let field: String
    public let reason: String
}

// MARK: - Result types

/// The exact fraction `num / 2^exp`.
public struct Dyadic: Sendable, Equatable {
    public var num: Int64
    public var exp: UInt32
    public init(num: Int64, exp: UInt32 = 0) {
        self.num = num
        self.exp = exp
    }
}

/// A 128-bit unsigned value as two 64-bit halves.
public struct U128: Sendable, Equatable {
    public var lo: UInt64
    public var hi: UInt64
    public init(lo: UInt64, hi: UInt64 = 0) {
        self.lo = lo
        self.hi = hi
    }
}

/// A move at nim: `found` is false when there is no winning move.
public struct NimMove: Sendable, Equatable {
    public let found: Bool
    public let heap: Int
    public let size: UInt64
}

/// Two heap sizes, with `found` as in the C library.
public struct Pair: Sendable, Equatable {
    public let found: Bool
    public let a: UInt64
    public let b: UInt64
}

/// Where a sequence starts to repeat, and the length of the repeat.
public struct Period: Sendable, Equatable {
    public let start: Int
    public let period: Int
    public init(start: Int, period: Int) {
        self.start = start
        self.period = period
    }
}

/// The Grundy values of an octal game and the repeat, when the list proves one.
public struct OctalPeriodResult: Sendable, Equatable {
    public let found: Bool
    public let start: Int
    public let period: Int
    public let values: [UInt32]
}

/// The left and right options of a surreal number. A side is `nil` when it has no option.
public struct Options: Sendable, Equatable {
    public let left: Dyadic?
    public let right: Dyadic?
}

/// One point of a wall: a temperature and a value.
public struct WallPoint: Sendable, Equatable {
    public let temperature: Dyadic
    public let value: Dyadic
}

public struct Thermograph: Sendable, Equatable {
    public let mast: Dyadic
    public let temperature: Dyadic
    public let left: [WallPoint]
    public let right: [WallPoint]
}

// MARK: - Helpers

extension Dyadic {
    fileprivate var c: rm_cgt_dyadic { rm_cgt_dyadic(num: num, exp: exp) }
    fileprivate init(_ c: rm_cgt_dyadic) { self.init(num: c.num, exp: c.exp) }
}

private func text<T>(_ field: T) -> String {
    withUnsafeBytes(of: field) { raw in String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self) }
}

private func call(_ body: (UnsafeMutablePointer<rm_cgt_error_detail>) -> Int32) throws {
    var detail = rm_cgt_error_detail()
    let status = withUnsafeMutablePointer(to: &detail) { body($0) }
    if status != 0 {
        throw CgtError(
            code: status,
            kind: CgtErrorKind(rawValue: rm_cgt_error_kind(status)) ?? .unknownError,
            field: text(detail.field),
            reason: text(detail.reason))
    }
}

private func scalar<T>(
    _ initial: T,
    _ body: (UnsafeMutablePointer<T>, UnsafeMutablePointer<rm_cgt_error_detail>) -> Int32
) throws -> T {
    var out = initial
    try call { detail in withUnsafeMutablePointer(to: &out) { body($0, detail) } }
    return out
}

/// Gives a non-null pointer, also for an empty array (the C library needs one).
private func withBuffer<T, R>(_ array: [T], _ body: (UnsafePointer<T>, Int) throws -> R) rethrows -> R {
    if array.isEmpty {
        let spare = UnsafeMutablePointer<T>.allocate(capacity: 1)
        defer { spare.deallocate() }
        return try body(UnsafePointer(spare), 0)
    }
    return try array.withUnsafeBufferPointer { try body($0.baseAddress!, $0.count) }
}

private func wide(_ x: U128) -> (UInt64, UInt64) { (x.lo, x.hi) }

private func u128(_ a: U128, _ b: U128?, _ body: (UInt64, UInt64, UInt64, UInt64, UnsafeMutablePointer<rm_cgt_u128>, UnsafeMutablePointer<rm_cgt_error_detail>) -> Int32) throws -> U128 {
    let r = try scalar(rm_cgt_u128()) { body(a.lo, a.hi, b?.lo ?? 0, b?.hi ?? 0, $0, $1) }
    return U128(lo: r.lo, hi: r.hi)
}

private func nimMove(_ r: rm_cgt_nim_move) -> NimMove {
    NimMove(found: r.found != 0, heap: r.heap, size: r.size)
}

private func values(_ count: Int, _ body: (UnsafeMutablePointer<UInt32>, Int) throws -> Void) rethrows -> [UInt32] {
    let length = max(count, 0)
    var out = [UInt32](repeating: 0, count: max(length, 1))
    try out.withUnsafeMutableBufferPointer { try body($0.baseAddress!, length) }
    return Array(out.prefix(length))
}

// MARK: - Nimbers

public func nimProduct(_ a: UInt64, _ b: UInt64) throws -> UInt64 {
    try scalar(UInt64(0)) { rm_cgt_nim_product(a, b, $0, $1) }
}

public func nimSquare(_ a: UInt64) throws -> UInt64 {
    try scalar(UInt64(0)) { rm_cgt_nim_square(a, $0, $1) }
}

public func nimPower(_ a: UInt64, _ e: UInt64) throws -> UInt64 {
    try scalar(UInt64(0)) { rm_cgt_nim_power(a, e, $0, $1) }
}

public func nimInverse(_ a: UInt64) throws -> UInt64 {
    try scalar(UInt64(0)) { rm_cgt_nim_inverse(a, $0, $1) }
}

public func nimSqrt(_ a: UInt64) throws -> UInt64 {
    try scalar(UInt64(0)) { rm_cgt_nim_sqrt(a, $0, $1) }
}

public func nimTrace(_ a: UInt64) throws -> UInt64 {
    try scalar(UInt64(0)) { rm_cgt_nim_trace(a, $0, $1) }
}

public func nimOrder(_ a: UInt64) throws -> UInt64 {
    try scalar(UInt64(0)) { rm_cgt_nim_order(a, $0, $1) }
}

public func nimDiscreteLog(_ base: UInt64, _ a: UInt64) throws -> UInt64 {
    try scalar(UInt64(0)) { rm_cgt_nim_discrete_log(base, a, $0, $1) }
}

public func nimIsPrimitive(_ a: UInt64) throws -> Bool {
    try scalar(Int32(0)) { rm_cgt_nim_is_primitive(a, $0, $1) } != 0
}

public func nimProduct128(_ a: U128, _ b: U128) throws -> U128 {
    try u128(a, b) { rm_cgt_nim_product_128($0, $1, $2, $3, $4, $5) }
}

public func nimSquare128(_ a: U128) throws -> U128 {
    try u128(a, nil) { rm_cgt_nim_square_128($0, $1, $4, $5) }
}

public func nimPower128(_ a: U128, _ e: U128) throws -> U128 {
    try u128(a, e) { rm_cgt_nim_power_128($0, $1, $2, $3, $4, $5) }
}

public func nimInverse128(_ a: U128) throws -> U128 {
    try u128(a, nil) { rm_cgt_nim_inverse_128($0, $1, $4, $5) }
}

// MARK: - Heap games

public func nimWinningMove(_ heaps: [UInt64]) throws -> NimMove {
    let r = try withBuffer(heaps) { p, n in
        try scalar(rm_cgt_nim_move()) { rm_cgt_nim_winning_move(p, n, $0, $1) }
    }
    return nimMove(r)
}

public func misereNimIsPPosition(_ heaps: [UInt64]) throws -> Bool {
    try withBuffer(heaps) { p, n in
        try scalar(Int32(0)) { rm_cgt_misere_nim_is_p_position(p, n, $0, $1) }
    } != 0
}

public func mooreNimIsPPosition(_ heaps: [UInt64], k: UInt32 = 1) throws -> Bool {
    try withBuffer(heaps) { p, n in
        try scalar(Int32(0)) { rm_cgt_moore_nim_is_p_position(p, n, k, $0, $1) }
    } != 0
}

public func staircaseNimWinningMove(_ coins: [UInt64]) throws -> NimMove {
    let r = try withBuffer(coins) { p, n in
        try scalar(rm_cgt_nim_move()) { rm_cgt_staircase_nim_winning_move(p, n, $0, $1) }
    }
    return nimMove(r)
}

public func laskerNimGrundy(_ n: UInt64) throws -> UInt64 {
    try scalar(UInt64(0)) { rm_cgt_lasker_nim_grundy(n, $0, $1) }
}

public func laskerNimIsPPosition(_ heaps: [UInt64]) throws -> Bool {
    try withBuffer(heaps) { p, n in
        try scalar(Int32(0)) { rm_cgt_lasker_nim_is_p_position(p, n, $0, $1) }
    } != 0
}

// MARK: - Subtraction and octal games

public func subtractionGrundy(_ moves: [UInt32], count: Int = 64) throws -> [UInt32] {
    try values(count) { out, length in
        try withBuffer(moves) { p, n in
            try call { rm_cgt_subtraction_grundy(p, n, out, length, $0) }
        }
    }
}

public func subtractionPeriod(_ moves: [UInt32]) throws -> Period {
    let r = try withBuffer(moves) { p, n in
        try scalar(rm_cgt_period()) { rm_cgt_subtraction_period(p, n, $0, $1) }
    }
    return Period(start: r.start, period: r.period)
}

public func octalGrundy(_ code: String, count: Int = 64) throws -> [UInt32] {
    try values(count) { out, length in
        try code.withCString { s in try call { rm_cgt_octal_grundy(s, out, length, $0) } }
    }
}

public func octalPeriod(_ code: String, count: Int = 256) throws -> OctalPeriodResult {
    var period = rm_cgt_period()
    let out = try values(count) { out, length in
        try code.withCString { s in
            try call { detail in
                withUnsafeMutablePointer(to: &period) { rm_cgt_octal_period(s, out, length, $0, detail) }
            }
        }
    }
    return OctalPeriodResult(found: period.found != 0, start: period.start, period: period.period, values: out)
}

public func hexGrundy(_ code: String, count: Int = 64) throws -> [UInt32] {
    try values(count) { out, length in
        try code.withCString { s in try call { rm_cgt_hex_grundy(s, out, length, $0) } }
    }
}

// MARK: - Surreal numbers

public func birthday(_ x: Dyadic) throws -> UInt64 {
    var c = x.c
    return try scalar(UInt64(0)) { out, detail in
        withUnsafePointer(to: &c) { rm_cgt_birthday($0, out, detail) }
    }
}

public func simplestBetween(lo: Dyadic? = nil, hi: Dyadic? = nil) throws -> Dyadic {
    var low = (lo ?? Dyadic(num: 0)).c
    var high = (hi ?? Dyadic(num: 0)).c
    let hasLow: Int32 = lo == nil ? 0 : 1
    let hasHigh: Int32 = hi == nil ? 0 : 1
    let r = try scalar(rm_cgt_dyadic()) { out, detail in
        withUnsafePointer(to: &low) { l in
            withUnsafePointer(to: &high) { h in
                rm_cgt_simplest_between(hasLow, l, hasHigh, h, out, detail)
            }
        }
    }
    return Dyadic(r)
}

public func signExpansion(_ x: Dyadic, capacity: Int = 256) throws -> [Int8] {
    var c = x.c
    let size = max(capacity, 0)
    var out = [Int8](repeating: 0, count: max(size, 1))
    var length = 0
    try call { detail in
        out.withUnsafeMutableBufferPointer { buffer in
            withUnsafePointer(to: &c) { rm_cgt_sign_expansion($0, buffer.baseAddress, size, &length, detail) }
        }
    }
    return Array(out.prefix(length))
}

public func fromSignExpansion(_ signs: [Int8]) throws -> Dyadic {
    let r = try withBuffer(signs) { p, n in
        try scalar(rm_cgt_dyadic()) { rm_cgt_from_sign_expansion(p, n, $0, $1) }
    }
    return Dyadic(r)
}

public func canonicalOptions(_ x: Dyadic) throws -> Options {
    var c = x.c
    let r = try scalar(rm_cgt_options()) { out, detail in
        withUnsafePointer(to: &c) { rm_cgt_canonical_options($0, out, detail) }
    }
    return Options(
        left: r.has_left != 0 ? Dyadic(r.left) : nil,
        right: r.has_right != 0 ? Dyadic(r.right) : nil)
}

// MARK: - Hackenbush

public func blueRedStringValue(_ blue: [Bool]) throws -> Dyadic {
    let bytes = blue.map { UInt8($0 ? 1 : 0) }
    let r = try withBuffer(bytes) { p, n in
        try scalar(rm_cgt_dyadic()) { rm_cgt_blue_red_string_value(p, n, $0, $1) }
    }
    return Dyadic(r)
}

public func greenTreeValue(_ parent: [UInt32]) throws -> UInt64 {
    try withBuffer(parent) { p, n in
        try scalar(UInt64(0)) { rm_cgt_green_tree_value(p, n, $0, $1) }
    }
}

public func greenGraphValue(_ edges: [UInt32]) throws -> UInt64 {
    try withBuffer(edges) { p, n in
        try scalar(UInt64(0)) { rm_cgt_green_graph_value(p, n, $0, $1) }
    }
}

// MARK: - Wythoff's game

public func wythoffPair(_ k: UInt64) throws -> Pair {
    let r = try scalar(rm_cgt_pair()) { rm_cgt_wythoff_pair(k, $0, $1) }
    return Pair(found: r.found != 0, a: r.a, b: r.b)
}

public func isWythoffPPosition(_ a: UInt64, _ b: UInt64) throws -> Bool {
    try scalar(Int32(0)) { rm_cgt_is_wythoff_p_position(a, b, $0, $1) } != 0
}

public func wythoffWinningMove(_ a: UInt64, _ b: UInt64) throws -> Pair {
    let r = try scalar(rm_cgt_pair()) { rm_cgt_wythoff_winning_move(a, b, $0, $1) }
    return Pair(found: r.found != 0, a: r.a, b: r.b)
}

// MARK: - Thermographs

private func wall<T>(_ field: T, _ length: Int) -> [WallPoint] {
    let stride = MemoryLayout<rm_cgt_dyadic>.stride
    return withUnsafeBytes(of: field) { raw in
        (0..<min(length, Int(RM_CGT_MAX_POINTS))).map { i in
            WallPoint(
                temperature: Dyadic(raw.load(fromByteOffset: 2 * i * stride, as: rm_cgt_dyadic.self)),
                value: Dyadic(raw.load(fromByteOffset: (2 * i + 1) * stride, as: rm_cgt_dyadic.self)))
        }
    }
}

public func thermographOfNumber(_ x: Dyadic) throws -> Thermograph {
    var c = x.c
    let r = try scalar(rm_cgt_thermograph()) { out, detail in
        withUnsafePointer(to: &c) { rm_cgt_thermograph_of_number($0, out, detail) }
    }
    return Thermograph(
        mast: Dyadic(r.mast), temperature: Dyadic(r.temperature),
        left: wall(r.left, r.left_len), right: wall(r.right, r.right_len))
}

// MARK: - Library information

public func errorKind(_ code: Int32) -> CgtErrorKind {
    CgtErrorKind(rawValue: rm_cgt_error_kind(code)) ?? .unknownError
}

public func errorKindName(_ code: Int32) -> String {
    String(cString: rm_cgt_error_kind_name(code))
}

public func version() -> String {
    String(cString: rm_cgt_version())
}
