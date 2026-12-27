// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathRounding",
    products: [
        .library(name: "RiceMathRounding", targets: ["RiceMathRounding"]),
        .executable(name: "RiceMathRoundingExample", targets: ["RiceMathRoundingExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathRounding", path: "Sources/CRiceMathRounding"),
        .target(name: "RiceMathRounding", dependencies: ["CRiceMathRounding"]),
        .executableTarget(name: "RiceMathRoundingExample", dependencies: ["RiceMathRounding"]),
        .testTarget(
            name: "RiceMathRoundingTests",
            dependencies: ["RiceMathRounding"],
            path: "tests/RiceMathRoundingTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
