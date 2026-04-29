// swift-tools-version: 5.10
import PackageDescription

let package = Package(
    name: "ComputerUseHelper",
    platforms: [
        .macOS("15.0")
    ],
    products: [
        .executable(name: "ComputerUseHelper", targets: ["ComputerUseHelper"])
    ],
    targets: [
        .executableTarget(
            name: "ComputerUseHelper"
        )
    ]
)
