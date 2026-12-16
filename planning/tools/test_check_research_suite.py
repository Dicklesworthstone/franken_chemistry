"""Exercise the local replay failure path without including any source data."""
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from xml.etree import ElementTree as ET

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_research_suite as suite


class LocalReplays(unittest.TestCase):
    def setUp(self):
        self.workspace = Path(tempfile.mkdtemp(dir=Path(os.environ["BUILD_SSD"]) / "scratch",
                                               prefix="fchem-empty-replay."))
        (self.workspace / "quarantine").mkdir()

    def test_invalid_selections_stop_before_test_discovery(self):
        choice = f"acid={self.workspace}"
        for args, reason in [
            (["--replay", choice, "--replay", choice], "distinct study"),
            (["--replay", f"unknown={self.workspace}"], "distinct study"),
            (["--replay", f"surface={self.workspace}"], "inputs/ directory"),
            (["--replay", f"acid={self.workspace / 'absent'}"], "quarantine/ directory"),
        ]:
            with self.subTest(reason=reason):
                # An existing output directory also prevents recursive discovery on a regression.
                result = subprocess.run([sys.executable, "-IB", suite.__file__, "--junit", self.workspace, *args],
                                        capture_output=True, text=True, timeout=10)
                self.assertEqual(result.returncode, 2)
                self.assertIn(reason, result.stderr)
                self.assertNotIn(str(self.workspace), result.stderr)

    def test_contact_replay_must_match_the_lock_and_each_archived_control(self):
        original = (suite.BOOK / "contact/robot.json").read_bytes()
        self.assertIsNone(suite.check_contact(json.loads(original)))
        for path, value, reason in [
            (("matches_frozen_bytes",), False, "forecast"),
            (("forecast_sha256",), "0" * 64, "forecast"),
            (("calibration", "at_bound"), False, "calibration"),
            (("scores", "W", "passes"), 1, "scores"),
            (("scores", "CW", "metal", "mae"), 0.0, "scores"),
            (("scores", "M", "rough", "n"), 59, "scores"),
            (("scores", "all", "primary", "mae"), float("nan"), "non-finite"),
        ]:
            with self.subTest(path=path):
                report = target = json.loads(original)
                for key in path[:-1]:
                    target = target[key]
                target[path[-1]] = value
                self.assertIn(reason, suite.check_contact(report))

    def test_missing_sources_fail_separately_without_disclosing_paths(self):
        log = StringIO()
        selected = {key: self.workspace for key in
                    ("crystal", "acid-sources", "contact", "diacid", "triester", "triester-hold",
                     "triester-readout", "triester-assay", "alcohol", "alcohol-stability", "alcohol-forms",
                     "alcohol-groups", "alcohol-events", "alcohol-branches", "alcohol-transfer", "lattice-transfer",
                     "pressure-transfer", "pressure-missing", "pressure-branches", "pressure-joint",
                     "lipid", "lipid-window", "lipid-physics", "wax", "wax-contrast", "wax-bath",
                     "wax-ternary", "wax-weights", "wax-order")}
        with redirect_stdout(log), redirect_stderr(log):
            failed = suite.run_replays(selected, self.workspace)
        self.assertEqual(failed, len(selected))
        xml = (self.workspace / "source-replays.xml").read_text()
        report = ET.fromstring(xml)
        self.assertEqual(report.get("failures"), str(len(selected)))
        cases = report.findall("testcase")
        self.assertCountEqual([case.get("name") for case in cases], selected)
        for case in cases:
            self.assertIn("original replay exited", case.findtext("failure"))
            self.assertIn("FAILED " + case.get("name"), log.getvalue())
        self.assertNotIn(str(self.workspace), log.getvalue() + xml)
        self.assertNotIn("Traceback", log.getvalue() + xml)


if __name__ == "__main__":
    unittest.main()
