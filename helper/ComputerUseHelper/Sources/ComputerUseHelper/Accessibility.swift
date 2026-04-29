import AppKit
import ApplicationServices
import Foundation

func resolveElement(target: TargetSpec) throws -> AXUIElement? {
    guard let locator = target.locator else { return nil }
    let app = AXUIElementCreateApplication(locator.pid)
    var element = try rootWindowElement(app: app)
    for index in locator.path {
        let children = childElements(element)
        guard index >= 0 && index < children.count else { return nil }
        element = children[index]
    }
    return element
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
