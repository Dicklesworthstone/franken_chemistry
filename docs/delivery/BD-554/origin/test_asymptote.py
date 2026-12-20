"""Physical limits, holdout isolation and rejection tests for the H₂ asymptote."""

import copy
import json
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.integrate import quad

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import asymptote as plan
import dissociation
import dissociation_check as study
import matched_tail as model
import score
from study import DomainError


class Powers(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.w = np.array(dissociation.protocol()["orientations"])[:, 3]

    def test_exact_expansion(self):
        coeff = np.random.default_rng(939).normal(size=(9, 4)) * 0.001
        coeff[:, ::2] -= self.w @ coeff[:, ::2]
        train = coeff @ np.array([[(19 / r) ** i for r in plan.TRAIN] for i in range(5, 9)])
        found = plan.fit(train, self.w)
        np.testing.assert_allclose(found, coeff, atol=1e-14)
        np.testing.assert_allclose(plan.predict(found, [19.0])[:, 0], train[:, -1], atol=1e-14)
        np.testing.assert_allclose(self.w @ found[:, ::2], 0.0, atol=1e-17)
        self.assertRaises(DomainError, plan.predict, found, 18.999)
        self.assertRaises(DomainError, plan.fit, train, self.w * 0.99)
        self.assertRaises(DomainError, plan.fit, train[:, :-1], self.w)
        self.assertRaises(DomainError, plan.fit, train, np.full(9, math.nan))

    def test_integrate_to_infinity(self):
        coeff = np.zeros((9, 4))
        self.assertEqual(study.exterior(coeff, self.w, 100), 0.0)
        for i in range(4):
            a = coeff.copy()
            a[:, i] = -0.005
            power = i + 5
            result = study.exterior(a, self.w, 100)
            value = quad(
                lambda r, p=power: -(r**2) * math.expm1(0.00005 * (19 / r) ** p), 19, math.inf, epsabs=1e-13
            )[0]
            self.assertAlmostEqual(result, value * 2 * math.pi * 0.602214076, places=12)
            self.assertAlmostEqual(
                result,
                study.exterior(a, self.w, 100, high=40) + study.exterior(a, self.w, 100, low=40),
                places=12,
            )
        self.assertRaises(DomainError, study.exterior, a, self.w, 0)

    def test_radial_jacobian(self):
        # On the exterior, test 1/r^4 exactly since its transformed density is constant.
        r, w = model.anchors(np.random.default_rng(51), 8192)
        self.assertTrue(r.min() > 0 and r.max() > 400)
        self.assertAlmostEqual(
            (w[r >= 40] / r[r >= 40] ** 4).sum(), 2 * math.pi * 0.602214076 / 40, places=13
        )
        self.assertAlmostEqual((w[r < 40] / r[r < 40] ** 2).sum(), 2 * math.pi * 0.602214076 * 40, places=11)
        self.assertRaises(DomainError, model.anchors, np.random.default_rng(51), 128.0)

    def test_switch(self):
        for start in model.STARTS:
            h = 1e-5
            x = model.blend(np.array([0, start, start + h, 19 - h, 19, 25]), start)
            np.testing.assert_array_equal(x[[0, 1, 4, 5]], [0, 0, 1, 1])
            self.assertTrue(np.all(np.diff(x) >= 0))
            self.assertLess(x[2] / h, 4e-6)
            self.assertLess((1 - x[3]) / h, 4e-6)
        self.assertRaises(DomainError, model.blend, np.array([13.0]), 19.0)


class Record(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.raw = score.load_diagnostic("H2.direct.json")
        cls.result = score.load_diagnostic("H2.asymptote-score.json")
        cls.lock = dissociation.protocol()
        cls.w = np.asarray(cls.lock["orientations"])[:, 3]

    def test_training_only(self):
        training = {**self.raw, "rows": self.raw["rows"][:36]}
        answer = study.evaluate(json.dumps(training).encode(), prediction=True)
        self.assertEqual(answer["forecast_K"], self.result["forecast_K"])
        self.assertRaises(DomainError, study.evaluate, json.dumps(training).encode())
        altered = copy.deepcopy(self.raw)
        for row in altered["rows"][36:]:
            row["energies_K"][-1] += 10.0
        self.assertEqual(study.evaluate(json.dumps(altered).encode(), prediction=True), answer)

    def test_no_integral_after_failure(self):
        for job in [["direct", 0, 40.0], ["repeat", 4, 19.0], ["direct", 7, 400.0]]:
            altered = copy.deepcopy(self.raw)
            index = self.lock["jobs"].index(job)
            altered["rows"][index]["energies_K"][-1] += 0.001
            result = study.evaluate(json.dumps(altered).encode())
            self.assertEqual(result["rows"], [])
            self.assertFalse(result["usable"])
            self.assertRaises(DomainError, model.coefficients, result)

    def test_metadata(self):
        for key, bad in [
            ("admitted", True),
            ("n_ao", 91),
            ("frozen_core_per_H", False),
            ("lock", "other"),
            ("tolerances", [1]),
            ("peak_worker_MiB", 9999),
            ("basis", "other"),
            ("rows", self.raw["rows"][::-1]),
        ]:
            self.assertRaises(DomainError, study.rows, {**self.raw, key: bad}, self.lock)
        for value in [True, math.nan, math.inf]:
            bad = copy.deepcopy(self.raw)
            bad["rows"][-1]["energies_K"][3] = value
            self.assertRaises(DomainError, study.rows, bad, self.lock)
        bad = copy.deepcopy(self.raw)
        bad["rows"][0]["job"][1] = False
        self.assertRaises(DomainError, study.rows, bad, self.lock)

    def test_independent_errors(self):
        data = study.rows(self.raw, self.lock)
        self.assertEqual(len(data), 105)
        actual = np.array([[data["direct", i, r][3] for r in plan.TEST] for i in range(9)])
        diff = np.asarray(self.result["forecast_K"]) - actual
        e = self.result["energy"]
        np.testing.assert_array_equal(e["within"], abs(diff) <= np.maximum(5e-6, 0.05 * abs(actual)))
        np.testing.assert_array_equal(
            e["mean_within"], abs(self.w @ diff) <= np.maximum(0.5e-6, 0.02 * abs(self.w @ actual))
        )
        for row in self.result["controls"]:
            direct, hybrid, fitted = map(np.array, (row["direct_K"], row["hybrid_K"], row["fitted_K"]))
            np.testing.assert_allclose(hybrid - direct, row["fit_correlation_K"], atol=1e-16)
            np.testing.assert_allclose(fitted - hybrid, row["fit_reference_K"], atol=1e-16)
        self.assertFalse(self.result["admitted"] or self.result["grants"] or self.result["writes_to_chemdb"])


if __name__ == "__main__":
    unittest.main()
