// swift-tools-version: 6.2
import PackageDescription

let package = Package(
    name: "CustosMac",
    platforms: [
        .macOS(.v26)
    ],
    products: [
        .executable(name: "Custos", targets: ["Custos"])
    ],
    targets: [
        .binaryTarget(name: "CustosCoreFFI", path: "Frameworks/CustosCoreFFI.xcframework"),
        .target(
            name: "CustosBridge",
            dependencies: ["CustosCoreFFI"],
            linkerSettings: [.linkedLibrary("iconv")]
        ),
        .executableTarget(name: "Custos", dependencies: ["CustosBridge"]),
        .testTarget(name: "CustosBridgeTests", dependencies: ["CustosBridge"]),
        .testTarget(name: "CustosAppTests", dependencies: ["Custos", "CustosBridge"]),
    ],
    swiftLanguageModes: [.v6]
)
