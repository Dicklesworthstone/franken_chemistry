"""Independent log extremes, detection and vapor inventory controls."""

import json
import subprocess
import sys
import unittest
from decimal import Decimal, localcontext
from fractions import Fraction as F
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_headspace as h


def pilot(pair=("M", "T"), error="0"):
    rows = []
    forms = {a: "form-" + a for a in pair}
    for a, k in product(pair, (h.COLD, h.WARM)):
        rows.append(
            {
                "arm": a,
                "K": k,
                "event": "gas-" + a + k,
                "specimen": "charge-" + a,
                "method": "calibrated_1_decanol",
                "calibration": "standard-1",
                "form": forms[a],
                "phase": "pure_liquid" if a == "C" else "excess_crystal_and_saturated_liquid",
                "equilibrated": True,
                "gas_y": {"M": "0", "T": "0", "C": "0.00001", "water": "0", "inert": "0.99999"},
                "P_Pa": "101000",
                "standard_Pa": "100000",
                "phi_C": "100/101",
                "Z": "1",
                "volume_mL": "10",
                "sorbed_g": "0",
                "water_g": "0",
                "loss_upper_g": "0.0001",
                "correction_Pa": "0",
                "bounds_include_matrix_and_loss": True,
                "lod_Pa": "0.1",
                "individual_Pa": error,
                "offset_Pa": {},
                "gain": {},
                "censored": False,
            }
        )
    return {
        "origin": "synthetic",
        "pair": list(pair),
        "forms": forms,
        "rows": rows,
        "budget_J_g": "1",
        "common_relative_scale": "0",
        "support": "simultaneous_box",
    }


class TestHeadspace(unittest.TestCase):
    def test_exhaustive_and_threshold(self):
        result = h.qualify(pilot(error="0.01"))
        with localcontext() as ctx:
            ctx.prec = 70
            lo, hi = map(Decimal, result["log_ratio"]["interval"])
            corners = []
            for values in product((Decimal("0.99"), Decimal("1.01")), repeat=4):
                a, b, c, d = values
                corners.append((a * d / (b * c)).ln())
            self.assertLessEqual(lo, min(corners))
            self.assertGreaterEqual(hi, max(corners))
            self.assertLess(hi - max(corners), Decimal("1e-30"))
        self.assertAlmostEqual(float(F(result["absolute_error_bound_J_g"])), 1.86832, places=4)
        self.assertAlmostEqual(float(result["standalone"]["individual_fraction"]), 0.00535, places=5)
        self.assertAlmostEqual(float(result["standalone"]["ratio_factor"]), 1.02164, places=5)
        self.assertTrue(result["stop"])
        self.assertIsNone(h.qualify(pilot(error="0.00535"))["stop"])
        self.assertTrue(h.qualify(pilot(error="0.00536"))["stop"])

    def test_dependency_drift(self):
        req = pilot()
        req["common_relative_scale"] = "0.5"
        for row in req["rows"]:
            row["gain"] = {"shared": "0.1"}
        self.assertEqual(h.qualify(req)["absolute_error_bound_J_g"], "0")
        for row, z in zip(req["rows"], ("0.1", "0", "0", "-0.1"), strict=True):
            row["gain"] = {"drift": z}
        result = h.qualify(req)
        self.assertEqual(result["log_ratio"]["residual_terms"], {"cal.drift*cal.drift": "-1/100"})
        lo, hi = map(Decimal, result["log_ratio"]["interval"])
        self.assertEqual(hi, 0)
        self.assertLess(lo, 0)
        req["rows"][3]["gain"] = {"drift": "0.1"}
        self.assertTrue(h.qualify(req)["stop"])

    def test_common_scale_requires_common_calibration(self):
        p = pilot()
        p["common_relative_scale"] = "0.2"
        p["rows"][0]["calibration"] = "separate"
        self.assertIn("shared scale", h.assess(p)["stop"]["cause"])
        p["common_relative_scale"] = "0"
        p["rows"][0]["gain"] = {"separate": "0.2"}
        self.assertIn("precision", h.assess(p)["stop"]["cause"])

    def test_exact_converted_center_and_raw_limit(self):
        p = pilot()
        phi = "1.1234567891234567891234567"
        p["rows"][0]["phi_C"] = phi
        out = h.qualify(p)
        self.assertIsNone(out["stop"])
        self.assertEqual(F(out["log_ratio"]["subtracted_factor"]), F(phi) * F("1.01"))
        p["rows"][0]["phi_C"] = phi + "0000000"
        self.assertTrue(h.assess(p)["stop"])

    def test_near_unity_has_finite_printable_bounds(self):
        p = pilot()
        for row in p["rows"]:
            row["phi_C"] = "1.00000000000000000000001"
            row["gas_y"].update(C="0.0000100000000000000000000001", inert="0.9999899999999999999999999999")
        # Expanding (1 + e)(1 - e) leaves a residual smaller than 34 decimal places.
        p["rows"][1]["phi_C"] = p["rows"][2]["phi_C"] = "1"
        p["rows"][3]["phi_C"] = "0.99999999999999999999999"
        out = h.qualify(p)
        lo, hi = map(F, out["log_ratio"]["interval"])
        self.assertLess(lo, 0)
        self.assertEqual(hi, 0)
        self.assertIsNone(out["stop"])

    def test_missing_calibration_and_pure_carrier(self):
        for a in ("M", "T"):
            self.assertIsNone(h.qualify(pilot((a, "C")))["stop"])
        for k, v in [
            ("phase", "crystal"),
            ("method", "peak_area"),
            ("form", "new"),
            ("equilibrated", False),
            ("censored", True),
            ("standard_Pa", "101000"),
            ("P_Pa", "101"),
            ("bounds_include_matrix_and_loss", False),
            ("water_g", "0.02"),
            ("sorbed_g", "0.02"),
            ("loss_upper_g", "0"),
            ("lod_Pa", "1"),
            ("volume_mL", "0"),
            ("phi_C", "0"),
            ("K", "293"),
            ("specimen", "charge-M"),
            ("gas_y", {}),
            ("individual_Pa", "1"),
        ]:
            req = pilot(("M", "C"))
            req["rows"][-1][k] = v
            with self.subTest(k=k):
                result = h.assess(req)
                self.assertIn(h.FALLBACK, result["stop"]["fix"])
                self.assertEqual(len(result["detection"]), 4)

    def test_cli_censor_and_resolution(self):
        req = pilot()
        for censored in (False, True):
            req["rows"][0]["censored"] = censored
            run = subprocess.run(
                [sys.executable, "-IB", "-Werror", h.__file__],
                capture_output=True,
                check=True,
                input=json.dumps(req).encode(),
                timeout=10,
            )
            result = json.loads(run.stdout)
            self.assertEqual(bool(result["stop"]), censored)
            self.assertFalse(result["admitted"])


if __name__ == "__main__":
    unittest.main()
