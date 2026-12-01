import SwiftUI

struct BytesView: View {
    let logical: UInt64
    var body: some View { Text("Logical bytes \(logical)") }
}

let values: [UInt64] = [2, 3, 8]
let result = values.withUnsafeBufferPointer { buffer in
    fixture_sum(buffer.baseAddress, UInt32(buffer.count))
}
precondition(result.logical == 13)
_ = BytesView(logical: result.logical)
print("C ABI sum", result.logical)
