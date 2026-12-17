"""Analytic power integrals, calibration dependence and complete CLI records."""

import json
import subprocess
import sys
import unittest
from copy import deepcopy
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_trace as t


def pulse(watts=2, blank=0, dead=10):
    budget = {
        "work_in_J": ["0", "0"],
        "leak_in_J": ["0", "0"],
        "wall_storage_J": ["0", "0"],
        "response_device_J": "0",
        "response_blank_J": "0",
        "tail_device_J": "0",
        "tail_blank_J": "0",
        "independent_delta_H_J": None,
    }
    # Constant offsets cancel in the pretrigger baseline. Rectangular from activation through 120 s.
    return {
        "origin": "synthetic",
        "device": "D",
        "blank": "B",
        "hardware": "frame",
        "blank_hardware": "frame",
        "active_g": ["100"] * 2,
        "dead_g": [str(dead)] * 2,
        "baseline_s": ["-10", "-5"],
        "activation_s": ["0", "0"],
        "terminal_s": "120",
        "max_gap_s": "60",
        "interpolation": "linear",
        "samples_s_W_W": [
            [str(x), str(7 + (watts if x >= 0 else 0)), str(4 + (blank if x >= 0 else 0))]
            for x in (-10, -5, 0, 17, 64, 120, 130)
        ],
        "calibration": {
            "common_gain": "0",
            "common_drift_W_s": "0",
            "device_drift_W_s": "0",
            "blank_drift_W_s": "0",
        },
        "budgets": {"60": deepcopy(budget), "terminal": deepcopy(budget)},
    }


def run(data, code=0):
    p = subprocess.run(
        [sys.executable, "-IB", "-Werror", t.__file__],
        capture_output=True,
        check=False,
        timeout=10,
        input=json.dumps(data).encode(),
    )
    if p.returncode != code or p.stderr:
        raise AssertionError((p.returncode, p.stdout[:240], p.stderr))
    return json.loads(p.stdout)


class TestTrace(unittest.TestCase):
    def test_analytic_rectangular_sign_and_budget(self):
        data = pulse(4, 1)
        data["budgets"]["60"].update(
            work_in_J=["3"] * 2, leak_in_J=["-1"] * 2, wall_storage_J=["2"] * 2, independent_delta_H_J=["180"] * 2
        )
        out = run(data)
        early = out["windows"]["60"]
        self.assertEqual(early["device_J"], ["240"] * 2)
        self.assertEqual(early["blank_J"], ["60"] * 2)
        self.assertEqual(early["net_bath_J"], ["180"] * 2)
        self.assertEqual(early["corrected_heat_J"], ["177"] * 2)
        self.assertEqual(early["delta_H_J"], ["180"] * 2)
        self.assertEqual(early["corrected_J_per_active_g"], ["177/100"] * 2)
        self.assertEqual(early["corrected_J_per_device_g"], ["177/110"] * 2)
        self.assertEqual(out["windows"]["terminal"]["corrected_heat_J"], ["360"] * 2)
        self.assertFalse(out["admitted"])
        self.assertEqual(out["grants"], [])
        data["budgets"]["60"]["independent_delta_H_J"] = ["200"] * 2
        self.assertIn("imbalance", run(data, 2)["cause"])

    def test_triangle_crossing_cutoff_has_interior_maximum(self):
        data = pulse()
        data["activation_s"] = ["0", "10"]
        data["samples_s_W_W"] = [
            [str(x), str(v), "0"] for x, v in [(-10, 0), (-5, 0), (0, 0), (35, 7), (70, 0), (90, 0), (130, 0)]
        ]
        out = run(data)["windows"]
        # Triangle area 245. At either extreme remove a triangle of area 10.
        # At t0=5 the omitted area is two triangles of area 2.5.
        self.assertEqual(out["60"]["corrected_heat_J"], ["235", "240"])
        self.assertEqual(out["terminal"]["corrected_heat_J"], ["235", "245"])

    def test_joint_calibration_and_tail(self):
        data = pulse(2, 2)
        data["calibration"].update(common_gain="0.1", common_drift_W_s="0.01")
        data["budgets"]["terminal"].update(tail_device_J="1", tail_blank_J="2", response_device_J="0.5")
        out = run(data)["windows"]
        self.assertEqual(out["60"]["corrected_heat_J"], ["0", "0"])
        self.assertEqual(out["60"]["device_J"], ["171/2", "309/2"])
        self.assertEqual(out["terminal"]["corrected_heat_J"], ["-7/2", "7/2"])
        self.assertEqual(out["terminal"]["independent_closure"], "untested")

    def test_actuation_artifact_and_genuine_pulse_losing_on_mass(self):
        control, artifact, heavy = [run(x)["windows"]["60"] for x in (pulse(), pulse(4, 4), pulse(3, 0, 100))]

        def lower(out, k):
            return F(out[k][0])

        self.assertEqual(lower(artifact, "device_J"), 2 * lower(control, "device_J"))
        self.assertEqual(lower(artifact, "corrected_heat_J"), 0)
        self.assertGreater(lower(heavy, "corrected_J_per_active_g"), lower(control, "corrected_J_per_active_g"))
        self.assertLess(lower(heavy, "corrected_J_per_device_g"), lower(control, "corrected_J_per_device_g"))

    def test_invalid_or_missing_support(self):
        for field, value in (
            ("blank_hardware", "other"),
            ("active_g", None),
            ("active_g", ["0", "1"]),
            ("max_gap_s", "30"),
            ("activation_s", ["0", "11"]),
            ("baseline_s", ["1", "5"]),
        ):
            with self.subTest(field=field):
                self.assertTrue(run(dict(pulse(), **{field: value}), 2)["fix"])
        for index, value in ((0, "0"), (1, None), (2, "censored")):
            data = pulse()
            data["samples_s_W_W"][3][index] = value
            self.assertTrue(run(data, 2)["refusal"])
        data = pulse()
        data["budgets"]["terminal"]["extra_blank_J"] = ["1", "1"]
        self.assertTrue(run(data, 2)["refusal"])

    def test_signed_cooling_and_masses(self):
        data = pulse(0, 1)
        data["active_g"] = ["99", "101"]
        w = t.integrate(data)["windows"]["60"]
        self.assertEqual(w["corrected_J_per_active_g"], ["-20/33", "-60/101"])
        data["budgets"]["60"]["wall_storage_J"][0] = "-1"
        self.assertEqual(w["budget"]["wall_storage_J"], ["0", "0"])


if __name__ == "__main__":
    unittest.main()
