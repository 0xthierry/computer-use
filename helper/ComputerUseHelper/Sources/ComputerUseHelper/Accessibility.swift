import AppKit
import ApplicationServices
import Foundation

func resolveElement(target: TargetSpec) throws -> AXUIElement? {
    guard let locator = target.locator else { return nil }
    let app = AXUIElementCreateApplication(locator.pid)
    for root in rootCandidates(app: app) {
        guard let element = element(at: locator.path, under: root), locatorMatches(element, locator: locator) else {
            continue
        }
        return element
    }
    return nil
}

private func element(at path: [Int], under root: AXUIElement) -> AXUIElement? {
    var element = root
    for index in path {
        let children = childElements(element)
        guard index >= 0 && index < children.count else { return nil }
        element = children[index]
    }
    return element
}

private func rootCandidates(app: AXUIElement) -> [AXUIElement] {
    var candidates: [AXUIElement] = []
    if let focused = axElement(app, kAXFocusedWindowAttribute) { candidates.append(focused) }
    if let main = axElement(app, kAXMainWindowAttribute) { candidates.append(main) }
    candidates.append(contentsOf: windows(app))
    candidates.append(app)
    return candidates
}

private func locatorMatches(_ element: AXUIElement, locator: ElementLocator) -> Bool {
    if let expectedRole = locator.role, stringAttribute(element, kAXRoleAttribute) != expectedRole {
        return false
    }
    if let expectedName = locator.name {
        let actualName = firstStringAttribute(element, [kAXTitleAttribute, kAXDescriptionAttribute, "AXLabel"])
        if actualName != expectedName { return false }
    }
    if locator.path.isEmpty,
       let expectedFrame = locator.frame,
       let actualFrame = elementFrame(element),
       framesApproximatelyEqual(actualFrame, expectedFrame, tolerance: 24.0) == false {
        return false
    }
    return true
}

private func framesApproximatelyEqual(_ actual: Frame, _ expected: Frame, tolerance: Double) -> Bool {
    abs(actual.x - expected.x) <= tolerance
        && abs(actual.y - expected.y) <= tolerance
        && abs(actual.width - expected.width) <= tolerance
        && abs(actual.height - expected.height) <= tolerance
}

func childElements(_ element: AXUIElement) -> [AXUIElement] {
    if let visible = axArray(element, kAXVisibleChildrenAttribute), !visible.isEmpty {
        return visible
    }
    return axArray(element, kAXChildrenAttribute) ?? []
}

func rootWindow(for app: NSRunningApplication, title: String?) throws -> AXUIElement {
    let root = AXUIElementCreateApplication(app.processIdentifier)
    if let title,
       let match = windows(root).first(where: { stringAttribute($0, kAXTitleAttribute) == title }) {
        return match
    }
    return try rootWindowElement(app: root)
}

func rootWindowElement(app: AXUIElement) throws -> AXUIElement {
    if let focused = axElement(app, kAXFocusedWindowAttribute) { return focused }
    if let main = axElement(app, kAXMainWindowAttribute) { return main }
    if let first = windows(app).first { return first }
    return app
}

func windowInfo(_ element: AXUIElement) -> WindowInfo? {
    guard let frame = elementFrame(element) else { return nil }
    return WindowInfo(title: stringAttribute(element, kAXTitleAttribute) ?? "", frame: frame)
}

func windows(_ app: AXUIElement) -> [AXUIElement] {
    axArray(app, kAXWindowsAttribute) ?? []
}

func focusedElement() -> AXUIElement? {
    axElement(AXUIElementCreateSystemWide(), kAXFocusedUIElementAttribute)
}
