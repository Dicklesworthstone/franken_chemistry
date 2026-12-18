"""Independent integrals, signs, assay exclusions and thermal release checks."""

import json
import subprocess
import sys
import unittest
from copy import deepcopy
from fractions import Fraction as F
from math import log
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_window as w
from test_route_headspace import pilot


def case(pair=("M", "T")):
    gas = pilot(pair)
    assays = {}
    for row in gas["rows"]:
        arm = row["arm"]
        if row["K"] == w.COLD and arm == "M":
            row["phi_C"] = "200/101"
        assays[row["event"]] = {
            "assay": "assay-" + row["event"],
            **{k: row[k] for k in ("specimen", "arm", "phase", "K", "P_Pa")},
            "form": row["form"],
            "x_solute_upper": None if arm == "C" else "0.4",
            "closed_inventory": True,
            "loss_correction_included": True,
            "reaction": False,
            "same_dry_form": True,
            "pure_carrier_liquid": True,
        }
    return {
        "MTC_g": ["51.412", "35.642", "12.946"],
        "headspace": gas,
        "assays": assays,
        "connected_G_over_T": True,
        "common_final_state": True,
        "corrected_work": True,
        "transitions_K": [],
        "thermal_control": "fresh-control",
    }


def nonideal():
    # log r(z) = a*z + b*z² + c*max(0,z-z0), z runs from zero to one in 1/T.
    req = case()
    req["transitions_K"] = ["285.15"]
    A = 12.946 / 158.285 * 8.31446261815324 / (100 * (1 / 281.15 - 1 / 293.15))
    z0 = (1 / 285.15 - 1 / 293.15) / (1 / 281.15 - 1 / 293.15)
    b, c = 0.3, -0.4
    a = log(2) - b - c * (1 - z0)
    data = {
        "origin": "synthetic",
        "specimen": "fresh-control",
        "order": "q_T minus q_M",
        "pressure_Pa": "101000",
        "MTC_g": req["MTC_g"].copy(),
        "unit": "J/active_g",
        "forms": req["headspace"]["forms"].copy(),
        "independent_preparation": True,
        "corrected_work": True,
        "segments": [],
    }
    for t, u, x, y, step in (("293.15", "285.15", 0, z0, 0), ("285.15", "281.15", z0, 1, c)):
        data["segments"].append(
            {
                "from_K": t,
                "to_K": u,
                "left": [str(A * (a + 2 * b * x + step))] * 2,
                "right": [str(A * (a + 2 * b * y + step))] * 2,
                "remainder": "0.0000000001",
            }
        )
    return req, data


def run(data):
    cli = subprocess.run(
        [sys.executable, "-IB", "-Werror", w.__file__],
        timeout=15,
        check=True,
        input=json.dumps(data).encode(),
        capture_output=True,
    )
    return json.loads(cli.stdout)


class TestWindow(unittest.TestCase):
    def test_reversal_zero_and_pure(self):
        for a, b in (("M", "T"), ("M", "C"), ("T", "C")):
            forward = case((a, b))
            reverse = case((b, a))
            forward["headspace"]["common_relative_scale"] = "0.4"
            forward["headspace"]["rows"].reverse()
            x = w.freeze(forward)
            y = w.freeze(reverse)
            self.assertEqual(x["sign"], "positive" if a == "M" else "zero")
            self.assertEqual(y["sign"], "negative" if a == "M" else "zero")
            self.assertEqual(x["order"], "q_" + b + " minus q_" + a)
            self.assertIsNone(x["point_heat"])
            self.assertAlmostEqual(
                float(F(x["mean_J_active_g"][0])), -float(F(y["mean_J_active_g"][1])), places=12
            )
            self.assertTrue(x["independent_comparison"]["fix"])

    def test_nonideal_piecewise_thermal_comparison(self):
        req, data = nonideal()
        lock = run(req)
        self.assertEqual(lock["undefined_at_K"], ["285.15"])
        out = run({"request": req, "commitment": lock["commitment"], "release": data})
        self.assertTrue(out["compatible"])
        self.assertLess(max(abs(F(v)) for v in out["residual_J_active_g"]), F(1, 10**8))
        data["segments"][0]["left"] = ["0", "0"]
        self.assertTrue(w.compare(req, lock["commitment"], data)["stop"])

    def test_pure_reference_only_when_used_and_no_vacuous_overlap(self):
        req, data = nonideal()
        for e in req["assays"].values():
            e["pure_carrier_liquid"] = None
        lock = w.freeze(req)
        data["segments"][0]["remainder"] = "10"
        out = w.compare(req, lock["commitment"], data)
        self.assertTrue(out["compatible"])
        self.assertFalse(out["within_budget"])
        self.assertTrue(out["stop"])
        pure = case(("M", "C"))
        for e in pure["assays"].values():
            e["pure_carrier_liquid"] = None
        with self.assertRaises(w.DomainError):
            w.freeze(pure)

    def test_independent_endpoint_matching(self):
        req = case()
        self.assertEqual(w.freeze(req)["sign"], "positive")
        for row in req["headspace"]["rows"]:
            row["K"] = w.COLD if row["K"] == w.WARM else w.WARM
        with self.assertRaisesRegex(w.DomainError, "unmatched"):
            w.freeze(req)
        for k, v in (("P_Pa", "100000"), ("arm", "T"), ("phase", "liquid")):
            req = case()
            first = next(iter(req["assays"].values()))
            first[k] = v
            with self.subTest(k=k), self.assertRaisesRegex(w.DomainError, "unmatched"):
                w.freeze(req)

    def test_reject_invalid_branches(self):
        for tag in (
            "depletion",
            "limit",
            "phase",
            "reaction",
            "mass",
            "history",
            "pressure",
            "standard",
            "order",
            "dry",
            "work",
            "solid",
            "reuse",
            "final",
        ):
            req = case()
            r = req["headspace"]["rows"][0]
            e = req["assays"][r["event"]]
            if tag == "depletion":
                r["volume_mL"] = "10000000"
            elif tag == "limit":
                r["censored"] = True
            elif tag == "phase":
                r["phase"] = "gas_only"
            elif tag == "reaction":
                e["reaction"] = True
            elif tag == "mass":
                req["MTC_g"][2] = "12.945"
            elif tag == "history":
                req["connected_G_over_T"] = False
            elif tag == "pressure":
                r["P_Pa"] = "101"
            elif tag == "standard":
                r["standard_Pa"] = "1"
            elif tag == "order":
                req["transitions_K"] = ["282", "290"]
            elif tag == "dry":
                e["same_dry_form"] = False
            elif tag == "work":
                req["corrected_work"] = False
            elif tag == "solid":
                e["x_solute_upper"] = "0.95"
            elif tag == "reuse":
                req["thermal_control"] = r["specimen"]
            else:
                req["common_final_state"] = False
            with self.subTest(tag=tag):
                try:
                    stop = w.freeze(req)["stop"]
                except w.DomainError as err:
                    stop = err.detail
                self.assertTrue(stop["fix"])

    def test_wrong_thermal_support_and_post_selection(self):
        req, data = nonideal()
        lock = w.freeze(req)["commitment"]
        for key, val in (
            ("unit", "J/mol"),
            ("order", "q_M minus q_T"),
            ("origin", "observed"),
            ("specimen", "charge-M"),
            ("independent_preparation", False),
        ):
            with self.assertRaises(w.DomainError):
                w.compare(req, lock, dict(data, **{key: val}))
        bad = deepcopy(data)
        bad["segments"][0]["to_K"] = "285.2"
        with self.assertRaises(w.DomainError):
            w.compare(req, lock, bad)
        req["thermal_control"] = "substitution"
        with self.assertRaises(w.DomainError):
            w.compare(req, lock, data)

    def test_model_arithmetic(self):
        cards = {
            i: w.h.mw.Solid(w.ledger.trial.MASS[i], t, h)
            for i, t, h in [(1, 310, 13000), (2, 330, 18000), (3, 270, 20000)]
        }
        out = w.ideal(cards)
        self.assertLess(out["absolute_difference_J_g"], 1e-8)
        cards[3] = w.h.mw.Solid(158.285, 288, 20000)
        with self.assertRaises(w.DomainError):
            w.ideal(cards)


if __name__ == "__main__":
    unittest.main()
