import Foundation

func dedupe(_ candidates: [AppCandidate]) -> [AppCandidate] {
    var keyed: [String: AppCandidate] = [:]
    for candidate in candidates {
        let key = appCandidateKey(candidate)
        if let existing = keyed[key], existing.running && candidate.frontmost == false {
            continue
        }
        keyed[key] = candidate
    }
    return Array(keyed.values)
}

func dedupeMatches(_ candidates: [AppCandidate]) -> [AppCandidate] {
    var keyed: [String: AppCandidate] = [:]
    for candidate in candidates {
        keyed[appCandidateKey(candidate)] = candidate
    }
    return Array(keyed.values)
}

private func appCandidateKey(_ candidate: AppCandidate) -> String {
    candidate.bundleId.isEmpty ? candidate.path ?? candidate.name.lowercased() : candidate.bundleId.lowercased()
}
