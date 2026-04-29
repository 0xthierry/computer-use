import Foundation

func resolveApp(_ target: AppTarget) throws -> AppCandidate {
    let query = target.display.trimmingCharacters(in: .whitespacesAndNewlines)
    if query.isEmpty {
        throw ErrorBody(code: "invalid_arguments", message: "app name, bundle id, or path is required")
    }
    let candidates = allAppCandidates()
    if let path = target.path {
        if let direct = directPathCandidate(path) { return direct }
        return try result(query: query, matches: candidates.filter { $0.path == path }, candidates: candidates)
    }
    if let bundleId = target.bundleId {
        return try result(
            query: query,
            matches: candidates.filter { $0.bundleId.caseInsensitiveCompare(bundleId) == .orderedSame },
            candidates: candidates
        )
    }
    if let name = target.name {
        return try resolveName(name, query: query, candidates: candidates)
    }
    throw appNotFound(query, suggestions: suggestions(for: query, candidates: candidates))
}

func appNotFound(_ query: String, suggestions: [AppSuggestion]) -> ErrorBody {
    ErrorBody(
        code: "app_not_found",
        message: "No app matched '\(query)'.",
        recovery: "Check the app name, install the app, or use --bundle-id/--path.",
        suggestions: suggestions
    )
}

func suggestions(for query: String, candidates: [AppCandidate]? = nil) -> [AppSuggestion] {
    let all = candidates ?? allAppCandidates()
    return all.filter { suggestionMatch($0, query: query) }.prefix(8).map(appSuggestion)
}

private func directPathCandidate(_ path: String) -> AppCandidate? {
    let matches = allAppCandidates().filter { $0.path == path }
    if let match = matches.first { return match }
    let url = URL(fileURLWithPath: path)
    guard FileManager.default.fileExists(atPath: url.path) else { return nil }
    let bundle = Bundle(url: url)
    let bundleId = bundle?.bundleIdentifier ?? ""
    return AppCandidate(
        name: bundleName(bundle, url: url),
        bundleId: bundleId,
        path: url.path,
        runningApp: bundleId.isEmpty ? nil : findRunningApp(bundleId)
    )
}

private func resolveName(_ name: String, query: String, candidates: [AppCandidate]) throws -> AppCandidate {
    let stages = [
        candidates.filter { $0.name == name || $0.bundleId == name },
        candidates.filter { $0.name.caseInsensitiveCompare(name) == .orderedSame || $0.bundleId.caseInsensitiveCompare(name) == .orderedSame },
        candidates.filter { fuzzyMatch($0, query: name) },
    ]
    for matches in stages where matches.isEmpty == false {
        return try result(query: query, matches: matches, candidates: candidates)
    }
    throw appNotFound(query, suggestions: suggestions(for: query, candidates: candidates))
}

private func result(query: String, matches: [AppCandidate], candidates: [AppCandidate]) throws -> AppCandidate {
    let unique = dedupeMatches(matches)
    if unique.count == 1, let match = unique.first { return match }
    if unique.count > 1 {
        throw ErrorBody(
            code: "ambiguous_app",
            message: "Multiple apps matched '\(query)'.",
            recovery: "Use an exact app name or --bundle-id.",
            suggestions: unique.prefix(8).map(appSuggestion)
        )
    }
    throw appNotFound(query, suggestions: suggestions(for: query, candidates: candidates))
}

private func bundleName(_ bundle: Bundle?, url: URL) -> String {
    bundle?.object(forInfoDictionaryKey: "CFBundleDisplayName") as? String
        ?? bundle?.object(forInfoDictionaryKey: "CFBundleName") as? String
        ?? url.deletingPathExtension().lastPathComponent
}

