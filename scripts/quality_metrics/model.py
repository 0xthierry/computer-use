from __future__ import annotations

from dataclasses import dataclass, field

THRESHOLDS = {
    "maxFileLoc": 400,
    "maxFunctionLoc": 80,
    "maxComplexityScore": 40,
    "forbiddenRustMarkers": ["todo!", "unimplemented!", "panic!", "dbg!"],
}

RUST_COMPLEXITY = [r"\bif\b", r"\bmatch\b", r"\bfor\b", r"\bwhile\b", r"\bloop\b", r"&&", r"\|\|", r"\?"]
SWIFT_COMPLEXITY = [r"\bif\b", r"\bswitch\b", r"\bfor\b", r"\bwhile\b", r"\bguard\b", r"\bcatch\b", r"&&", r"\|\|", r"\?"]
SCRIPT_COMPLEXITY = [r"\bif\b", r"\bfor\b", r"\bwhile\b", r"\bcase\b", r"&&", r"\|\|", r"\?"]

RUST_RISKY = ["unwrap(", "expect(", "panic!", "todo!", "unimplemented!", "dbg!"]
SWIFT_RISKY = ["try!", "fatalError(", "TODO", "FIXME"]
SCRIPT_RISKY = ["TODO", "FIXME"]


@dataclass
class FileMetrics:
    path: str
    language: str
    totalLines: int
    codeLines: int
    commentBlankLines: int
    maxFunctionLocEstimate: int
    complexityScore: int
    riskyMarkers: dict[str, int] = field(default_factory=dict)
    failedChecks: list[str] = field(default_factory=list)
    warnings: list[str] = field(default_factory=list)
    severity: int = 0

    def to_json(self) -> dict:
        return {
            "path": self.path,
            "language": self.language,
            "totalLines": self.totalLines,
            "codeLines": self.codeLines,
            "commentBlankLines": self.commentBlankLines,
            "maxFunctionLocEstimate": self.maxFunctionLocEstimate,
            "complexityScore": self.complexityScore,
            "riskyMarkers": self.riskyMarkers,
            "failedChecks": self.failedChecks,
            "warnings": self.warnings,
            "severity": self.severity,
        }
