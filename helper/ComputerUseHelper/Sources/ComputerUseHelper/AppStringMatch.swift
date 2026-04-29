import Foundation

func fuzzyMatch(_ candidate: AppCandidate, query: String) -> Bool {
    let normalized = normalizeAppQuery(query)
    if normalized.isEmpty { return false }
    return normalizeAppQuery(candidate.name).contains(normalized)
        || normalizeAppQuery(candidate.bundleId).contains(normalized)
        || candidate.path.map { normalizeAppQuery($0).contains(normalized) } ?? false
}

func suggestionMatch(_ candidate: AppCandidate, query: String) -> Bool {
    let normalized = normalizeAppQuery(query)
    if normalized.isEmpty { return false }
    let name = normalizeAppQuery(candidate.name)
    return name.split(separator: " ").contains { $0.hasPrefix(normalized) } || isSubsequence(normalized, in: name)
}

private func isSubsequence(_ needle: String, in haystack: String) -> Bool {
    var iterator = needle.makeIterator()
    guard var current = iterator.next() else { return true }
    for ch in haystack where ch == current {
        guard let next = iterator.next() else { return true }
        current = next
    }
    return false
}

private func normalizeAppQuery(_ value: String) -> String {
    value.lowercased().replacingOccurrences(of: "[-_.]", with: " ", options: .regularExpression)
}
