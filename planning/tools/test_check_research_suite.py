"""Exercise the local replay failure path without including any source data."""
import json
import os
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path
from unittest.mock import patch
from xml.etree import ElementTree as ET

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_research_suite as suite


class OfflineDiscovery(unittest.TestCase):
    def test_coating_checks_run_once_without_replay_or_phase(self):
        paths = suite.offline_files()
        original = [p for folder in suite.DIRECTORIES for p in (suite.ROOT / folder).glob("test_*.py")]
        coating = suite.ROOT / "docs/delivery/FW-82"
        self.assertCountEqual(paths, original + [coating / "test_inspections.py", coating / "test_dma.py",
                                                coating / "test_hold.py", coating / "test_superpose.py",
                                                coating / "test_shift_laws.py", coating / "test_dma_prediction.py",
                                                coating / "test_modulus_bounds.py", coating / "test_permanent.py",
                                                coating / "test_storage_grid.py", coating / "test_recovery.py",
                                                coating / "test_firmness.py", coating / "test_cycling.py",
                                                coating / "test_breathe.py", coating / "test_operating_window.py",
                                                coating / "test_soft_feel.py", coating / "test_loaded_touch.py",
                                                coating / "test_contact_balance.py", coating / "test_hot_shape.py",
                                                coating / "test_paired_tack.py", coating / "test_dry_shear.py",
                                                coating / "test_extraction.py", coating / "test_light_tack.py"])
        self.assertTrue(set(paths).isdisjoint(suite.phase_suite()))

    def test_missing_coating_input_stops_discovery(self):
        with self.assertRaisesRegex(ValueError, "missing coating"):
            suite.offline_files(coating=suite.PHASE)

    def test_missing_coating_measurements_stop_discovery(self):
        is_file = Path.is_file
        for name in ("test_paired_tack.py", "test_dry_shear.py", "test_extraction.py", "test_light_tack.py"):
            missing = suite.COATING / name
            with self.subTest(name=name), patch.object(Path, "is_file", lambda path: path != missing and is_file(path)):
                with self.assertRaisesRegex(ValueError, "missing coating tests") as failure:
                    suite.offline_files()
                self.assertIn(name, str(failure.exception))

    def test_tack_cases_runs_offline_without_skips(self):
        # fc-bd-001-v1t6g: offline discovery must not skip when Rust examples are absent.
        tack_tests = suite.ROOT / "planning/tools/test_fchem_tack_cases.py"
        self.assertIn(tack_tests, suite.offline_files())
        self.assertNotIn(suite.ROOT / "planning/tools/fchem_tack_examples.py", suite.offline_files())
        name, count, ok, log = suite.run_file((tack_tests, None))
        self.assertEqual(name, "planning/tools/test_fchem_tack_cases.py")
        self.assertGreaterEqual(count, 17)
        self.assertTrue(ok, log)
        self.assertNotIn("skipped", log.lower())


class PhaseDiscovery(unittest.TestCase):
    def test_phase_checks_include_the_frozen_driver_once(self):
        paths = suite.phase_files(suite.PHASE)
        self.assertEqual(len(paths), len(set(paths)))
        self.assertEqual(set(paths), {*suite.PHASE.glob("test_*.py"),
                                      suite.PHASE / "check_review.py", suite.PHASE / "check_diagnostics.py"})
        # check.py is a CLI expecting explicit surface paths. test_frozen drives it for both species.
        self.assertIn(suite.PHASE / "test_frozen.py", paths)
        self.assertNotIn(suite.PHASE / "check.py", paths)

    def test_missing_numerical_checks_are_not_silently_omitted(self):
        with self.assertRaisesRegex(ValueError, "missing phase"):
            suite.phase_files(suite.ROOT / "planning/tools")

    def test_foam_solver_and_decisions_are_discovered_together(self):
        paths = suite.foam_files(suite.FOAM)
        self.assertEqual(paths, sorted(set(suite.FOAM.glob("test_*.py"))))
        self.assertIn(suite.FOAM / "test_accuracy.py", paths)
        self.assertIn(suite.FOAM / "test_decision.py", paths)
        self.assertIn(suite.FOAM / "test_neighbour.py", paths)
        self.assertIn(suite.FOAM / "test_replay.py", paths)
        with self.assertRaisesRegex(ValueError, "missing foam tests"):
            suite.foam_files(suite.PHASE)

    def test_phase_suite_runs_only_the_offline_lead_calculation_in_fw78(self):
        paths = suite.phase_suite()
        self.assertEqual(paths, [*suite.phase_files(suite.PHASE), *suite.foam_files(suite.FOAM), suite.VOI])
        self.assertEqual([p.name for p in paths if p.parent == suite.VOI.parent], ["test_voi.py"])
        with self.assertRaisesRegex(ValueError, "missing value-of-information"):
            suite.phase_suite(voi=suite.VOI.parent / "absent.py")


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
                                        capture_output=True, text=True, timeout=10, check=False)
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

    def test_acid_replay_preserves_source_flags_counts_and_original_misses(self):
        raw = (suite.THERMAL / "acid-checks.json").read_bytes()
        self.assertIsNone(suite.check_output("acid", raw))
        for field, value in (("technical_grade", 1), ("historical_lot_known", 0),
                             ("shares_low_value_with", True)):
            record = suite.read_report(raw)
            record["supplier"][field] = value
            self.assertIn("archived", suite.check_output("acid", json.dumps(record).encode()))
        record = suite.read_report(raw)
        record["diagnostic"]["22"]["within_3K"] = True
        self.assertIn("archived", suite.check_output("acid", json.dumps(record).encode()))
        record["diagnostic"]["22"]["within_3K"] = 2
        self.assertIn("archived", suite.check_output("acid", json.dumps(record).encode()))

    def test_unreadable_archive_and_ambiguous_json_refuse_without_private_details(self):
        for i, raw in enumerate([None, b'{"a":{"b":0,"b":1}}', b'{"a":1e999}', b'{"a":NaN}', b'{']):
            reference = self.workspace / f"private-{i}.json"
            if raw is not None:
                with reference.open("xb") as stream:
                    stream.write(raw)
                self.assertEqual(suite.check_output("acid", raw), "invalid acid report")
            reason = suite.compare_archive({}, reference, "acid")
            self.assertIn("unreadable", reason)
            self.assertNotIn(str(self.workspace), reason)

    def test_missing_report_lock_does_not_downgrade_a_comparison(self):
        self.assertIn("unknown", suite.check_output("unknown", b"{}"))
        specialized = {"acid", "surface", "contact"}
        self.assertEqual(suite.REPLAYS.keys() - suite.REPORT_HASHES.keys(), suite.SELF_CHECKING | specialized)
        self.assertFalse(suite.REPORT_HASHES.keys() - suite.REPLAYS.keys())
        with patch.dict(suite.REPORT_HASHES):
            suite.REPORT_HASHES.pop("clearing-offsets")
            self.assertIn("missing recorded replay", suite.check_output("clearing-offsets", b"{}"))

    def test_source_summary_alone_cannot_establish_reproduction(self):
        summary = {"colour": "Estimated", "admitted": False, "grants": [], "matched_book_rows": 3,
                   "independently_identified_lots": 0}
        for name in ("clearing-order", "clearing-offsets", "clearing-exchange", "clearing-reciprocity",
                     "clearing-stability", "clearing-heat-panel", "density-pressure",
                     "acid-lineage", "acid-endpoints", "acid-heat", "acid-comparison", "acid-calorimetry",
                     "acid-contrast", "acid-crystal"):
            self.assertIn("recorded replay", suite.check_output(name, json.dumps(summary).encode()))
        self.assertIn("recorded replay", suite.check_output("acid-sources", json.dumps(summary).encode()))
        summary["independently_identified_lots"] = 1
        self.assertIn("no independently identified", suite.check_output("acid-sources", json.dumps(summary).encode()))

    def test_c22_malformed_reference_returns_a_typed_refusal(self):
        # The original forecast parser expects a mapping. A valid JSON scalar must never reach it.
        for name in ("j.fluid.2019.05.020.json", "j.fluid.2014.01.004.json"):
            with (self.workspace / "quarantine" / name).open("xb") as stream:
                stream.write(b"null")
        result = subprocess.run([sys.executable, "-IB", "-Werror", suite.REPLAYS["acid-lineage"]],
                                cwd=self.workspace, capture_output=True, timeout=15, check=False)
        self.assertEqual(result.returncode, 2)
        self.assertEqual(result.stderr, b"")
        self.assertNotIn(str(self.workspace).encode(), result.stdout)
        report = suite.read_report(result.stdout)
        self.assertEqual(report["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertTrue(report["fix"])
        self.assertIs(report["admitted"], False)
        self.assertEqual(report["grants"], [])

    def test_acid_replays_cannot_grant_or_promote_evidence(self):
        summary = {"colour": "Estimated", "admitted": False, "grants": []}
        for name in ("acid-lineage", "acid-endpoints", "acid-heat", "acid-comparison", "acid-calorimetry",
                     "acid-contrast", "acid-crystal"):
            for change in ({"colour": "Verified"}, {"admitted": True}, {"grants": ["unearned"]}):
                with self.subTest(name=name, change=change):
                    self.assertIn("exceeded", suite.check_output(name, json.dumps(summary | change).encode()))

    def test_missing_sources_fail_separately_without_disclosing_paths(self):
        log = StringIO()
        selected = {key: self.workspace for key in
                    ("crystal", "acid-sources", "acid-lineage", "acid-endpoints", "acid-heat",
                     "acid-comparison", "acid-calorimetry",
                     "acid-contrast", "acid-crystal", "contact", "diacid", "triester", "triester-hold",
                     "triester-readout", "triester-assay", "alcohol", "alcohol-stability", "alcohol-forms",
                     "alcohol-groups", "alcohol-events", "alcohol-branches", "alcohol-transfer", "lattice-transfer",
                     "pressure-transfer", "pressure-missing", "pressure-branches", "pressure-joint",
                     "clearing", "clearing-transfer", "clearing-order", "clearing-offsets",
                     "clearing-exchange", "clearing-reciprocity", "clearing-stability", "clearing-heat-panel",
                     "density-pressure",
                     "lipid", "lipid-window", "lipid-physics", "wax", "wax-contrast", "wax-bath",
                     "wax-ternary", "wax-weights", "wax-order", "solute", "solute-order", "solute-heat",
                     "transfer", "transfer-recheck", "transfer-order", "transfer-anchor",
                     "bath", "bath-audit", "bath-compare", "bath-direct",
                     "blend-score", "blend-plateau", "blend-saturation", "blend-challenge", "blend-carrier",
                     "ties-score", "ties-diagnostic", "ties-consistency", "ties-transfer",
                     "ties-uncertainty", "cloud-score", "cloud-shape", "cavity-score", "cavity-diagnostic",
                     "vapor-score", "vapor-replication", "vapor-entropy", "vapor-chords", "vapor-equilibrium",
                     "capacity-score", "capacity-diagnostic", "phase-score", "phase-diagnostic",
                     "density-score", "density-second-score", "density-diagnostic", "density-replication",
                     "density-curvature", "density-affine", "density-resolution", "density-screen", "density-calibration",
                     "density-recheck", "density-coordinates")}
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
