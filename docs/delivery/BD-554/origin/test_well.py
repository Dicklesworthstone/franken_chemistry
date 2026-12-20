"""Independent checks on the sparse forecast, electronic controls and matched thermodynamics."""

import copy
import json
import math
import sys
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import angular_transfer
import explore
import score
import well
import well_check as energy
import well_lock as plan
import well_paths as paths
import well_predict as forecast
from study import DomainError


class Design(unittest.TestCase):
    def test_denominators(self):
        lock = well.protocol()
        self.assertEqual(len(set(map(tuple, lock["jobs"]))), 346)
        self.assertEqual(sum(job[0] == "fit" for job in lock["jobs"]), 234)
        for name in ("fine", "orientations"):
            weights = np.asarray(lock[name])[:, 3]
            self.assertAlmostEqual(sum(weights), 1)
            self.assertGreater(min(weights), 0)

    def test_symmetric_rank_two(self):
        lock = well.protocol()
        saved = score.load_diagnostic("H2.well-prediction.json")["angular"]
        u, v, d, w = forecast.directions(lock["fine"])
        c = np.asarray(saved["coefficients_K"])
        expected = saved["predicted_K"]["harmonics"]
        for x, y, z in [(u, v, d), (-u, v, d), (u, -v, d), (v, u, -d), (v, u, d)]:
            np.testing.assert_allclose(forecast.harmonics(x, y, z) @ c, expected, rtol=0, atol=1e-12)
        self.assertAlmostEqual(w @ expected, saved["predicted_K"]["constant"][0])
        coarse = forecast.directions(lock["orientations"])
        fields = forecast.harmonics(*coarse[:3])
        # Every representable angular dependence should transfer exactly, including signed ones.
        for j, column in enumerate(fields.T):
            values = forecast.angles(lock, column)["predicted_K"]["harmonics"]
            np.testing.assert_allclose(values, forecast.harmonics(u, v, d)[:, j], atol=1e-12)

    def test_angular_transfer_limits(self):
        lock = well.protocol()
        a, b = angular_transfer.reference(lock)
        np.testing.assert_array_equal(angular_transfer.grid(lock, a), b)
        np.testing.assert_allclose(angular_transfer.grid(lock, a + 0.75), b + 0.75, atol=1e-11, rtol=0)
        rng = np.random.default_rng(6921)
        x, y = rng.normal(size=(2, 9))
        coarse, fine = a[:, 7], b[:, 7]
        both = angular_transfer.transfer(lock, coarse + x + y, coarse, fine)
        parts = sum(angular_transfer.transfer(lock, coarse + v, coarse, fine) - fine for v in (x, y))
        np.testing.assert_allclose(both - fine, parts, rtol=0, atol=1e-12)
        self.assertAlmostEqual(
            np.asarray(lock["fine"])[:, 3] @ parts, np.asarray(lock["orientations"])[:, 3] @ (x + y)
        )
        self.assertRaises(DomainError, angular_transfer.grid, lock, b)

    def test_constant_end_ratios_and_anchors(self):
        record = score.load_diagnostic("H2.well-prediction.json")
        delta = np.asarray(record["samples_K"])
        base = plan.prior()[2]
        prediction = np.asarray(record["predicted_K"])
        for j, r in enumerate(plan.ANCHORS):
            np.testing.assert_allclose(prediction[:, plan.R.index(r)], delta[:, j], atol=1e-12, rtol=0)
        for k, r in enumerate(plan.R):
            if r < 2.7 or r > 4.8:
                a = 0 if r < 2.7 else -1
                ratio = delta[:, a] / base[:, plan.R.index(plan.ANCHORS[a])]
                np.testing.assert_allclose(prediction[:, k], ratio * base[:, k], atol=1e-12, rtol=0)
        self.assertRaises(DomainError, plan.sparse, np.zeros_like(base), delta)

    def test_inclusive_thresholds_and_indices(self):
        lock = well.protocol()
        actual = np.tile([0.0, -10.0], (9, 1))
        approx = actual + [0.2, 1.0]
        self.assertTrue(energy.errors(lock, [2.95, 3.15], approx, actual)["within"])
        approx[2, 0] = np.nextafter(0.2, 1.0)
        approx[4, 1] = -11.0001
        self.assertEqual(energy.errors(lock, [2.95, 3.15], approx, actual)["misses"], [[2, 2.95], [4, 3.15]])

    def test_split_with_cancellation(self):
        base = np.arange(24, dtype=float).reshape(8, 3)
        blocks = {"tz": base, "qz": base + 1, "ccsd_only": base - 3, "triples_only": base + 2}
        result = paths.contributions(blocks)
        self.assertEqual(result["triples"], {"mean": 3.0, "SE": 0.0})
        self.assertEqual(result["ccsd"]["mean"], -2.0)
        self.assertTrue(result["triples_larger"])
        self.assertEqual(result["absolute_gap"]["mean"], 1.0)
        blocks["qz"] = base
        self.assertFalse(paths.contributions(blocks)["triples_larger"])

    def test_paired_sign_and_uncertainty(self):
        a = np.ones(8)
        self.assertFalse(
            paths.estimates({"qz": a * 0.01, "sparse": -a * 0.01}, well.protocol())["sparse"]["within"]
        )
        b = np.arange(8) * 0.1
        self.assertTrue(
            paths.estimates({"qz": a + b, "sparse": a + b + 0.19}, well.protocol())["sparse"]["within"]
        )
        self.assertFalse(
            paths.estimates({"qz": a, "sparse": a + b - 0.35}, well.protocol())["sparse"]["within"]
        )


class Electronic(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.raw = score.load_diagnostic("H2.well.json")
        cls.lock = well.protocol()
        cls.test = score.load_diagnostic("H2.well-score.json")

    def test_forecast_and_score(self):
        self.assertEqual(energy.evaluate((HERE / "diagnostics/H2.well.json").read_bytes()), self.test)
        self.assertEqual(
            forecast.predict(self.raw["rows"][:27]), score.load_diagnostic("H2.well-prediction.json")
        )
        self.assertRaises(DomainError, forecast.predict, self.raw["rows"][:28])
        self.assertTrue(self.test["integrate"])
        for key in ("admitted", "writes_to_chemdb"):
            self.assertIs(self.test[key], False)
        self.assertEqual(self.test["grants"], [])

    def test_reject_malformed(self):
        for key, value in [
            ("frozen_core_per_H", False),
            ("workers", 7),
            ("previous_s", -1),
            ("elapsed_s", 2700),
            ("lock", ""),
            ("writes_to_chemdb", 0),
            ("grants", ["phase"]),
        ]:
            self.assertRaises(DomainError, energy.records, {**self.raw, key: value}, self.lock)
        for index, key, value in [
            (0, "job", ["fit", False, 2.7]),
            (40, "job", self.raw["rows"][41]["job"]),
            (12, "wall_s", -1),
            (100, "energies_K", [0, 0, 0, True]),
            (12, "peak_MiB", 2380),
        ]:
            data = copy.deepcopy(self.raw)
            data["rows"][index][key] = value
            self.assertRaises(DomainError, energy.records, data, self.lock)

    def test_refuse_changes(self):
        def changed(job, component):
            data = copy.deepcopy(self.raw)
            data["rows"][self.lock["jobs"].index(job)]["energies_K"][component] += 1
            return energy.evaluate(json.dumps(data).encode())

        self.assertRaises(DomainError, changed, ["fit", 1, 2.7], 3)
        for job, col in [
            (["repeat", 4, 3.32], 2),
            (["stock", 4, 3.32], 3),
            (["fit", 7, 9.0], 1),
            (["tz", 8, 2.95], 0),
        ]:
            bad = changed(job, col)
            self.assertFalse(bad["integrate"])
            self.assertIsNone(bad["angular"]["harmonic_within"])
        ref = changed(["direct_tz", 4, 3.32], 3)
        self.assertFalse(ref["controls"]["reference_within"])
        self.assertIsNone(ref["angular"]["within"])
        self.assertIsNone(ref["transfer"]["within"])

    def test_transfer_errors(self):
        record = score.load_diagnostic("H2.angular-transfer.json")
        self.assertEqual(record, angular_transfer.design(self.raw["rows"][:27]))
        actual = [r["energies_K"][3] for r in self.raw["rows"] if r["job"][0] == "fine"]
        self.assertEqual(len(actual), 24)
        self.assertEqual(self.test["transfer"]["actual_K"], actual)
        self.assertEqual(len(self.test["angular"]["actual_K"]), 24)
        for k, pred in record["predicted_K"].items():
            err = np.subtract(pred, actual)
            w = np.asarray(self.lock["fine"])[:, 3]
            stats = self.test["transfer"]["methods"][k]
            self.assertAlmostEqual(stats["rms_K"], math.sqrt(w @ err**2))
            self.assertEqual(stats["max_K"], max(abs(err)))

    def test_held_out_and_fine_errors(self):
        record = score.load_diagnostic("H2.well-prediction.json")
        data = {tuple(row["job"]): row["energies_K"] for row in self.raw["rows"]}
        misses = []
        for i in range(9):
            for r in record["reserved_A"]:
                _, mp2, _, cc = data["fit", i, r]
                error = record["predicted_K"][i][plan.R.index(r)] - (cc - mp2)
                if abs(error) > max(0.2, 0.1 * abs(cc - mp2)):
                    misses.append([i, r])
        self.assertEqual(self.test["reserved"]["sparse"]["misses"], misses)
        self.assertEqual(self.test["reserved"]["sparse"]["count"], 207)
        self.assertEqual(self.test["radial"]["count"], 27)

        def delta(key, i):
            _, m, _, c = data[key, i, 3.32]
            return c - m

        for name, pred in record["angular"]["predicted_K"].items():
            rms = math.sqrt(
                math.fsum(
                    row[3] * (delta("fine", i) - delta("fine_tz", i) - pred[i]) ** 2
                    for i, row in enumerate(self.lock["fine"])
                )
            )
            self.assertAlmostEqual(rms, self.test["angular"]["methods"][name]["rms_K"])


class Virial(unittest.TestCase):
    def test_split_and_paired_se(self):
        _, record = score.hydrogen_well()
        prior = score.hydrogen_tail()[0]
        for row, old in zip(record["rows"], prior["rows"], strict=True):
            b = {k: np.asarray(v) for k, v in row["blocks"].items()}
            terms = paths.split(b)
            np.testing.assert_allclose(
                terms["ccsd"] + terms["triples"], b["qz"] - b["tz"], atol=1e-10, rtol=0
            )
            self.assertEqual(b["qz"].shape, (8, 3))
            for key in ("fine", "smooth"):
                change = (b[key] - b["qz"])[:, -1]
                self.assertAlmostEqual(change.mean(), row["angular"][key]["mean"])
                self.assertAlmostEqual(change.std(ddof=1) / math.sqrt(8), row["angular"][key]["SE"])
            for name, x in terms.items():
                stats = row["terms"][name]
                self.assertAlmostEqual(stats["mean"], x[:, -1].mean())
                self.assertAlmostEqual(stats["SE"], np.std(x[:, -1], ddof=1) / math.sqrt(8))
            self.assertAlmostEqual(
                sum(row["bands"]["qz"]["signed"]), row["classical_terms"]["total"], places=8
            )
            new = row["matched"]
            self.assertEqual(old["seeds"], new["seeds"])
            self.assertFalse(set(old["seeds"]) & set(row["seeds"]))
            self.assertAlmostEqual(new["shift"]["mean"], new["quantum"]["mean"] - old["quantum"]["mean"])
            outer = np.subtract(new["quantum_minus_classical"], old["quantum_minus_classical"])[:, 0, -1]
            self.assertAlmostEqual(
                new["shift"]["SE"],
                math.sqrt((np.var(outer, ddof=1) + np.var(terms["total"][:, -1], ddof=1)) / 8),
            )
            self.assertAlmostEqual(
                row["quantum_error"]["sparse"]["paired_SE"],
                np.std((b["sparse"] - b["qz"])[:, -1], ddof=1) / math.sqrt(8),
            )

    def test_offline_consumers(self):
        _, record = score.hydrogen_well()
        chart = explore.well_series()
        comparison = score.diagnostics({"species": "H2", "B2_cm3_mol": [[t, 0.0] for t in plan.T]})
        for row, term in zip(record["rows"], chart["terms"], strict=True):
            t = str(row["T_K"])
            self.assertEqual(term["matched"], row["matched"]["quantum"])
            self.assertEqual(term["matched"]["mean"], comparison["well/matched/rigid"]["rows"][t]["error"])
            for name, model in record["classical"].items():
                target = row["classical"]["qz"] if name.endswith("_19") else row["matched"]["classical"]
                self.assertAlmostEqual(model["B2_cm3_mol"][t], target, places=8)


if __name__ == "__main__":
    unittest.main()
