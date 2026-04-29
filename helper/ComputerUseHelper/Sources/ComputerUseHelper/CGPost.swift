import CoreGraphics
import Foundation

func postMouse(type: CGEventType, point: Point, button: CGMouseButton) {
    let cgPoint = CGPoint(x: point.x, y: point.y)
    CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: cgPoint, mouseButton: button)?.post(tap: .cghidEventTap)
}

func postUnicodeScalar(_ scalar: UnicodeScalar) {
    var value = UniChar(scalar.value)
    let down = CGEvent(keyboardEventSource: nil, virtualKey: 0, keyDown: true)
    down?.keyboardSetUnicodeString(stringLength: 1, unicodeString: &value)
    down?.post(tap: .cghidEventTap)
    let up = CGEvent(keyboardEventSource: nil, virtualKey: 0, keyDown: false)
    up?.keyboardSetUnicodeString(stringLength: 1, unicodeString: &value)
    up?.post(tap: .cghidEventTap)
}

func postKey(code: CGKeyCode, flags: CGEventFlags, down: Bool) {
    let event = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down)
    event?.flags = flags
    event?.post(tap: .cghidEventTap)
}

func postWheel(dx: Double, dy: Double) {
    CGEvent(
        scrollWheelEvent2Source: nil,
        units: .line,
        wheelCount: 2,
        wheel1: Int32(dy),
        wheel2: Int32(dx),
        wheel3: 0
    )?.post(tap: .cghidEventTap)
}
