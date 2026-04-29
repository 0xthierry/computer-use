#!/usr/bin/env python3
from __future__ import annotations

import argparse
import json
from pathlib import Path


def main() -> int:
    parser = argparse.ArgumentParser(description="Build or print quality gate reports.")
    parser.add_argument("--checks-tsv")
    parser.add_argument("--metrics-json")
    parser.add_argument("--quality-json")
    parser.add_argument("--human", action="store_true")
    args = parser.parse_args()

    if args.human:
        print_human(load_json(Path(args.quality_json)))
    else:
        report = build_quality_report(Path(args.checks_tsv), Path(args.metrics_json))
        Path(args.quality_json).write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    return 0


def build_quality_report(checks_path: Path, metrics_path: Path) -> dict:
    checks = read_checks(checks_path)
    metrics = read_metrics(metrics_path)
    hard_failures = filter_checks(checks, "hard", "fail")
    optional_missing = filter_checks(checks, "optional", "missing")
    optional_failures = filter_checks(checks, "optional", "fail")
    hotspots = metrics.get("hotspots", [])[:10] if isinstance(metrics, dict) else []
    recommended = metrics.get("recommendedFilesToImprove", []) if isinstance(metrics, dict) else []
    return {
        "status": "fail" if hard_failures else "pass",
        "checks": checks,
        "hardFailures": hard_failures,
        "optionalToolsMissing": optional_missing,
        "optionalFailures": optional_failures,
        "metrics": metrics,
        "topFilesToImprove": recommended[:10],
        "topHotspots": hotspots,
    }


def read_checks(path: Path) -> list[dict]:
    checks = []
    for line in path.read_text(encoding="utf-8").splitlines():
        name, kind, status, exit_code, log_path, hint = line.split("\t", 5)
        check = {"name": name, "kind": kind, "status": status, "exitCode": int(exit_code)}
        if log_path:
            check["logPath"] = log_path
        if hint:
            check["hint"] = hint
        checks.append(check)
    return checks


def read_metrics(path: Path) -> dict:
    if not path.exists():
        return {"status": "fail", "error": "metrics output does not exist"}
    try:
        return load_json(path)
    except json.JSONDecodeError as exc:
        return {"status": "fail", "error": f"failed to parse metrics JSON: {exc}"}


def load_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def filter_checks(checks: list[dict], kind: str, status: str) -> list[dict]:
    return [check for check in checks if check["kind"] == kind and check["status"] == status]


def print_human(report: dict) -> None:
    print("Hard checks:")
    for check in report["checks"]:
        if check["kind"] == "hard":
            print(f"  - {check['name']}: {check['status']} (log: {check.get('logPath', '-')})")
    print_optional_sections(report)
    print_hotspots(report["topHotspots"])


def print_optional_sections(report: dict) -> None:
    print()
    if report["optionalToolsMissing"]:
        print("Optional tools missing:")
        for check in report["optionalToolsMissing"]:
            print(f"  - {check['name']}: {check['hint']}")
        print()
    if report["optionalFailures"]:
        print("Optional tool failures (advisory):")
        for check in report["optionalFailures"]:
            print(f"  - {check['name']}: see {check.get('logPath', '-')}")
        print()


def print_hotspots(hotspots: list[dict]) -> None:
    print("Top files to improve:")
    if not hotspots:
        print("  none")
    for item in hotspots[:5]:
        reasons = item.get("failedChecks", []) + item.get("warnings", [])
        reason_text = "; ".join(reasons) if reasons else "advisory"
        print(
            f"  - {item['path']} severity={item['severity']} "
            f"loc={item['totalLines']} max_fn={item['maxFunctionLocEstimate']} "
            f"complexity={item['complexityScore']} :: {reason_text}"
        )


if __name__ == "__main__":
    raise SystemExit(main())
