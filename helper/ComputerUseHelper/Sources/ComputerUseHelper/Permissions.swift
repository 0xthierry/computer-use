import ApplicationServices
import CoreGraphics
import Foundation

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

func requestPermission(_ permission: String) -> PermissionStatus {
    switch permission {
    case "accessibility":
        return permissionStatus(prompt: true)
    case "screen_recording", "screen-recording":
        _ = CGRequestScreenCaptureAccess()
        return permissionStatus(prompt: false)
    default:
        return permissionStatus(prompt: false)
    }
}
