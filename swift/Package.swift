// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathPauli",
    products: [
        .library(name: "RiceMathPauli", targets: ["RiceMathPauli"]),
        .executable(name: "RiceMathPauliExample", targets: ["RiceMathPauliExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathPauli", path: "Sources/CRiceMathPauli"),
        .target(name: "RiceMathPauli", dependencies: ["CRiceMathPauli"]),
        .executableTarget(name: "RiceMathPauliExample", dependencies: ["RiceMathPauli"]),
        .testTarget(
            name: "RiceMathPauliTests",
            dependencies: ["RiceMathPauli"],
            path: "tests/RiceMathPauliTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
