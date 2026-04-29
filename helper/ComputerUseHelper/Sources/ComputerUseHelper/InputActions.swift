import AppKit
import ApplicationServices
import CoreGraphics
import Foundation

func typeText(target: TargetSpec?, text: String) throws -> ActionResult {
    let element = try target.flatMap { try resolveElement(target: $0) }
    if let target {
        _ = try focus(target: target)
    }
    if let element = element ?? focusedElement(), appendValue(text, to: element) {
        return ActionResult(action: "type_text", target: target?.refId, method: "accessibility-attribute")
    }
    if pasteText(text) {
        return ActionResult(action: "type_text", target: target?.refId, method: "pasteboard-cg-event")
    }
    for scalar in text.unicodeScalars {
        postUnicodeScalar(scalar)
    }
    return ActionResult(action: "type_text", target: target?.refId, method: "cg-event")
}

func pressKey(key: String, phase: String) throws -> ActionResult {
    let parsed = try parseKeyCombo(key)
    switch phase {
    case "down": postKey(code: parsed.code, flags: parsed.flags, down: true)
    case "up": postKey(code: parsed.code, flags: parsed.flags, down: false)
    default:
        postKey(code: parsed.code, flags: parsed.flags, down: true)
        postKey(code: parsed.code, flags: parsed.flags, down: false)
    }
    return ActionResult(action: "press_key", target: nil, method: "cg-event")
}

func drag(start: TargetSpec, end: TargetSpec, durationMs: UInt64?, steps: UInt16?) throws -> ActionResult {
    let startPoint = try targetPoint(start)
    let endPoint = try targetPoint(end)
    let stepCount = max(Int(steps ?? 20), 2)
    postMouse(type: .leftMouseDown, point: startPoint, button: .left)
    for step in 1...stepCount {
        postMouse(type: .leftMouseDragged, point: dragPoint(startPoint, endPoint, step, stepCount), button: .left)
        if let durationMs {
            Thread.sleep(forTimeInterval: Double(durationMs) / Double(stepCount) / 1000.0)
        }
    }
    postMouse(type: .leftMouseUp, point: endPoint, button: .left)
    return ActionResult(action: "drag", target: start.refId, method: "cg-event")
}

private func dragPoint(_ start: Point, _ end: Point, _ step: Int, _ steps: Int) -> Point {
    let ratio = Double(step) / Double(steps)
    return Point(x: start.x + (end.x - start.x) * ratio, y: start.y + (end.y - start.y) * ratio)
}

private func appendValue(_ text: String, to element: AXUIElement) -> Bool {
    let selected = AXUIElementSetAttributeValue(element, kAXSelectedTextAttribute as CFString, text as CFTypeRef)
    if selected == .success { return true }
    let current = readableValue(element) ?? ""
    let result = AXUIElementSetAttributeValue(element, kAXValueAttribute as CFString, (current + text) as CFTypeRef)
    return result == .success
}

private func pasteText(_ text: String) -> Bool {
    let pasteboard = NSPasteboard.general
    let previous = pasteboard.string(forType: .string)
    pasteboard.clearContents()
    guard pasteboard.setString(text, forType: .string) else { return false }
    postKey(code: 9, flags: .maskCommand, down: true)
    postKey(code: 9, flags: .maskCommand, down: false)
    Thread.sleep(forTimeInterval: 0.05)
    pasteboard.clearContents()
    if let previous { pasteboard.setString(previous, forType: .string) }
    return true
}
