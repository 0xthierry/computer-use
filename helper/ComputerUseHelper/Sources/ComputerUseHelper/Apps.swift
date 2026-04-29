import AppKit
import Foundation

func listApps() -> [AppInfo] {
    NSWorkspace.shared.runningApplications
        .filter { app in app.bundleIdentifier != nil || app.localizedName != nil }
        .sorted { left, right in appName(left) < appName(right) }
        .map(appInfo)
}

func openApp(_ query: String) throws -> AppInfo {
    if let running = findRunningApp(query) {
        _ = running.activate(options: [.activateAllWindows])
        return appInfo(running)
    }
    guard let url = findApplicationURL(query) else {
        throw ErrorBody(code: "helper_unavailable", message: "Application not found: \(query)")
    }
    let app = try launchApplication(at: url)
    return appInfo(app)
}

func activateApp(_ query: String) throws -> AppInfo {
    guard let app = findRunningApp(query) else {
        return try openApp(query)
    }
    if !app.activate(options: [.activateAllWindows]) {
        throw ErrorBody(code: "helper_unavailable", message: "Failed to activate app: \(query)")
    }
    return appInfo(app)
}

func frontmostOrNamedApp(_ query: String?) throws -> NSRunningApplication {
    if let query, !query.isEmpty {
        if let app = findRunningApp(query) {
            return app
        }
        return try openAppRunning(query)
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
        running: !app.isTerminated,
        frontmost: app.isActive,
        path: app.bundleURL?.path
    )
}

private func openAppRunning(_ query: String) throws -> NSRunningApplication {
    _ = try openApp(query)
    for _ in 0..<40 {
        if let app = findRunningApp(query) {
            return app
        }
        Thread.sleep(forTimeInterval: 0.1)
    }
    throw ErrorBody(code: "helper_unavailable", message: "Application did not start: \(query)")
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
        _ = app.activate(options: [.activateAllWindows])
        return app
    }
    if let resultError {
        throw resultError
    }
    throw ErrorBody(code: "helper_unavailable", message: "Timed out launching \(url.path)")
}

private func findApplicationURL(_ query: String) -> URL? {
    if query.contains(".") {
        if let url = NSWorkspace.shared.urlForApplication(withBundleIdentifier: query) {
            return url
        }
    }
    for directory in applicationDirectories() {
        if let url = findAppNamed(query, in: directory) {
            return url
        }
    }
    return nil
}

private func findAppNamed(_ query: String, in directory: URL) -> URL? {
    let names = [query, query + ".app"]
    for name in names {
        let candidate = directory.appendingPathComponent(name)
        if FileManager.default.fileExists(atPath: candidate.path) {
            return candidate
        }
    }
    return nil
}

private func applicationDirectories() -> [URL] {
    [
        URL(fileURLWithPath: "/Applications"),
        URL(fileURLWithPath: "/System/Applications"),
        URL(fileURLWithPath: "/System/Applications/Utilities"),
        FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Applications"),
    ]
}

private func appName(_ app: NSRunningApplication) -> String {
    app.localizedName ?? app.bundleURL?.deletingPathExtension().lastPathComponent ?? app.bundleIdentifier ?? "Unknown"
}
