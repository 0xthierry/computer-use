import CoreGraphics
import Foundation

func mouse(action: MouseRequest) throws -> ActionResult {
    switch action.kind {
    case "move": CGWarpMouseCursorPosition(CGPoint(x: action.x ?? 0, y: action.y ?? 0))
    case "down": postMouse(type: mouseDownType(action.button), point: currentMousePoint(action), button: cgButton(action.button))
    case "up": postMouse(type: mouseUpType(action.button), point: currentMousePoint(action), button: cgButton(action.button))
    case "click": try postClick(point: Point(x: action.x ?? 0, y: action.y ?? 0), button: action.button ?? "left", count: action.count ?? 1)
    case "wheel": postWheel(dx: action.dx ?? 0, dy: action.dy ?? 0)
    default: throw ErrorBody(code: "invalid_arguments", message: "unknown mouse action: \(action.kind)")
    }
    return ActionResult(action: "mouse", target: nil, method: "cg-event")
}

func targetPoint(_ target: TargetSpec) throws -> Point {
    if let point = target.point { return point }
    if let frame = target.frame ?? target.locator?.frame { return frame.center }
    throw ErrorBody(code: "stale_ref", message: "Target has no usable point")
}

func postClick(point: Point, button: String, count: UInt8) throws {
    let cgButton = cgButton(button)
    for _ in 0..<max(Int(count), 1) {
        postMouse(type: mouseDownType(button), point: point, button: cgButton)
        postMouse(type: mouseUpType(button), point: point, button: cgButton)
    }
}


func postScroll(direction: String, amount: Double) {
    let units = Int32(max(abs(amount) * 8.0, 1.0))
    switch direction {
    case "up": postWheel(dx: 0, dy: Double(units))
    case "down": postWheel(dx: 0, dy: Double(-units))
    case "left": postWheel(dx: Double(units), dy: 0)
    default: postWheel(dx: Double(-units), dy: 0)
    }
}

func cgButton(_ button: String?) -> CGMouseButton {
    switch button {
    case "right": return .right
    case "middle": return .center
    default: return .left
    }
}

func mouseDownType(_ button: String?) -> CGEventType {
    button == "right" ? .rightMouseDown : .leftMouseDown
}

func mouseUpType(_ button: String?) -> CGEventType {
    button == "right" ? .rightMouseUp : .leftMouseUp
}

func currentMousePoint(_ action: MouseRequest) -> Point {
    Point(x: action.x ?? 0, y: action.y ?? 0)
}
