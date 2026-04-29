import AppKit
import ApplicationServices
import Foundation

struct SnapshotOptions {
    let app: String?
    let interactive: Bool
    let compact: Bool
    let depth: Int
    let focused: Bool
    let window: String?
    let session: String
    let screenshotPath: String?
}

struct SnapshotBuilder {
    let pid: Int32
    let maxDepth: Int
    let interactiveOnly: Bool
    var refs: [String: ElementInfo] = [:]
    var lines: [String] = []
    var nextRef = 0
    var visited = 0
    let maxNodes = 350

    mutating func visit(_ element: AXUIElement, path: [Int], depth: Int) {
        if visited >= maxNodes || depth > maxDepth { return }
        visited += 1
        let info = elementInfo(element, pid: pid, path: path)
        let children = childElements(element)
        let include = depth == 0 || !interactiveOnly || isInteractive(info)
        if include {
            let ref = "e\(nextRef)"
            nextRef += 1
            refs[ref] = info
            lines.append(treeLine(info: info, ref: ref, depth: depth))
        }
        for (index, child) in children.enumerated() {
            visit(child, path: path + [index], depth: depth + 1)
        }
    }
}

func snapshot(options: SnapshotOptions) throws -> Snapshot {
    guard AXIsProcessTrusted() else {
        throw ErrorBody(code: "permission_denied", message: "Accessibility permission is not granted for the helper.")
    }
    let running = try frontmostOrNamedApp(options.app)
    let root = try rootWindow(for: running, title: options.window)
    var builder = SnapshotBuilder(pid: running.processIdentifier, maxDepth: options.depth, interactiveOnly: options.interactive)
    builder.visit(root, path: [], depth: 0)
    let screenshot = try? captureScreenshot(path: options.screenshotPath, app: running)
    return Snapshot(
        session: options.session,
        snapshotId: "snap_\(Int(Date().timeIntervalSince1970 * 1000))",
        app: appInfo(running),
        window: windowInfo(root),
        screenshot: screenshot,
        tree: builder.lines.joined(separator: "\n"),
        refs: builder.refs
    )
}

func elementInfo(_ element: AXUIElement, pid: Int32, path: [Int]) -> ElementInfo {
    let role = stringAttribute(element, kAXRoleAttribute) ?? "AXUnknown"
    let name = firstStringAttribute(element, [kAXTitleAttribute, kAXDescriptionAttribute, "AXLabel"])
    let frame = elementFrame(element)
    return ElementInfo(
        role: role,
        name: name,
        value: readableValue(element),
        frame: frame,
        actions: actionNames(element),
        enabled: boolAttribute(element, kAXEnabledAttribute),
        focused: boolAttribute(element, kAXFocusedAttribute),
        editable: isEditableRole(role),
        locator: ElementLocator(pid: pid, path: path, role: role, name: name, frame: frame)
    )
}

func treeLine(info: ElementInfo, ref: String, depth: Int) -> String {
    let indent = String(repeating: "  ", count: depth)
    let label = info.name ?? info.value ?? ""
    let quoted = label.isEmpty ? "" : " \"\(label.prefix(80))\""
    return "\(indent)- \(info.role)\(quoted) [ref=\(ref)]"
}

func isInteractive(_ info: ElementInfo) -> Bool {
    if !info.actions.isEmpty || info.editable == true || info.focused == true { return true }
    return info.role.contains("Button") || info.role.contains("Text") || info.role.contains("MenuItem")
}

func isEditableRole(_ role: String) -> Bool {
    role.contains("Text") || role == "AXComboBox" || role == "AXSearchField"
}
