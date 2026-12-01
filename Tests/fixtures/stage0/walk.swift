import Foundation

let root = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
let keys: [URLResourceKey] = [.isRegularFileKey, .fileSizeKey]
var incomplete = false
let walk = FileManager.default.enumerator(at: root, includingPropertiesForKeys: keys,
    options: [], errorHandler: { _, _ in incomplete = true; return false })!
var files = 0
var logical = 0
for case let url as URL in walk {
    let metadata = try url.resourceValues(forKeys: Set(keys))
    if metadata.isRegularFile == true {
        files += 1
        logical += metadata.fileSize!
    }
}
precondition(!incomplete)
print(files, logical)
