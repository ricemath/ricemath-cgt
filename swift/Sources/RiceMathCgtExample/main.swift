import RiceMathCgt

let move = try nimWinningMove([3, 4, 5])
print("heap \(move.heap): \(move.size)")
print(try octalGrundy("0.77", count: 6).map(String.init).joined(separator: " "))
print(try signExpansion(Dyadic(num: 3, exp: 1)).map(String.init).joined(separator: " "))
do {
    _ = try nimInverse(0)
} catch let error as CgtError {
    print("\(error.kind.name) \(error.field): \(error.reason)")
}
