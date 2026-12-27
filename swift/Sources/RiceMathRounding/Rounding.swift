import CRiceMathRounding

/// The rounding rule. The raw value is the code of the C library.
public enum RoundingMode: Int32, Sendable, CaseIterable {
    /// Nearest; ties go to even.
    case halfEven = 0
    /// Nearest; ties go away from zero.
    case halfUp
    /// Nearest; ties go toward zero.
    case halfDown
    /// Away from zero.
    case up
    /// Toward zero.
    case down
    /// Toward positive infinity.
    case ceiling
    /// Toward negative infinity.
    case floor
}

/// The decimal reading of a binary float.
public enum RoundingReading: Int32, Sendable, CaseIterable {
    /// The exact binary value.
    case exact = 0
    /// The shortest decimal text that gives the same float.
    case shortest
}

/// The kind of a rounding error.
public enum RoundingErrorKind: Sendable, Equatable {
    /// Invalid input.
    case input
    /// Short output buffer.
    case length
    /// The result does not fit.
    case overflow
    /// A required pointer is null.
    case null
    /// Internal library or binding failure.
    case `internal`
}

/// The error of a rounding call. It holds the fields of the C error detail.
public struct RoundingError: Error, Sendable, CustomStringConvertible {
    /// The error kind.
    public let kind: RoundingErrorKind
    /// The bad argument, or the function whose result overflowed.
    public let argument: String
    /// The reason in plain words.
    public let reason: String

    /// Text of the error.
    public var description: String { "\(kind): \(argument): \(reason)" }
}

private func text<T>(_ field: T) -> String {
    withUnsafeBytes(of: field) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

private func failure(_ detail: rm_rounding_detail) -> RoundingError {
    let kind: RoundingErrorKind
    switch detail.kind {
    case 1: kind = .input
    case 2: kind = .length
    case 3: kind = .overflow
    case 4: kind = .null
    default: kind = .internal
    }
    return RoundingError(kind: kind, argument: text(detail.argument), reason: text(detail.reason))
}

private func count(_ value: Int, _ name: String) throws -> UInt32 {
    guard let count = UInt32(exactly: value) else {
        throw RoundingError(kind: .input, argument: name, reason: "must be an unsigned 32-bit count")
    }
    return count
}

private func scalar<T>(_ call: (UnsafeMutablePointer<T>, UnsafeMutablePointer<rm_rounding_detail>) -> Int32,
                       start: T) throws -> T {
    var out = start
    var detail = rm_rounding_detail()
    if call(&out, &detail) != 0 { throw failure(detail) }
    return out
}

private typealias TextCall = (UnsafeMutablePointer<UInt8>?, Int,
                              UnsafeMutablePointer<Int>, UnsafeMutablePointer<rm_rounding_detail>) -> Int32

private func write(_ call: TextCall) throws -> String {
    var detail = rm_rounding_detail()
    var needed = 0
    if call(nil, 0, &needed, &detail) != 0 { throw failure(detail) }
    var buffer = [UInt8](repeating: 0, count: max(1, needed))
    let capacity = buffer.count
    let status = buffer.withUnsafeMutableBufferPointer { call($0.baseAddress, capacity, &needed, &detail) }
    if status != 0 { throw failure(detail) }
    return String(decoding: buffer.prefix(needed), as: UTF8.self)
}

/// Round to a count of decimal places from -1100 to 1100.
public func roundDecimals(_ x: Double, decimals: Int32, mode: RoundingMode = .halfEven,
                          reading: RoundingReading = .exact) throws -> Double {
    try scalar({ rm_rounding_round_decimals(x, decimals, mode.rawValue, reading.rawValue, $0, $1) }, start: 0.0)
}

/// Round a `Float` to a count of decimal places from -1100 to 1100.
public func roundDecimals(_ x: Float, decimals: Int32, mode: RoundingMode = .halfEven,
                          reading: RoundingReading = .exact) throws -> Float {
    try scalar({ rm_rounding_round_decimals_f32(x, decimals, mode.rawValue, reading.rawValue, $0, $1) }, start: 0.0)
}

/// Round to a count of significant figures from 1 to 4294967295.
public func roundSignificant(_ x: Double, figures: Int, mode: RoundingMode = .halfEven,
                             reading: RoundingReading = .exact) throws -> Double {
    let figures = try count(figures, "figures")
    return try scalar({ rm_rounding_round_significant(x, figures, mode.rawValue, reading.rawValue, $0, $1) }, start: 0.0)
}

/// Round a `Float` to a count of significant figures from 1 to 4294967295.
public func roundSignificant(_ x: Float, figures: Int, mode: RoundingMode = .halfEven,
                             reading: RoundingReading = .exact) throws -> Float {
    let figures = try count(figures, "figures")
    return try scalar({ rm_rounding_round_significant_f32(x, figures, mode.rawValue, reading.rawValue, $0, $1) }, start: 0.0)
}

/// Round to the nearest multiple of a step greater than zero.
public func roundToMultiple(_ x: Double, step: Double, mode: RoundingMode = .halfEven,
                            reading: RoundingReading = .exact) throws -> Double {
    try scalar({ rm_rounding_round_to_multiple(x, step, mode.rawValue, reading.rawValue, $0, $1) }, start: 0.0)
}

/// Round a `Float` to the nearest multiple of a step greater than zero.
public func roundToMultiple(_ x: Float, step: Float, mode: RoundingMode = .halfEven,
                            reading: RoundingReading = .exact) throws -> Float {
    try scalar({ rm_rounding_round_to_multiple_f32(x, step, mode.rawValue, reading.rawValue, $0, $1) }, start: 0.0)
}

/// Write fixed decimal text with 0 to 1100 decimals.
public func writeFixed(_ x: Double, decimals: Int, mode: RoundingMode = .halfEven,
                       reading: RoundingReading = .exact) throws -> String {
    let decimals = try count(decimals, "decimals")
    return try write { rm_rounding_write_fixed(x, decimals, mode.rawValue, reading.rawValue, $0, $1, $2, $3) }
}

/// Write fixed decimal text of a `Float` with 0 to 1100 decimals.
public func writeFixed(_ x: Float, decimals: Int, mode: RoundingMode = .halfEven,
                       reading: RoundingReading = .exact) throws -> String {
    let decimals = try count(decimals, "decimals")
    return try write { rm_rounding_write_fixed_f32(x, decimals, mode.rawValue, reading.rawValue, $0, $1, $2, $3) }
}

/// Write scientific text such as `1.23e3` with 0 to 1100 decimals.
public func writeScientific(_ x: Double, decimals: Int, mode: RoundingMode = .halfEven,
                            reading: RoundingReading = .exact) throws -> String {
    let decimals = try count(decimals, "decimals")
    return try write { rm_rounding_write_scientific(x, decimals, mode.rawValue, reading.rawValue, $0, $1, $2, $3) }
}

/// Write scientific text of a `Float` with 0 to 1100 decimals.
public func writeScientific(_ x: Float, decimals: Int, mode: RoundingMode = .halfEven,
                            reading: RoundingReading = .exact) throws -> String {
    let decimals = try count(decimals, "decimals")
    return try write { rm_rounding_write_scientific_f32(x, decimals, mode.rawValue, reading.rawValue, $0, $1, $2, $3) }
}

/// Divide two whole numbers and round the quotient to a whole number.
public func divideRounded(_ a: Int64, _ b: Int64, mode: RoundingMode = .halfEven) throws -> Int64 {
    try scalar({ rm_rounding_divide_rounded(a, b, mode.rawValue, $0, $1) }, start: Int64(0))
}
