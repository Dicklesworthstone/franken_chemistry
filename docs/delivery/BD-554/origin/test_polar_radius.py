"""Independent checks on the fixed-separation polar prediction and its scoring."""

import copy
import math
import sys
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import polar
import polar_radius as plan
import polar_radius_check as audit
import score
import stretch_basis as old
import stretch_basis_check as basis
from study import DomainError


class Forecast(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock = plan.protocol()

    def test_locked_separation_and_assignments(self):
        r = self.lock["r_A"]
        self.assertEqual(r, 3.15)
        self.assertNotIn(r, [z[2] for z in old.protocol()["jobs"]])
        self.assertNotIn(r, [z[2] for z in score.hydrogen_offgrid()[0]["jobs"]])
        jobs = set(map(tuple, self.lock["jobs"]))
        self.assertEqual(len(jobs), 96)
        for i, (a, b, *_) in enumerate(self.lock["orientations"]):
            self.assertIn(("rigid", i, r, 0, 0), jobs)
            for j in (0, 1):
                for k in (0, 1):
                    self.assertEqual(("hold", i, r, j, k) in jobs, a != b or j <= k)

    def test_interpolation_and_harmonics(self):
        lo, hi = self.lock["training_A"]
        r = self.lock["r_A"]
        coeff = np.array([z["coefficients_K"] for z in score.load_diagnostic(polar.ARCHIVE)["rows"]])
        x, y = coeff
        # Solve for a/r^7 + b/r^6, independently of the interpolation code.
        b = (hi**7 * y - lo**7 * x) / (hi - lo)
        a = lo**7 * x - lo * b
        expected = a / r**7 + b / r**6
        np.testing.assert_allclose(self.lock["coefficient_K"], expected, rtol=1e-12, atol=1e-15)
        for radius in (lo, hi, 2.5, 3.95, float("nan")):
            self.assertRaises(DomainError, plan.interpolate, (lo, hi), coeff, radius)
        self.assertRaises(DomainError, plan.interpolate, (lo, hi), coeff[:1], r)

        def p4(x):
            return (35 * x**4 - 30 * x * x + 3) / 8

        corrections = np.subtract(self.lock["corrected_K"], self.lock["original_K"])
        for i, (u, v, *_) in enumerate(self.lock["orientations"][:12]):
            values = (p4(u) + p4(v)) * expected[0] + (
                p4(u) * (3 * v * v - 1) + p4(v) * (3 * u * u - 1)
            ) * expected[1] / 2
            np.testing.assert_allclose(corrections[i, :, :2], values, atol=1e-13, rtol=0)
            np.testing.assert_allclose(corrections[i, :, 2], values.sum(axis=-1), atol=1e-13, rtol=0)
        weights = np.array(self.lock["orientations"][:12])[:, 3]
        np.testing.assert_allclose(np.einsum("i,ijk->jk", weights, corrections), 0, atol=1e-13)

    def test_controls_and_every_threshold_can_block(self):
        tests = [{"within": True} for _ in range(13)]
        zeros = np.zeros((12, 7, 3))
        out = audit.comparison(self.lock, zeros, zeros, zeros)
        self.assertTrue(audit.passed(tests, out))
        self.assertFalse(audit.passed(tests[:-1], out))
        for row in tests:
            row["within"] = False
            self.assertFalse(audit.passed(tests, out))
            row["within"] = True
        for gate in ("pole", "interior", "worst"):
            for k in range(7):
                changed = copy.deepcopy(out)
                changed["gates"][gate][k] = False
                self.assertFalse(audit.passed(tests, changed))
        changed = zeros.copy()
        changed[:, 6, 1] = 0.01
        self.assertFalse(audit.passed(tests, audit.comparison(self.lock, zeros, zeros, changed)))
        self.assertRaises(DomainError, audit.comparison, self.lock, zeros, changed, zeros)
        self.assertRaises(DomainError, audit.rms, zeros, np.zeros(12))

    def test_local_constant_bias(self):
        fixed = np.linspace(-45, 70, 12)
        direct = np.zeros((12, 7))
        shifted = np.ones((12, 7, 3))
        for ratio, count in ((0.4, 0), (1.1, 12)):
            lock = dict(self.lock, original_K=shifted, corrected_K=ratio * shifted)
            result = audit.local_integrand(lock, fixed, direct)
            self.assertEqual(result["below_20_percent_gain"], count)
            self.assertEqual(result["expected"], count >= 10)
            for method in ("original_centered", "corrected_centered"):
                np.testing.assert_allclose(list(result[method].values()), 0, atol=1e-13)
        self.assertRaises(DomainError, audit.local_integrand, self.lock, fixed[:-1], direct)


class HeldOut(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock = dict(plan.protocol(), _digest=score.DIAGNOSTICS[plan.LOCK])
        cls.raw = score.load_diagnostic(plan.RAW)
        cls.result = score.load_diagnostic(plan.SCORE)
        cls.rows = {tuple(row["job"]): row["hartree"] for row in cls.raw["rows"]}

    def test_all_new_energies_from_ghosts(self):
        for i, (a, b, *_) in enumerate(self.lock["orientations"]):

            def energy(j, k, tag="hold", i=i, a=a, b=b):
                if a == b and j > k:
                    j, k = k, j
                values = self.rows[tag, i, 3.15, j, k]

                def cp(key, n):
                    left, right, pair = values[key]
                    return (pair[n] - left[n] - right[n]) * self.lock["hartree_K"]

                return np.array([cp("five", 1), cp("qz", 3) - cp("qz", 1)])

            rigid = energy(0, 0, "rigid")
            responses = []
            for p, q in self.lock["weights"]:
                responses.append(
                    p * p * energy(0, 0)
                    + q * q * energy(1, 1)
                    + p * q * (energy(0, 1) + energy(1, 0))
                    - rigid
                )
            expected = np.array(responses)
            expected[1:] -= expected[0]
            observed = np.array((self.result["direct_K"] + self.result["direct_coarse_K"])[i])
            np.testing.assert_allclose(observed[:, :2], expected, rtol=0, atol=1e-10)
            np.testing.assert_allclose(observed[:, 2], expected.sum(axis=1), rtol=0, atol=1e-10)

    def test_conditional_rms_and_worst_point(self):
        w = np.array(self.lock["orientations"][:12])[:, 3]
        direct = np.array(self.result["direct_K"])
        poles = {6, 10, 11}
        for key in ("forecast", "matched_diagnostic"):
            saved = self.result[key]
            for method in ("original", "corrected"):
                errors = np.array(self.lock[method + "_K"]) - direct
                if key == "matched_diagnostic":
                    errors += self.result["radial_delta_K"]
                if method == "original":
                    baseline = np.abs(errors)
                else:
                    growth = np.abs(errors) - baseline
                    np.testing.assert_array_equal(saved["regressions"], (growth > 0).sum(axis=0))
                    np.testing.assert_allclose(
                        saved["largest_increase_K"], np.maximum(growth.max(axis=0), 0), atol=1e-13
                    )
                for j in range(7):
                    for k in range(3):
                        absolute = abs(errors[:, j, k])
                        self.assertEqual(saved[f"worst_{method}_index"][j][k], absolute.argmax())
                        self.assertAlmostEqual(saved[method]["worst"][j][k], max(absolute), places=13)
                        for group, indices in (("pole", poles), ("interior", set(range(12)) - poles)):
                            rms = math.sqrt(
                                sum(w[i] * absolute[i] ** 2 for i in indices) / sum(w[i] for i in indices)
                            )
                            self.assertAlmostEqual(saved[method][group][j][k], rms, places=13)

    def test_scalar_boltzmann_sums(self):
        w = np.array(self.lock["orientations"][:12])[:, 3]
        fixed = []
        for i in range(12):
            values = self.rows["rigid", i, 3.15, 0, 0]

            def cp(tag, n, values=values):
                a, b, ab = values[tag]
                return (ab[n] - a[n] - b[n]) * self.lock["hartree_K"]

            fixed.append(cp("five", 1) + cp("qz", 3) - cp("qz", 1))
        scale = 2 * math.pi * 3.15**2 * 0.602214076
        result = self.result["local_cm3_per_mol_A"]
        direct = np.array(self.result["direct_K"])[:, :, 2]
        for key in ("direct", "original", "corrected", "original_centered", "corrected_centered"):
            name = key.split("_")[0]
            u = direct if key == "direct" else np.array(self.lock[name + "_K"])[:, :, 2]
            if key.endswith("_centered"):
                u = u - np.average(u - direct, weights=w, axis=0)
            for j, t in enumerate(self.lock["T_K"]):
                sums = []
                for k in (0, j + 1):
                    changes = u[:, 0] + (u[:, k] if k else 0)
                    sums.append(
                        scale
                        * math.fsum(
                            weight * (1 - math.exp(-(rigid + dx) / t))
                            for weight, rigid, dx in zip(w, fixed, changes, strict=True)
                        )
                    )
                for term, total in (("ground", sums[0]), ("rotation", sums[1] - sums[0])):
                    if key != "direct":
                        total -= result["direct"][term][j]
                    self.assertAlmostEqual(result[key][term][j], total, delta=1e-12)

    def test_radial_effect_from_independent_normal_equations(self):
        a, b, phi, weights = np.array(self.lock["orientations"]).T
        transverse = np.sqrt((1 - a**2) * (1 - b**2))
        # Equivalent basis in elementary powers and azimuthal Fourier components.
        modes = np.column_stack(
            (
                np.ones_like(a),
                a**2 + b**2,
                a**2 * b**2,
                a * b * transverse * np.cos(phi),
                transverse**2 * np.cos(2 * phi),
            )
        )
        x, w = modes[12:], weights[12:]
        change = np.subtract(self.result["direct_coarse_K"], self.lock["coarse_K"]).reshape(9, -1)
        xtw = x.T * w
        expected = modes[:12] @ np.linalg.solve(xtw @ x, xtw @ change)
        np.testing.assert_allclose(self.result["radial_delta_K"], expected.reshape(12, 7, 3), atol=1e-13)
        np.testing.assert_allclose(weights[:12] @ expected, w @ change, atol=1e-13)

    def test_provenance_and_all_numeric_controls(self):
        data = basis.records(self.raw, self.lock, schema=plan.SCHEMA)
        for change in ({"lock": score.DIAGNOSTICS[old.LOCK]}, {"rows": self.raw["rows"][::-1]}):
            self.assertRaises(DomainError, basis.records, self.raw | change, self.lock, schema=plan.SCHEMA)
        for test in self.result["controls"]:
            modified = copy.deepcopy(data)
            modified[tuple(test["job"])]["five"][1] += 0.02
            self.assertEqual(sum(not z["within"] for z in audit.controls(modified, self.lock)), 1)

    def test_replay(self):
        self.assertEqual(score.hydrogen_polar_radius(), (plan.protocol(), self.result))
        self.assertEqual(self.result, audit.evaluate((HERE / "diagnostics" / plan.RAW).read_bytes()))
        self.assertFalse(self.result["admitted"])
        self.assertFalse(self.result["writes_to_chemdb"])
        self.assertEqual(self.result["grants"], [])
        self.assertEqual(
            self.result["passed"], audit.passed(self.result["controls"], self.result["forecast"])
        )


if __name__ == "__main__":
    unittest.main()
