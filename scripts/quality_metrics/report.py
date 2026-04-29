from __future__ import annotations

from pathlib import Path

from quality_metrics.model import THRESHOLDS, FileMetrics
from quality_metrics.scanner import analyze_file, iter_source_files


def build_report(root: Path) -> dict:
    files = [analyze_file(path, root) for path in iter_source_files(root)]
    failed_checks = collect_issues(files, "failedChecks", "check")
    warnings = collect_issues(files, "warnings", "warning")
    hotspots = sorted(
        [metrics for metrics in files if metrics.severity > 0],
        key=lambda item: (item.severity, item.totalLines, item.complexityScore),
        reverse=True,
    )

    return {
        "status": "fail" if failed_checks else "pass",
        "summary": summary(files, warnings),
        "thresholds": THRESHOLDS,
        "failedChecks": failed_checks,
        "warnings": warnings,
        "hotspots": [item.to_json() for item in hotspots[:20]],
        "recommendedFilesToImprove": [item.path for item in hotspots[:10]],
        "files": [item.to_json() for item in sorted(files, key=lambda item: item.path)],
    }


def collect_issues(files: list[FileMetrics], attr: str, key: str) -> list[dict]:
    issues = []
    for metrics in files:
        for issue in getattr(metrics, attr):
            issues.append({"path": metrics.path, key: issue})
    return issues


def summary(files: list[FileMetrics], warnings: list[dict]) -> dict:
    return {
        "files": len(files),
        "totalLines": sum(item.totalLines for item in files),
        "codeLines": sum(item.codeLines for item in files),
        "commentBlankLines": sum(item.commentBlankLines for item in files),
        "warnings": len(warnings),
    }


def print_human(report: dict) -> None:
    print("Computer Use Quality Metrics")
    print("============================")
    print(f"Status: {report['status'].upper()}")
    print_summary(report["summary"])
    print_failures(report["failedChecks"])
    print_hotspots(report["hotspots"])
    print_recommended(report["recommendedFilesToImprove"])


def print_summary(data: dict) -> None:
    print(
        "Summary: "
        f"{data['files']} files, {data['totalLines']} total lines, "
        f"{data['codeLines']} code-ish lines, {data['warnings']} warnings"
    )
    print()


def print_failures(failures: list[dict]) -> None:
    if not failures:
        print("Failed thresholds: none\n")
        return
    print("Failed thresholds:")
    for failure in failures[:20]:
        print(f"  - {failure['path']}: {failure['check']}")
    if len(failures) > 20:
        print(f"  ... {len(failures) - 20} more")
    print()


def print_hotspots(hotspots: list[dict]) -> None:
    print("Top hotspots:")
    if not hotspots:
        print("  none")
    for item in hotspots[:10]:
        reasons = item["failedChecks"] + item["warnings"]
        reason_text = "; ".join(reasons) if reasons else "advisory complexity/size"
        print(
            f"  - {item['path']} severity={item['severity']} "
            f"loc={item['totalLines']} max_fn={item['maxFunctionLocEstimate']} "
            f"complexity={item['complexityScore']} :: {reason_text}"
        )
    print()


def print_recommended(paths: list[str]) -> None:
    print("Recommended files to improve:")
    if not paths:
        print("  none")
    for path in paths:
        print(f"  - {path}")
