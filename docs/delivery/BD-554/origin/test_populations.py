"""Exact finite ensembles, adversarial inputs and the archived nitrogen calculation."""

import copy
import math
import sys
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import populations as pop
import pressure
import virial
import windows
from study import DomainError, read_json

DATA = HERE / "diagnostics"


class Limits(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.grid = pressure.grid(virial.frozen("N2", "primary"))

    def sample(self, core=0.0, factor=1.0, last=2):
        temp = windows.PARAMS["temperature"]
        shell = -temp * math.log(factor)
        grid = {**self.grid, "knots": [core, 2.2], "polynomials": [[[0, 0, 0, shell]]] * 24}
        jobs = [
            {
                **windows.PARAMS,
                "n": i,
                "length": 5.0,
                "seed": 16945 + i,
                "warmup": 100,
                "steps": 1000 if core else 40,
                "activity": 0.01,
            }
            for i in range(last + 1)
        ]
        rows = windows.run(grid, jobs)
        return np.array([r["blocks"] for r in rows]).mean(axis=1)

    def test_ideal_ratios_and_factorial(self):
        data = self.sample(last=8)
        for double in [False, True]:
            logw = pop.weights(data, double)
            expected = [n * math.log(1.25 * (1 + double)) - math.lgamma(n + 1) for n in range(len(data))]
            np.testing.assert_allclose(logw, expected, atol=1e-11)
        self.assertTrue(np.all(data[:, 2] == 0))
        self.assertTrue(np.all(data[:, 5:7] == 1))

    def test_two_hard_spheres(self):
        data = self.sample(core=2.0)
        free = 1 - 4 * math.pi * 2**3 / (3 * 125)
        for double in [False, True]:
            logw = pop.weights(data, double)
            ratio = math.exp(logw[2] - logw[1])
            self.assertAlmostEqual(ratio, 1.25 * (1 + double) * free / 2, delta=0.006)
        self.assertEqual(data[2, 2], 0)

    def test_attractive_square_well(self):
        data = self.sample(core=1.0, factor=4)
        v = 4 * math.pi / (3 * 125)
        shell = v * (2.2**3 - 1)
        integral = 1 - v + 3 * shell
        for double in [False, True]:
            logw = pop.weights(data, double)
            self.assertAlmostEqual(
                math.exp(logw[2] - logw[1]) / (1 + double), 1.25 * integral / 2, delta=0.028
            )
        self.assertAlmostEqual(-data[2, 2] / (135 * math.log(4)), 4 * shell / integral, delta=0.035)

    def test_unimodal_is_unresolved(self):
        n = np.arange(128)
        z = 0.001 * 18.5**3
        x = np.ones((len(n), 9))
        x[:, 0] = z / (n + 1 + z)
        x[:, 1] = n / (n + z)
        x[:, 2] = 0
        row = pop.estimate(x, 18.5, curve=True)
        self.assertFalse(row["resolved"])
        self.assertIn("refusal", row)
        self.assertAlmostEqual(row["B2_cm3_mol"], 0, places=8)
        self.assertAlmostEqual(row["energy_gap_J_mol"], 0)
        for side in ("low", "high"):
            expected = 135 * pop.fluid.PA_PER_K_A3 * row[side + "_mol_L"] / (1000 * pop.fluid.MOLAR)
            self.assertAlmostEqual(row[side + "_mechanical_Pa"] / expected, 1, delta=0.00001)

    def test_double_peak_reweighting(self):
        p = np.full(100, 1e-7)
        p[12] = p[87] = 1
        p = p / p.sum()
        n = np.arange(len(p))
        t, branch, w = pop.balance(np.log(p / p[0]) - 0.71 * n, 49)
        self.assertAlmostEqual(t, 0.71)
        self.assertAlmostEqual(branch, math.log(0.5 / p[0]))
        np.testing.assert_allclose(w, p, atol=1e-12)
        self.assertTrue(pop.screen(w, 49)["resolved"])
        for a, b in [(12, 0), (87, 50), (87, 99), (87, 97)]:
            bad = w.copy()
            bad[a], bad[b] = bad[b], bad[a]
            self.assertFalse(pop.screen(bad, 49)["resolved"])

    def test_missing_overlap_has_no_pseudocount(self):
        for i, j in [(0, 0), (5, 1), (1, 3), (1, 4)]:
            x = np.ones((10, 9))
            x[i, j] = 0
            with self.assertRaises(DomainError):
                pop.weights(x, double=j >= 3)


class Windows(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.raw = (DATA / "N2.windows.json").read_bytes()
        cls.record = read_json(cls.raw)

    def test_real_method(self):
        result = pop.diagnose(self.raw)
        self.assertEqual(result, read_json((DATA / "populations.json").read_bytes()))
        self.assertFalse(result["admitted"])
        self.assertEqual(result["grants"], [])
        self.assertTrue(result["finite_boxes_only"])
        self.assertFalse(result["writes_to_chemdb"])
        self.assertEqual(len(result["boxes"]), 2)
        self.assertEqual(len({r["seed"] for r in self.record["rows"]}), 656)
        for box in result["boxes"]:
            r = box["primary"]
            p = np.array(r["probability"])
            cutoff = r["split_after"]
            self.assertAlmostEqual(p.sum(), 1)
            self.assertAlmostEqual(p[: cutoff + 1].sum(), 0.5)
            self.assertAlmostEqual(
                -math.log(2 * p[0]) * 135 * pop.fluid.PA_PER_K_A3 / box["length_A"] ** 3,
                r["pressure_Pa"],
                places=6,
            )
            self.assertGreater(r["high_mol_L"], r["low_mol_L"])
            self.assertEqual(r["resolved"], "refusal" not in r)
            self.assertTrue(all(v >= 0 for v in box["block_SE"].values()))
            self.assertEqual(len(box["seed_runs"]), 2)
            self.assertEqual(len(box["other_dividers"]), 2)

    def test_seeded_replay(self):
        indices = (0, 1, 6, 32, 257)
        jobs = list(windows.tasks())
        mesh = pressure.grid(virial.frozen("N2", "primary"))
        actual = windows.run(mesh, [jobs[j] for j in indices])
        for j, row in zip(indices, actual, strict=True):
            np.testing.assert_allclose(self.record["rows"][j]["blocks"], row["blocks"], atol=1e-9, rtol=1e-11)

    def test_wrong_protocol(self):
        for key, bad in [
            ("post_reveal", False),
            ("admitted", True),
            ("grants", ["all"]),
            ("model", "primary"),
            ("parent_sha256", "x"),
            ("parameters", {}),
            ("lengths_A", [21.5, 18.5]),
        ]:
            with self.subTest(key=key), self.assertRaises(DomainError):
                pop.samples({**self.record, key: bad})

    def test_bad_samples(self):
        for field, bad in [("n", False), ("seed", 999), ("blocks", [])]:
            rows = self.record["rows"].copy()
            rows[0] = {**rows[0], field: bad}
            with self.assertRaises(DomainError):
                pop.samples({**self.record, "rows": rows})
        for i, bad in [(0, True), (1, 0.2), (2, -2), (3, 0.3), (5, -1), (8, -2)]:
            rows = self.record["rows"].copy()
            rows[0] = copy.deepcopy(rows[0])
            rows[0]["blocks"][0][i] = bad
            with self.assertRaises(DomainError):
                pop.samples({**self.record, "rows": rows})


if __name__ == "__main__":
    unittest.main()
