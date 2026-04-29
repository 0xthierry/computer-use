import AppKit
import ApplicationServices
import CoreGraphics
import Foundation

struct StandardResponse<T: Encodable>: Encodable {
    let success: Bool
    let data: T?
    let error: ErrorBody?
}

struct ErrorBody: Encodable {
    let code: String
    let message: String
}

struct PermissionStatus: Encodable {
    let accessibilityTrusted: Bool
    let screenCapturePreflight: Bool
}

func printJSON<T: Encodable>(_ value: T) {
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
    do {
        let data = try encoder.encode(value)
        FileHandle.standardOutput.write(data)
        FileHandle.standardOutput.write(Data("\n".utf8))
    } catch {
        fputs("{\"success\":false,\"error\":{\"code\":\"encode_error\",\"message\":\"", stderr)
        fputs(error.localizedDescription, stderr)
        fputs("\"}}\n", stderr)
    }
}

func permissionStatus(prompt: Bool) -> PermissionStatus {
    let accessibilityTrusted: Bool
    if prompt {
        accessibilityTrusted = AXIsProcessTrustedWithOptions([
            kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String: true
        ] as CFDictionary)
    } else {
        accessibilityTrusted = AXIsProcessTrusted()
    }

    return PermissionStatus(
        accessibilityTrusted: accessibilityTrusted,
        screenCapturePreflight: CGPreflightScreenCaptureAccess()
    )
}

let args = Array(CommandLine.arguments.dropFirst())
let command = args.first ?? "status"

switch command {
case "status", "permissions":
    let status = permissionStatus(prompt: args.contains("--prompt"))
    printJSON(StandardResponse(success: true, data: status, error: Optional<ErrorBody>.none))
case "request-screen-capture":
    let granted = CGRequestScreenCaptureAccess()
    printJSON(StandardResponse(success: true, data: ["screenCaptureGranted": granted], error: Optional<ErrorBody>.none))
default:
    printJSON(StandardResponse<[String: String]>(
        success: false,
        data: nil,
        error: ErrorBody(code: "unknown_command", message: "Unknown helper command: \(command)")
    ))
    exit(64)
}
