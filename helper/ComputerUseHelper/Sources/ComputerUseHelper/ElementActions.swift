import AppKit
import ApplicationServices
import Foundation

func click(target: TargetSpec, button: String, count: UInt8) throws -> ActionResult {
    if button == "left",
       count == 1,
       let element = try resolveElement(target: target),
       actionNames(element).contains(kAXPressAction as String) {
        let result = AXUIElementPerformAction(element, kAXPressAction as CFString)
        if result == .success {
            return ActionResult(action: "click", target: target.refId, method: "accessibility-action")
        }
    }
    try postClick(point: targetPoint(target), button: button, count: count)
    return ActionResult(action: "click", target: target.refId, method: "cg-event")
}

func focus(target: TargetSpec) throws -> ActionResult {
    guard let element = try resolveElement(target: target) else {
        throw ErrorBody(code: "stale_ref", message: "Could not resolve target element")
    }
    let result = AXUIElementSetAttributeValue(element, kAXFocusedAttribute as CFString, kCFBooleanTrue)
    if result != .success {
        _ = AXUIElementPerformAction(element, kAXRaiseAction as CFString)
    }
    return ActionResult(action: "focus", target: target.refId, method: "accessibility-attribute")
}

func setValue(target: TargetSpec, value: String) throws -> ActionResult {
    guard let element = try resolveElement(target: target) else {
        throw ErrorBody(code: "stale_ref", message: "Could not resolve target element")
    }
    let result = AXUIElementSetAttributeValue(element, kAXValueAttribute as CFString, value as CFTypeRef)
    if result != .success {
        throw ErrorBody(code: "helper_unavailable", message: "AXValue is not settable for target")
    }
    return ActionResult(action: "set_value", target: target.refId, method: "accessibility-attribute")
}

func scroll(target: TargetSpec?, direction: String, amount: Double) throws -> ActionResult {
    if let target,
       let element = try resolveElement(target: target),
       performScrollAction(element, direction: direction, amount: amount) {
        return ActionResult(action: "scroll", target: target.refId, method: "accessibility-action")
    }
    postScroll(direction: direction, amount: amount)
    return ActionResult(action: "scroll", target: target?.refId, method: "cg-event")
}

func scrollIntoView(target: TargetSpec) throws -> ActionResult {
    guard let element = try resolveElement(target: target) else {
        throw ErrorBody(code: "stale_ref", message: "Could not resolve target element")
    }
    let result = AXUIElementPerformAction(element, "AXScrollToVisible" as CFString)
    if result != .success {
        throw ErrorBody(code: "helper_unavailable", message: "AXScrollToVisible failed")
    }
    return ActionResult(action: "scrollintoview", target: target.refId, method: "accessibility-action")
}

func performAction(target: TargetSpec, action: String) throws -> ActionResult {
    guard let element = try resolveElement(target: target) else {
        throw ErrorBody(code: "stale_ref", message: "Could not resolve target element")
    }
    let result = AXUIElementPerformAction(element, action as CFString)
    if result == .success {
        return ActionResult(action: action, target: target.refId, method: "accessibility-action")
    }
    if action == kAXRaiseAction as String, raiseFallback(target: target, element: element) {
        return ActionResult(action: action, target: target.refId, method: "application-activate")
    }
    throw ErrorBody(code: "helper_unavailable", message: "AX action failed: \(action)")
}

func availableActions(target: TargetSpec) throws -> [String] {
    guard let element = try resolveElement(target: target) else {
        throw ErrorBody(code: "stale_ref", message: "Could not resolve target element")
    }
    return actionNames(element)
}

private func raiseFallback(target: TargetSpec, element: AXUIElement) -> Bool {
    guard let pid = target.locator?.pid,
          let app = NSRunningApplication(processIdentifier: pid) else {
        return false
    }
    let appElement = AXUIElementCreateApplication(pid)
    _ = AXUIElementSetAttributeValue(appElement, kAXMainWindowAttribute as CFString, element)
    _ = AXUIElementSetAttributeValue(appElement, kAXFocusedWindowAttribute as CFString, element)
    return app.activate(options: []) || app.isActive
}

private func performScrollAction(_ element: AXUIElement, direction: String, amount: Double) -> Bool {
    let action = "AXScroll\(direction.capitalized)ByPage"
    let repetitions = max(Int(amount.rounded()), 1)
    for _ in 0..<repetitions {
        if AXUIElementPerformAction(element, action as CFString) != .success {
            return false
        }
    }
    return true
}
