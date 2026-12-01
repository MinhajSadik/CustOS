// swift-tools-version: 6.2
import PackageDescription

let package = Package(
    name: "Custos",
    platforms: [
        .macOS(.v26)
    ],
    products: [
        .executable(name: "Custos", targets: ["CustosApp"])
    ],
    targets: [
        .target(name: "CustosCore"),
        .target(name: "CustosPlatformMac", dependencies: ["CustosCore"]),
        .target(name: "CustosInventory", dependencies: ["CustosCore"]),
        .target(name: "CustosCleanup", dependencies: ["CustosCore"]),
        .target(
            name: "CustosSession",
            dependencies: ["CustosCore", "CustosPlatformMac", "CustosInventory", "CustosCleanup"]
        ),
        .executableTarget(
            name: "CustosApp",
            dependencies: ["CustosCore", "CustosCleanup", "CustosSession"]
        ),
        .testTarget(
            name: "CustosTests",
            dependencies: [
                "CustosCore",
                "CustosPlatformMac",
                "CustosInventory",
                "CustosCleanup",
                "CustosSession",
            ]
        ),
    ],
    swiftLanguageModes: [.v6]
)
