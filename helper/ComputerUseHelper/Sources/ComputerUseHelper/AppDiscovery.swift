import AppKit
import Foundation

struct AppCandidate {
    let name: String
    let bundleId: String
    let path: String?
    let runningApp: NSRunningApplication?

    var running: Bool { runningApp?.isTerminated == false }
    var frontmost: Bool { runningApp?.isActive ?? false }
}

func listApps() -> [AppInfo] {
    allAppCandidates()
        .sorted { left, right in left.name.localizedCaseInsensitiveCompare(right.name) == .orderedAscending }
        .map(appInfo)
}

func allAppCandidates() -> [AppCandidate] {
    var candidates = runningAppCandidates()
    candidates.append(contentsOf: installedAppCandidates())
    return dedupe(candidates)
}

func appInfo(_ candidate: AppCandidate) -> AppInfo {
    if let runningApp = candidate.runningApp {
        return appInfo(runningApp)
    }
    return AppInfo(
        name: candidate.name,
        bundleId: candidate.bundleId,
        pid: nil,
        running: false,
        frontmost: false,
        path: candidate.path
    )
}

func appSuggestion(_ candidate: AppCandidate) -> AppSuggestion {
    AppSuggestion(
        name: candidate.name,
        bundleId: candidate.bundleId,
        path: candidate.path,
        running: candidate.running
    )
}

func appName(_ app: NSRunningApplication) -> String {
    app.localizedName ?? app.bundleURL?.deletingPathExtension().lastPathComponent ?? app.bundleIdentifier ?? "Unknown"
}

private func runningAppCandidates() -> [AppCandidate] {
    NSWorkspace.shared.runningApplications
        .filter(isUserApplication)
        .filter { $0.bundleIdentifier != nil || $0.localizedName != nil }
        .map { app in
            AppCandidate(
                name: appName(app),
                bundleId: app.bundleIdentifier ?? "",
                path: app.bundleURL?.path,
                runningApp: app
            )
        }
}

private func installedAppCandidates() -> [AppCandidate] {
    applicationDirectories().flatMap { directory in
        appURLs(in: directory).compactMap(appCandidate)
    }
}

private func appCandidate(at url: URL) -> AppCandidate? {
    guard FileManager.default.fileExists(atPath: url.path) else { return nil }
    let bundle = Bundle(url: url)
    let bundleId = bundle?.bundleIdentifier ?? ""
    let running = bundleId.isEmpty ? nil : findRunningApp(bundleId)
    return AppCandidate(
        name: bundle?.object(forInfoDictionaryKey: "CFBundleDisplayName") as? String
            ?? bundle?.object(forInfoDictionaryKey: "CFBundleName") as? String
            ?? url.deletingPathExtension().lastPathComponent,
        bundleId: bundleId,
        path: url.path,
        runningApp: running
    )
}

private func appURLs(in directory: URL) -> [URL] {
    guard let urls = try? FileManager.default.contentsOfDirectory(
        at: directory,
        includingPropertiesForKeys: [.isDirectoryKey],
        options: [.skipsHiddenFiles]
    ) else { return [] }
    return urls.filter { $0.pathExtension == "app" }
}

private func applicationDirectories() -> [URL] {
    [
        URL(fileURLWithPath: "/Applications"),
        URL(fileURLWithPath: "/System/Applications"),
        URL(fileURLWithPath: "/System/Applications/Utilities"),
        FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Applications"),
    ]
}

private func isUserApplication(_ app: NSRunningApplication) -> Bool {
    if app.bundleURL?.path.contains(".app/Contents/") == true { return false }
    return app.activationPolicy == .regular || app.bundleURL?.pathExtension == "app"
}

