#!/usr/bin/env python3
"""Project quality metrics for computer-use."""

from __future__ import annotations

import argparse
import json
import sys
import unittest
from pathlib import Path

from quality_metrics.report import build_report, print_human
from quality_metrics.selftest import MetricsSelfTests

REPO_ROOT = Path(__file__).resolve().parents[1]


def main() -> int:
    parser = argparse.ArgumentParser(description="Compute deterministic project quality metrics.")
    parser.add_argument("--json", action="store_true", help="emit machine-readable JSON")
    parser.add_argument("--self-test", action="store_true", help="run metrics.py unit tests")
    args = parser.parse_args()

    if args.self_test:
        return run_self_tests()

    report = build_report(REPO_ROOT)
    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    else:
        print_human(report)
    return 0 if report["status"] == "pass" else 1


def run_self_tests() -> int:
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(MetricsSelfTests)
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())
