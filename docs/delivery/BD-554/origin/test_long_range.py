"""Independent controls for the 19–40 Å test and the follow-up on solver precision."""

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
import coupled
import long_range
import long_range_check as shell
import score
import tail_precision_check as precision
import triangle
from study import DomainError


class OuterShell(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock = score.load_diagnostic("H2.tail-lock.json")
        cls.raw = score.load_diagnostic("H2.tail.json")
        cls.result = score.load_diagnostic("H2.tail-score.json")
        _, cls.w, cls.inner = long_range.parent()

    def test_known_powers(self):
        a = np.linspace(-0.002, 0.002, 9)
        a -= self.w @ a
        b = np.linspace(-0.005, -0.001, 9)
        x = 19 / np.array([16, 19])
        fit = long_range.predict(np.outer(a, x**5) + np.outer(b, x**6), self.w)
        np.testing.assert_allclose(fit, np.column_stack((a, b)), atol=1e-15)
        x = 19 / shell.KNOTS
        obj = shell.Shell(np.outer(a, x**5) + np.outer(b, x**6))
        r = np.linspace(19, 40, 111)
        energies = obj.energy(r, np.arange(9)[:, None])
        np.testing.assert_allclose(
            energies, np.outer(a, (19 / r) ** 5) + np.outer(b, (19 / r) ** 6), atol=1e-15
        )
        expected = 2 * math.pi * 0.602214076 * 19**3 * (self.w @ b) * (1 - (19 / 40) ** 3) / 300
        self.assertAlmostEqual(obj.integrate(100, self.w)["first_order"], expected, places=12)
        zero = shell.Shell(np.zeros((9, 5)))
        self.assertEqual(zero.integrate(100, self.w)["classical"], 0.0)
        self.assertRaises(DomainError, obj.energy, np.array([40.1]), 0)
        self.assertRaises(DomainError, shell.Shell, np.full((9, 5), np.nan))

    def test_rotor_symmetry(self):
        rng = np.random.default_rng(177)
        u, v, axis = [triangle.unit_vectors(rng.random((100, 2))) for _ in range(3)]
        bins = triangle.angular_bins(2, 3)
        cells = triangle.cells(u, v, axis, *bins)
        for a, b, z in ((-u, v, axis), (v, u, -axis), (u, -v, -axis)):
            np.testing.assert_array_equal(triangle.cells(a, b, z, *bins), cells)
        self.assertAlmostEqual(self.w @ np.array(self.lock["coefficients_K"])[:, 0], 0, places=14)

    def test_unchanged_forecast(self):
        self.assertEqual(self.lock, long_range.design())
        values = shell.validate(self.raw, self.lock)
        np.testing.assert_array_equal(values, self.result["direct_K"])
        errors = self.lock["predicted_K"] - values
        np.testing.assert_array_equal(errors, self.result["signed_K"])
        np.testing.assert_array_equal(
            abs(errors) <= np.maximum(5e-6, 0.05 * abs(values)), self.result["within"]
        )
        self.assertEqual(self.result["within_count"], 0)
        self.assertFalse(self.result["admitted"] or self.result["writes_to_chemdb"] or self.result["grants"])

    def test_quantum_subtraction(self):
        rng = np.random.default_rng(138)
        base = rng.uniform(-0.1, 0.2, (32, 64))
        base[12, 8] = np.inf
        v = rng.uniform(-1e-4, 1e-4, base.shape)
        np.testing.assert_allclose(
            shell.gap_delta(base, v), coupled.gap(base + v) - coupled.gap(base), atol=1e-15
        )
        np.testing.assert_array_equal(shell.gap_delta(base, 0 * v), np.zeros((32, 3)))
        self.assertRaises(DomainError, shell.summarize, [], self.w, 100, np.zeros((7, 2, 3)))

    def test_paired_blocks(self):
        for row in self.result["rows"]:
            d = np.array(row["quantum_minus_classical"])
            self.assertEqual(d.shape, (8, 2, 3))
            for i, k in enumerate(("predicted", "direct")):
                for j, stat in enumerate(row[k]["quantum"]):
                    self.assertAlmostEqual(stat["mean"], row[k]["classical"] + d[:, i, j].mean())
                    self.assertAlmostEqual(stat["SE"], d[:, i, j].std(ddof=1) / math.sqrt(8))
            delta = d[:, 0, -1] - d[:, 1, -1]
            self.assertAlmostEqual(row["quantum_error"]["SE"], delta.std(ddof=1) / math.sqrt(8))
            self.assertAlmostEqual(row["quantum_error"]["mean"], row["classical_error"] + delta.mean())
            self.assertFalse(row["within_prediction"])
            self.assertEqual(row["within_size"], row["T_K"] >= 200)

    def test_incomplete(self):
        for key, bad in (
            ("r_A", [19, 22, 26, 32]),
            ("workers", False),
            ("curves", self.raw["curves"][::-1]),
            ("basis", self.raw["basis"][::-1]),
            ("admitted", True),
            ("elapsed_s", 1e9),
        ):
            self.assertRaises(DomainError, shell.validate, {**self.raw, key: bad}, self.lock)
        for channel, v in [(0, True), (1, math.inf)]:
            malformed = copy.deepcopy(self.raw)
            malformed["curves"][4]["energies_K"][3][channel][0] = v
            self.assertRaises(DomainError, shell.validate, malformed, self.lock)

    def test_precision_archive(self):
        raw = score.load_diagnostic("H2.precision.json")
        result = score.load_diagnostic("H2.precision-score.json")
        self.assertEqual(precision.evaluate((HERE / "diagnostics/H2.precision.json").read_bytes()), result)
        self.assertRaises(DomainError, shell.validate, raw, self.lock)
        for k, bad in (
            ("tolerances", {}),
            ("r_A", self.raw["r_A"]),
            ("unfitted_5Z_HF_K", [True, 0]),
            ("schema", self.raw["schema"]),
            ("unfitted_index", False),
        ):
            self.assertRaises(DomainError, precision.evaluate, json.dumps({**raw, k: bad}).encode())
        for key, control in zip(("MP2_5Z", "correction_TZ"), (2e-5, 2e-4), strict=True):
            avg = sum(abs(r[-1]) for r in result["changes_K"][key]) / 9
            self.assertEqual(result["predictions"][key], avg < control if key == "MP2_5Z" else avg > control)
        diff = raw["unfitted_5Z_HF_K"][1] - raw["curves"][0]["energies_K"][-1][0][0]
        self.assertEqual(result["predictions"]["HF_5Z"], abs(diff) > 5e-5)

    def test_independent_classical(self):
        archive = score.load_diagnostic("H2.precision-score.json")
        edge = self.inner[:, -1]
        tight = np.array(archive["tighter_K"])
        for label, grid in [
            ("tight", tight),
            ("same_edge", np.column_stack([edge, tight[:, 1:]])),
            ("old", np.column_stack([edge, self.result["direct_K"]])),
        ]:
            # Independent interpolation in reciprocal distance and adaptive quadrature in real distance.
            r = shell.KNOTS[::-1]
            scaled = grid[:, ::-1] * r**5
            for row in archive["rows"]:

                def integrand(z, r=r, scaled=scaled, row=row):
                    u = [np.interp(1 / z, 1 / r, y) / z**5 for y in scaled]
                    return z * z * (self.w @ (-np.expm1(-np.asarray(u) / row["T_K"])))

                value = quad(integrand, 19, 40, points=[22, 26, 32])[0] * 2 * math.pi * 0.602214076
                self.assertAlmostEqual(value, row[label]["classical"], places=11)


if __name__ == "__main__":
    unittest.main()
