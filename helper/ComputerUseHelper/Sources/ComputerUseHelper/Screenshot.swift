import AppKit
import CoreGraphics
import CoreText
import Foundation
import ImageIO
import ScreenCaptureKit
import UniformTypeIdentifiers

func captureScreenshot(
    path requestedPath: String?,
    annotate: Bool = false,
    app: NSRunningApplication?,
    annotations: [ScreenshotAnnotation] = []
) throws -> ScreenshotInfo {
    guard #available(macOS 15.2, *) else {
        throw ErrorBody(code: "helper_unavailable", message: "ScreenCaptureKit screenshots require macOS 15.2 or newer")
    }
    if annotate && annotations.isEmpty {
        throw ErrorBody(code: "stale_ref", message: "No screenshot annotations were available; run `computer-use snapshot` first.")
    }
    let path = requestedPath ?? defaultScreenshotPath()
    let rect = captureRect(for: app)
    let captured = try captureImage(rect: rect)
    let rendered = annotate
        ? try annotatedImage(image: captured, captureRect: rect, annotations: annotations)
        : (image: captured, count: 0)
    try writePNG(image: rendered.image, path: path)
    return ScreenshotInfo(
        path: path,
        width: UInt32(rendered.image.width),
        height: UInt32(rendered.image.height),
        scale: displayScale(),
        annotated: annotate,
        annotationCount: rendered.count
    )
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
    if CGImageDestinationFinalize(destination) == false {
        throw ErrorBody(code: "helper_unavailable", message: "Could not write PNG: \(path)")
    }
}

private func annotatedImage(
    image: CGImage,
    captureRect: CGRect,
    annotations: [ScreenshotAnnotation]
) throws -> (image: CGImage, count: Int) {
    let colorSpace = CGColorSpaceCreateDeviceRGB()
    guard let context = CGContext(
        data: nil,
        width: image.width,
        height: image.height,
        bitsPerComponent: 8,
        bytesPerRow: 0,
        space: colorSpace,
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
    ) else {
        throw ErrorBody(code: "helper_unavailable", message: "Could not create annotation drawing context")
    }
    let canvas = CGRect(x: 0, y: 0, width: image.width, height: image.height)
    context.draw(image, in: canvas)
    var count = 0
    for (index, annotation) in annotations.enumerated() {
        if drawAnnotation(annotation, index: index, captureRect: captureRect, image: image, context: context) {
            count += 1
        }
    }
    guard let annotated = context.makeImage() else {
        throw ErrorBody(code: "helper_unavailable", message: "Could not finalize annotated screenshot")
    }
    return (image: annotated, count: count)
}

private func drawAnnotation(
    _ annotation: ScreenshotAnnotation,
    index: Int,
    captureRect: CGRect,
    image: CGImage,
    context: CGContext
) -> Bool {
    let rect = imageRect(frame: annotation.frame, captureRect: captureRect, image: image)
    guard rect.isNull == false, rect.width >= 2, rect.height >= 2 else { return false }
    let color = annotationColor(index)
    context.setStrokeColor(color.cgColor)
    context.setLineWidth(max(2.0, CGFloat(min(image.width, image.height)) / 300.0))
    context.stroke(rect)
    drawLabel(annotation.label, at: rect, color: color, image: image, context: context)
    return true
}

private func imageRect(frame: Frame, captureRect: CGRect, image: CGImage) -> CGRect {
    let scaleX = CGFloat(image.width) / max(captureRect.width, 1)
    let scaleY = CGFloat(image.height) / max(captureRect.height, 1)
    let x = CGFloat(frame.x - captureRect.origin.x) * scaleX
    let yFromTop = CGFloat(frame.y - captureRect.origin.y) * scaleY
    let width = CGFloat(frame.width) * scaleX
    let height = CGFloat(frame.height) * scaleY
    let rect = CGRect(x: x, y: CGFloat(image.height) - yFromTop - height, width: width, height: height)
    return rect.intersection(CGRect(x: 0, y: 0, width: image.width, height: image.height))
}

private func drawLabel(_ label: String, at rect: CGRect, color: NSColor, image: CGImage, context: CGContext) {
    let fontSize = max(11.0, min(18.0, Double(image.width) / 100.0))
    let text = String(label.prefix(48))
    let attributes: [NSAttributedString.Key: Any] = [
        .font: NSFont.monospacedSystemFont(ofSize: fontSize, weight: .semibold),
        .foregroundColor: NSColor.white
    ]
    let attributed = NSAttributedString(string: text, attributes: attributes)
    let line = CTLineCreateWithAttributedString(attributed)
    let bounds = CTLineGetBoundsWithOptions(line, .useOpticalBounds)
    let labelWidth = min(max(bounds.width + 8.0, 28.0), CGFloat(image.width) - 2.0)
    let labelHeight = CGFloat(fontSize + 8.0)
    let labelX = min(max(rect.minX, 1.0), CGFloat(image.width) - labelWidth - 1.0)
    let preferredY = rect.maxY + 2.0
    let labelY = preferredY + labelHeight < CGFloat(image.height)
        ? preferredY
        : max(rect.minY - labelHeight - 2.0, 1.0)
    let background = CGRect(x: labelX, y: labelY, width: labelWidth, height: labelHeight)
    context.setFillColor(color.withAlphaComponent(0.85).cgColor)
    context.fill(background)
    context.textMatrix = .identity
    context.textPosition = CGPoint(x: background.minX + 4.0, y: background.minY + 4.0)
    CTLineDraw(line, context)
}

private func annotationColor(_ index: Int) -> NSColor {
    NSColor(calibratedHue: CGFloat((index * 47) % 360) / 360.0, saturation: 0.85, brightness: 0.95, alpha: 1.0)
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
