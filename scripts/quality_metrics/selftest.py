from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from quality_metrics.report import build_report


class MetricsSelfTests(unittest.TestCase):
    def test_rust_markers_and_thresholds(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            src = root / "crates" / "demo" / "src"
            src.mkdir(parents=True)
            file_path = src / "lib.rs"
            file_path.write_text(
                'fn demo() {\n  if true { panic!("bad"); }\n}\n',
                encoding="utf-8",
            )
            report = build_report(root)
        self.assertEqual(report["status"], "fail")
        self.assertTrue(
            any("forbidden_rust_marker:panic!" in item["check"] for item in report["failedChecks"])
        )

    def test_script_runs_without_sources(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            report = build_report(Path(tmp))
        self.assertEqual(report["status"], "pass")
        self.assertEqual(report["summary"]["files"], 0)
