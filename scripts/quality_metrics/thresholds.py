from __future__ import annotations

from quality_metrics.model import THRESHOLDS, FileMetrics


def apply_thresholds(metrics: FileMetrics, test_file: bool) -> None:
    check_file_size(metrics)
    check_function_size(metrics)
    check_complexity(metrics)
    check_rust_markers(metrics, test_file)
    check_swift_markers(metrics)


def check_file_size(metrics: FileMetrics) -> None:
    limit = THRESHOLDS["maxFileLoc"]
    if metrics.totalLines <= limit:
        return
    metrics.failedChecks.append(f"file_loc>{limit} ({metrics.totalLines})")
    metrics.severity += 100 + metrics.totalLines - limit


def check_function_size(metrics: FileMetrics) -> None:
    limit = THRESHOLDS["maxFunctionLoc"]
    if metrics.maxFunctionLocEstimate <= limit:
        return
    metrics.failedChecks.append(f"function_loc>{limit} ({metrics.maxFunctionLocEstimate})")
    metrics.severity += 80 + metrics.maxFunctionLocEstimate - limit


def check_complexity(metrics: FileMetrics) -> None:
    limit = THRESHOLDS["maxComplexityScore"]
    if metrics.complexityScore <= limit:
        return
    metrics.failedChecks.append(f"complexity>{limit} ({metrics.complexityScore})")
    metrics.severity += 60 + metrics.complexityScore - limit


def check_rust_markers(metrics: FileMetrics, test_file: bool) -> None:
    if metrics.language != "rust" or test_file:
        return
    for marker in THRESHOLDS["forbiddenRustMarkers"]:
        if metrics.riskyMarkers.get(marker, 0):
            metrics.failedChecks.append(f"forbidden_rust_marker:{marker}")
            metrics.severity += 120 + metrics.riskyMarkers[marker]
    for marker in ["unwrap(", "expect("]:
        if metrics.riskyMarkers.get(marker, 0):
            metrics.warnings.append(f"risky_rust_marker:{marker}:{metrics.riskyMarkers[marker]}")
            metrics.severity += 10 * metrics.riskyMarkers[marker]


def check_swift_markers(metrics: FileMetrics) -> None:
    if metrics.language != "swift" or not metrics.riskyMarkers:
        return
    for marker, count in metrics.riskyMarkers.items():
        metrics.warnings.append(f"risky_swift_marker:{marker}:{count}")
        metrics.severity += 8 * count
