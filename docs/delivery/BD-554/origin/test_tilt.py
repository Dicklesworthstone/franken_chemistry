"""Reconstruct the angular and radial tests independently, including the holdout boundary."""

import copy
import hashlib
import math
import sys
import unittest
from decimal import Decimal
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import tilt
import tilt_check as audit
import tilt_radial
import triple
from study import DomainError, read_json

ROOT = Path(__file__).resolve().parent / "diagnostics"


class Forecast(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plan = tilt.protocol()
        cls.old = score.load_diagnostic(triple.SCORE)["comparison"]["rows"]

    def test_unexposed_order(self):
        jobs = self.plan["jobs"]
        self.assertEqual(len(jobs), 21)
        self.assertEqual(self.plan["radii_A"], [2.95, 3.96])
        self.assertTrue({x["r_A"] for x in self.old}.isdisjoint(self.plan["radii_A"]))
        for k, subset in ((slice(2, 8), [1, 4, 7]), (slice(8, 20), [0, 2, 3, 5, 6, 8])):
            self.assertEqual(jobs[k], [["tz", i, r] for r in (2.95, 3.96) for i in subset])
        self.assertEqual(jobs[-1], ["tight", 0, 2.95])
        self.assertEqual(self.plan["limits"]["fraction_of_each_mae"], 0.5)
        self.assertEqual(self.plan["limits"]["relative_shell"], 0.02)

    def test_radial_interpolation(self):
        prior = {(x["pose"], x["r_A"]): x["actual_K"] - x["forecast_K"] for x in self.old}
        for (i, r), value in prior.items():
            self.assertAlmostEqual(tilt_radial.interpolate(prior, i, r), value, places=13)
        for i, r in ((0, 3.1), (10, 3.1), (1, 2.69), (8, 4.56)):
            self.assertRaises(DomainError, tilt_radial.interpolate, prior, i, r)
        radial = score.load_diagnostic(tilt_radial.LOCK)
        self.assertEqual(radial, tilt_radial.design())
        grid = np.array([4.55, 3.32, 2.70])
        for x in radial["rows"]:
            r, i = x["r_A"], x["pose"]
            anchor = {1: 2, 2: 2, 3: 2, 4: 5, 5: 5, 6: 5, 7: 8, 8: 8, 9: 8}[i]
            tab = [prior[anchor, r0] * r0**6 for r0 in grid]
            scaled = np.interp(1 / r, 1 / grid, tab) + (prior[i, 3.32] - prior[anchor, 3.32]) * 3.32**6
            base = self.plan["dz_K"][self.plan["radii_A"].index(r)][i - 1]
            self.assertAlmostEqual(x["radial_K"], base + scaled / r**6, places=13)

    def test_each_decision_separately(self):
        rows = [{"actual_K": -1.0, "anchor": i % 3 == 1} for i in range(9)]
        baseline = {"mae_K": 0.05}
        adjusted = {
            "mae_K": 0.025,
            "max_K": 0.06,
            "mean_error_K": -0.02,
            "shell": [{"relative_error": 0.02} for _ in range(6)],
        }
        methods = {
            "dz_K": dict(baseline),
            "pooled_K": dict(baseline),
            "polar_K": adjusted,
            "radial_K": adjusted,
        }

        def failed(key="polar_K"):
            tests = audit.judge(rows, methods, self.plan["limits"], key)
            return {k for k, v in tests.items() if not v}

        self.assertEqual(failed(), set())
        rows[1]["actual_K"] = 1
        self.assertEqual(failed(), set())
        rows[2]["actual_K"] = 0
        self.assertEqual(failed(), {"negative"})
        rows[2]["actual_K"] = -1
        methods["pooled_K"]["mae_K"] = 0.04999
        self.assertEqual(failed(), {"pooled"})
        self.assertEqual(failed("radial_K"), set())
        methods["pooled_K"]["mae_K"] = 0.05
        methods["dz_K"]["mae_K"] = 0.04999
        self.assertEqual(failed("radial_K"), {"unchanged"})
        methods["dz_K"]["mae_K"] = methods["pooled_K"]["mae_K"] = 0.1
        for key, bad, test in (
            ("mae_K", 0.025001, "absolute"),
            ("max_K", 0.060001, "maximum"),
            ("mean_error_K", -0.020001, "mean"),
        ):
            old = adjusted[key]
            adjusted[key] = bad
            self.assertEqual(failed(), {test})
            adjusted[key] = old
        for value in (None, 0.020001):
            adjusted["shell"][-1]["relative_error"] = value
            self.assertEqual(failed(), {"shell"})
        self.assertRaises(DomainError, audit.judge, rows[:-1], methods, self.plan["limits"], "polar_K")
        adjusted["shell"] = []
        self.assertRaises(DomainError, failed)


class Result(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cfg = tilt.protocol()
        cls.raw = (ROOT / tilt.RAW).read_bytes()
        cls.sealed = (ROOT / tilt.PREDICTIONS).read_bytes()
        cls.jobs = read_json(cls.raw)["rows"]
        cls.score = audit.archived()
        cls.weights = np.array(cls.cfg["orientations"])[:, 3]

    def test_anchors_only(self):
        anchors = self.jobs[2:8]
        expected = read_json(self.sealed)
        self.assertEqual(tilt.forecast(self.cfg, anchors), expected)
        for bad in (anchors[:-1], anchors[::-1], self.jobs[2:9], self.jobs[8:14], self.jobs[:6]):
            self.assertRaises(DomainError, tilt.forecast, self.cfg, bad)
        for pos in range(6):
            changed = copy.deepcopy(anchors)
            changed[pos]["hartree"][2]["energies"][3] += 1e-7
            trial = tilt.forecast(self.cfg, changed)
            touched = [
                i
                for i, (x, y) in enumerate(zip(expected["rows"], trial["rows"], strict=True))
                if x["polar_K"] != y["polar_K"]
            ]
            self.assertEqual(touched, list(range(3 * pos, 3 * pos + 3)))
        data = read_json(self.raw)
        data["rows"][10]["hartree"][2]["energies"][3] += 1e-7
        changed = audit.evaluate(tilt.encode(data), self.sealed)
        self.assertEqual(changed["predictions_sha256"], self.score["predictions_sha256"])
        self.assertNotEqual(changed["radii"][0], self.score["radii"][0])
        self.assertEqual(changed["radii"][1], self.score["radii"][1])

    def test_all_interactions_and_errors(self):
        self.assertTrue(self.score["usable"])
        self.assertTrue(all(self.score["controls"]["checks"].values()))
        self.assertEqual(len(self.score["radii"]), 2)
        self.assertFalse(self.score["admitted"])
        self.assertEqual(self.score["grants"], [])
        energies = {tuple(z["job"]): z["hartree"] for z in self.jobs}
        for k, result in enumerate(self.score["radii"]):
            r = result["r_A"]
            actual = []
            for row in result["rows"]:
                a, b, d = energies["tz", row["pose"] - 1, r]
                u = [
                    float((Decimal(z) - Decimal(x) - Decimal(y)) * Decimal(self.cfg["hartree_K"]))
                    for x, y, z in zip(a["energies"], b["energies"], d["energies"], strict=True)
                ]
                np.testing.assert_allclose(row["interaction_K"], u, atol=1e-10, rtol=0)
                actual.append(u[3] - u[2])
            direct = np.array(actual)
            dz = np.array(self.cfg["dz_K"][k])
            diff = (direct - dz)[1::3]
            offsets = np.repeat(diff, 3)
            predictions = {
                "dz_K": dz,
                "pooled_K": dz + np.average(diff, weights=self.weights[1::3]),
                "polar_K": dz + offsets,
                "radial_K": np.array([x["radial_K"] for x in result["rows"]]),
            }
            for key, pred in predictions.items():
                stats = result["methods"][key]
                np.testing.assert_allclose([x[key] for x in result["rows"]], pred, atol=1e-10, rtol=0)
                errors = pred - direct
                selected = np.abs(errors[[0, 2, 3, 5, 6, 8]])
                self.assertAlmostEqual(stats["mae_K"], selected.mean(), places=10)
                self.assertAlmostEqual(stats["max_K"], selected.max(), places=10)
                self.assertAlmostEqual(stats["mean_error_K"], self.weights @ errors, places=10)
            np.testing.assert_allclose(
                result["radial"]["anchor_errors_K"],
                (predictions["radial_K"] - direct)[1::3],
                atol=1e-10,
                rtol=0,
            )

    def test_direct_classical_difference(self):
        for cell in self.score["radii"]:
            r = cell["r_A"]
            u = np.array([x["interaction_K"] for x in cell["rows"]])
            for key, stats in cell["methods"].items():
                pred = np.array([x[key] for x in cell["rows"]])
                for t, shell in zip(self.cfg["T_K"], stats["shell"], strict=True):
                    self.assertEqual(shell["T_K"], t)

                    def mayer(v, temp=t, radius=r):
                        return (
                            2 * math.pi * radius**2 * 0.602214076 * (1 - self.weights @ np.exp(-v / temp))
                        )

                    direct = mayer(u[:, 3]) - mayer(u[:, 2])
                    estimate = mayer(u[:, 2] + pred) - mayer(u[:, 2])
                    self.assertAlmostEqual(shell["direct"], direct, places=12)
                    self.assertAlmostEqual(shell["estimate"], estimate, places=12)
                    self.assertAlmostEqual(shell["relative_error"], abs(estimate / direct - 1), places=10)

    def test_changed_files_and_controls(self):
        tampered = read_json(self.sealed)
        tampered["rows"][0]["polar_K"] += 0.1
        forged = tilt.encode(tampered)
        self.assertRaises(DomainError, audit.evaluate, self.raw, forged)
        data = read_json(self.raw)
        data["predictions_sha256"] = hashlib.sha256(forged).hexdigest()
        self.assertRaises(DomainError, audit.evaluate, tilt.encode(data), forged)
        data = read_json(self.raw)
        data["rows"][8], data["rows"][9] = data["rows"][9], data["rows"][8]
        self.assertRaises(DomainError, audit.evaluate, tilt.encode(data), self.sealed)
        for idx, frag, control in [
            (0, 2, "recovery"),
            (8, 1, "monomer"),
            (-1, 2, "repeat"),
            (10, 2, "residual"),
            (8, 0, "symmetry"),
        ]:
            data = read_json(self.raw)
            f = data["rows"][idx]["hartree"][frag]
            if control == "residual":
                f["independent"] = 1e-4
            else:
                f["energies"][0 if control == "symmetry" else 3] += 1e-7
            changed = audit.evaluate(tilt.encode(data), self.sealed)
            self.assertFalse(changed["controls"]["checks"][control])
            self.assertEqual(changed["radii"], [])
            self.assertIsNone(changed["passed"])
            self.assertIsNone(changed["radial_passed"])


if __name__ == "__main__":
    unittest.main()
