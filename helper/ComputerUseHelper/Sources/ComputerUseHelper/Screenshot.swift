import AppKit
import CoreGraphics
import Foundation
import ImageIO
import ScreenCaptureKit
import UniformTypeIdentifiers

func captureScreenshot(path requestedPath: String?, app: NSRunningApplication?) throws -> ScreenshotInfo {
    guard #available(macOS 15.2, *) else {
        throw ErrorBody(code: "helper_unavailable", message: "ScreenCaptureKit screenshots require macOS 15.2 or newer")
    }
    let path = requestedPath ?? defaultScreenshotPath()
    let rect = captureRect(for: app)
    let image = try captureImage(rect: rect)
    try writePNG(image: image, path: path)
    return ScreenshotInfo(path: path, width: UInt32(image.width), height: UInt32(image.height), scale: displayScale())
}

func captureRect(for app: NSRunningApplication?) -> CGRect {
    if let app,
       AXIsProcessTrusted(),
       let root = try? rootWindow(for: app, title: nil),
       let frame = elementFrame(root) {
        return CGRect(x: frame.x, y: frame.y, width: frame.width, height: frame.height)
    }
    return NSScreen.main?.frame ?? CGRect(x: 0, y: 0, width: 1, height: 1)
}

@available(macOS 15.2, *)
private func captureImage(rect: CGRect) throws -> CGImage {
    let semaphore = DispatchSemaphore(value: 0)
    var resultImage: CGImage?
    var resultError: Error?
    SCScreenshotManager.captureImage(in: rect) { image, error in
        resultImage = image
        resultError = error
        semaphore.signal()
    }
    _ = semaphore.wait(timeout: .now() + 10)
    if let resultImage {
        return resultImage
    }
    if let resultError {
        throw resultError
    }
    throw ErrorBody(code: "permission_denied", message: "ScreenCaptureKit did not return an image")
}

private func writePNG(image: CGImage, path: String) throws {
    let url = URL(fileURLWithPath: path)
    try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
    guard let destination = CGImageDestinationCreateWithURL(url as CFURL, UTType.png.identifier as CFString, 1, nil) else {
        throw ErrorBody(code: "helper_unavailable", message: "Could not create PNG destination: \(path)")
    }
    CGImageDestinationAddImage(destination, image, nil)
    if !CGImageDestinationFinalize(destination) {
        throw ErrorBody(code: "helper_unavailable", message: "Could not write PNG: \(path)")
    }
}

private func defaultScreenshotPath() -> String {
    let millis = Int(Date().timeIntervalSince1970 * 1000)
    return URL(fileURLWithPath: NSTemporaryDirectory())
        .appendingPathComponent("computer-use")
        .appendingPathComponent("screenshot-\(millis).png")
        .path
}

private func displayScale() -> Double {
    Double(NSScreen.main?.backingScaleFactor ?? 1.0)
}
