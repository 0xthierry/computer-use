import AppKit
import Foundation

struct AppTarget {
    let name: String?
    let bundleId: String?
    let path: String?

    var display: String { name ?? bundleId ?? path ?? "" }
}

func openApp(_ query: String) throws -> AppInfo {
    try openApp(AppTarget(name: query, bundleId: nil, path: nil))
}

func openApp(_ target: AppTarget) throws -> AppInfo {
    let candidate = try resolveApp(target)
    if let running = candidate.runningApp, running.isTerminated == false {
        _ = activateAndWait(running)
        return appInfo(running)
    }
    guard let path = candidate.path else {
        throw appNotFound(target.display, suggestions: suggestions(for: target.display))
    }
    let app = try launchApplication(at: URL(fileURLWithPath: path))
    return appInfo(app)
}

func activateApp(_ query: String) throws -> AppInfo {
    try activateApp(AppTarget(name: query, bundleId: nil, path: nil))
}

func activateApp(_ target: AppTarget) throws -> AppInfo {
    let opened = try openApp(target)
    guard let running = findRunningApp(opened.bundleId.isEmpty ? opened.name : opened.bundleId) else {
        return opened
    }
    if activateAndWait(running) == false {
        throw ErrorBody(code: "helper_unavailable", message: "Failed to activate app: \(target.display)")
    }
    return appInfo(running)
}

func frontmostOrNamedApp(_ query: String?) throws -> NSRunningApplication {
    if let query, query.isEmpty == false {
        let info = try openApp(query)
        if let app = findRunningApp(info.bundleId.isEmpty ? info.name : info.bundleId) {
            return app
        }
        throw ErrorBody(code: "helper_unavailable", message: "Application did not start: \(query)")
    }
    if let frontmost = NSWorkspace.shared.frontmostApplication {
        return frontmost
    }
    throw ErrorBody(code: "helper_unavailable", message: "No frontmost application is available")
}

func findRunningApp(_ query: String) -> NSRunningApplication? {
    let normalized = query.lowercased()
    return NSWorkspace.shared.runningApplications.first { app in
        app.bundleIdentifier?.lowercased() == normalized || appName(app).lowercased() == normalized
    }
}

func appInfo(_ app: NSRunningApplication) -> AppInfo {
    AppInfo(
        name: appName(app),
        bundleId: app.bundleIdentifier ?? "",
        pid: app.processIdentifier,
        running: app.isTerminated == false,
        frontmost: app.isActive,
        path: app.bundleURL?.path
    )
}

private func launchApplication(at url: URL) throws -> NSRunningApplication {
    let semaphore = DispatchSemaphore(value: 0)
    var resultApp: NSRunningApplication?
    var resultError: Error?
    NSWorkspace.shared.openApplication(at: url, configuration: NSWorkspace.OpenConfiguration()) { app, error in
        resultApp = app
        resultError = error
        semaphore.signal()
    }
    _ = semaphore.wait(timeout: .now() + 10)
    if let app = resultApp {
        _ = activateAndWait(app)
        return app
    }
    if let resultError {
        throw resultError
    }
    throw ErrorBody(code: "helper_unavailable", message: "Timed out launching \(url.path)")
}

private func activateAndWait(_ app: NSRunningApplication) -> Bool {
    let requested = app.activate(options: [.activateAllWindows])
    for _ in 0..<20 {
        if app.isActive { return true }
        Thread.sleep(forTimeInterval: 0.05)
    }
    return requested && app.isActive
}
