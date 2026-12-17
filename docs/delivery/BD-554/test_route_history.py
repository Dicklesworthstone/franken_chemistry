"""Synthetic time series and schedule replay. No specimen observations."""

import json
import subprocess
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_history as h


class TestHistory(unittest.TestCase):
    def setUp(self):
        self.plan = h.schedule("281.15", "synthetic-holder-key")

    def test_masked_schedule_and_cli(self):
        def run(mode, payload):
            p = subprocess.run(
                [sys.executable, "-IB", "-Werror", h.__file__, mode, "281.15"],
                capture_output=True,
                timeout=15,
                check=False,
                input=json.dumps(payload).encode(),
            )
            self.assertEqual(p.returncode, 0, p.stderr)
            return json.loads(p.stdout)

        setup = {"nonce": "synthetic-holder-key"}
        self.assertEqual(run("--schedule", setup), self.plan)
        masked = run("--masked", setup)
        self.assertNotIn("key", masked)
        self.assertEqual(masked["commitment"], self.plan["commitment"])
        self.assertEqual(len({r["unit"] for r in masked["sheet"]}), 96)
        for item in masked["sheet"]:
            self.assertEqual(set(item), {"unit", "sample_seconds", "slot"})
            self.assertEqual(item["sample_seconds"], [0, 600, 1800, 3600])
        private = self.plan["private"]
        self.assertEqual(len({tuple(v.values()) for v in private["key"].values()}), 96)
        self.assertNotEqual(h.schedule("281.15", "different-nonce-123")["private"]["sheet"], masked["sheet"])
        data = h.example(self.plan)
        data["records"].reverse()
        out = run("--assess", dict(setup, panel=data))
        self.assertEqual(out["single_liquid"], "no_detection_within_limits")
        self.assertEqual(out["unresolved_units"], [])
        self.assertIsNone(out["agreement_refusal"])

    def test_persistent_second_phases_even_with_plateau(self):
        for phase in ("3:2", "1:3", "liquid_split"):
            result = h.analyze(self.plan, h.example(self.plan, phase))
            self.assertEqual(result["single_liquid"], "rejected")
            self.assertIsNone(result["agreement_refusal"])
            self.assertEqual(len(result["persistent_units"]), 96)

    def test_short_plateau_censoring_and_heat_tail(self):
        for problem in ("early", "late", "censored", "missing", "undetected", "drift", "split"):
            data = h.example(self.plan)
            unit = data["records"][0]
            samples = unit["samples"]
            if problem == "early":
                unit["samples"] = samples[:3]
            elif problem == "late":
                for s in samples:
                    s["heat_J_g"] = ["4", "4"]
                samples[-1].update(pxrd="3:2", polymorph="pattern-1", microscopy="solid", crystal_g=["1", "1"])
            elif problem == "censored":
                samples[0]["censored"] = True
            elif problem == "missing":
                samples[-1]["x_C"] = None
            elif problem == "undetected":
                samples[-1]["second_liquid_g"] = ["0", "0.2"]
            elif problem == "drift":
                samples[-1]["heat_J_g"] = ["5", "5"]
            else:
                samples[-1]["split_assay"] = True
            with self.subTest(problem=problem):
                result = h.analyze(self.plan, data)
                self.assertEqual(result["single_liquid"], "unresolved")
                self.assertEqual(result["unresolved_units"], [unit["unit"]])
                self.assertTrue(result["agreement_refusal"]["fix"])

    def test_seed_only_and_directional_disagreement(self):
        data = h.example(self.plan)
        key = self.plan["private"]["key"]
        seeded = next(r for r in data["records"] if key[r["unit"]]["control"] == "3:2")
        for item in seeded["samples"][-2:]:
            item.update(pxrd="3:2", polymorph="pattern-1", microscopy="solid", crystal_g=["0.008", "0.011"])
        self.assertEqual(h.analyze(self.plan, data)["single_liquid"], "unresolved")
        other = h.example(self.plan, "1:3")
        for i, r in enumerate(other["records"]):
            if key[r["unit"]]["history"] == "warm_to_cold":
                data["records"][i] = r
        result = h.analyze(self.plan, data)
        self.assertEqual(len(result["persistent_units"]), 48)
        self.assertEqual(result["single_liquid"], "rejected")
        self.assertTrue(result["agreement_refusal"])

    def test_actual_direction_and_carrier_must_match_the_draw(self):
        for key, wrong in (("fraction_C", ["0", "0"]), ("approach_from_K", ["280", "282"])):
            data = h.example(self.plan)
            unit = data["records"][0]
            unit[key] = wrong
            self.assertEqual(h.analyze(self.plan, data)["unresolved_units"], [unit["unit"]])

    def test_same_formula_does_not_imply_same_polymorph(self):
        data = h.example(self.plan, "3:2")
        unit = data["records"][0]
        unit["samples"][-1]["polymorph"] = "pattern-2"
        self.assertIn(unit["unit"], h.analyze(self.plan, data)["unresolved_units"])
        unit["samples"][-2]["polymorph"] = "pattern-2"
        out = h.analyze(self.plan, data)
        self.assertFalse(out["unresolved_units"])
        self.assertIn("polymorph", out["agreement_refusal"]["cause"])
        self.assertEqual(out["single_liquid"], "rejected")

    def test_no_relabeling_or_reusing_preparations(self):
        for key in ("preparation", "unit", "commitment"):
            data = h.example(self.plan)
            if key == "commitment":
                data["commitment"] = "stale"
            else:
                data["records"][0][key] = data["records"][1][key]
            with self.assertRaises(h.DomainError):
                h.analyze(self.plan, data)
        plan = h.schedule("281.15", "synthetic-holder-key")
        plan["private"]["difference_limits"]["heat_J_g"] = "99"
        plan["commitment"] = h.digest(plan["private"])
        with self.assertRaises(h.DomainError):
            h.analyze(plan, h.example(plan))


if __name__ == "__main__":
    unittest.main()
