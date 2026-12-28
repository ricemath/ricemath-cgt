// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathCgt",
    products: [
        .library(name: "RiceMathCgt", targets: ["RiceMathCgt"]),
        .executable(name: "RiceMathCgtExample", targets: ["RiceMathCgtExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathCgt", path: "Sources/CRiceMathCgt"),
        .target(name: "RiceMathCgt", dependencies: ["CRiceMathCgt"]),
        .executableTarget(name: "RiceMathCgtExample", dependencies: ["RiceMathCgt"]),
        .testTarget(
            name: "RiceMathCgtTests",
            dependencies: ["RiceMathCgt"],
            path: "tests/RiceMathCgtTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
