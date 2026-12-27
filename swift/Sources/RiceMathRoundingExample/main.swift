import RiceMathRounding

print(try roundDecimals(2.5, decimals: 0))
print(try writeFixed(2.675, decimals: 2, mode: .halfUp, reading: .shortest))
do {
    _ = try divideRounded(1, 0)
} catch let error as RoundingError {
    print("\(error.kind): \(error.argument)")
}
