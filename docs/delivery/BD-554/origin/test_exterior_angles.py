"""Independent certificates of the extrema over angular rules. No new energy calculations."""

import copy
import json
import subprocess
import sys
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import exterior
import exterior_angles as trial
import exterior_gas as gas
import score
from study import DomainError
from test_exterior_grid import direct_nodes, direct_shifts, direct_values
from test_exterior_ledger import recalculate


class Angles(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plan = exterior.protocol()
        cls.saved = score.load_diagnostic(trial.ARCHIVE)
        cls.rules = np.asarray(cls.saved["weights"])
        cls.chosen = cls.saved["sparse_index"]
        # Separate indicators of the three tilt classes span the constant,
        # symmetric P2 and P2 product columns. Write the other two using phi.
        a, b, phi, w = np.asarray(cls.plan["orientations"]).T
        q = (1 - a**2) * (1 - b**2)
        groups = np.repeat(np.eye(3), 3, axis=0)
        cls.x = np.column_stack((groups, a * b * np.sqrt(q) * np.cos(phi), q * np.cos(2 * phi)))
        cls.target = w @ cls.x

    def certify(self, result, values, tol):
        """Solve the dual on each reported support. The slack proves global optimality."""
        for field, index in (("full", 0), ("sparse", self.chosen)):
            np.testing.assert_allclose(self.rules[index] @ values.T, result[field], atol=tol, rtol=0)
        targets = result["nominal"] + result["joint"]
        for i, j, key, sign in zip(result["witnesses"], (1, 1, 0, 2), targets, (1, -1, 1, -1), strict=True):
            self.assertTrue(1 <= i <= 15)
            mass = self.rules[i]
            objective = sign * values[j]
            support = mass > 0
            dual = np.linalg.solve(self.x[support], objective[support])
            self.assertGreaterEqual(float(np.min(objective - self.x @ dual)), -tol)
            self.assertAlmostEqual(float(self.target @ dual), sign * key, delta=tol)
            self.assertAlmostEqual(float(mass @ objective), sign * key, delta=tol)

    def test_moments_and_prior_rule(self):
        grid = self.rules
        self.assertEqual(grid.shape, (16, 9))
        self.assertTrue(np.all(grid >= 0))
        np.testing.assert_array_equal(grid[0], np.asarray(self.plan["orientations"])[:, 3])
        np.testing.assert_allclose(grid @ self.x, np.tile(self.target, (16, 1)), atol=1e-13, rtol=0)
        supports = [tuple(np.flatnonzero(row)) for row in grid[1:]]
        self.assertEqual(len(set(supports)), 15)
        for row in supports:
            self.assertEqual(len(row), 5)
            self.assertEqual(np.linalg.matrix_rank(self.x[list(row)]), 5)
        self.assertEqual(supports[self.chosen - 1], (0, 1, 3, 5, 8))
        costs = np.sum((grid[1:] - grid[0]) ** 2 / grid[0], axis=1)
        self.assertAlmostEqual(float(costs[self.chosen - 1]), min(costs), delta=1e-12)

    def test_two_energy_ranges_from_fragments(self):
        values = recalculate(self.plan, score.load_diagnostic(exterior.RAW))

        def column(r):
            return np.array([values["tz", i, r] - values["dz", i, r] for i in range(1, 10)]) * r**6

        x, y = column(5.1), column(6.7)
        common = np.array([r["D_K"] for r in self.plan["forecasts"] if r["r_A"] == 6.7]) * 6.7**6
        # One positive old edge and opposing well endpoints for every non-pivot.
        twist = np.tile([2, 0, 2], 3)
        old = 0.001 * (4.55**6 + twist * 3.32**6)
        allowance = 2e-5 * (5.1**6 + 6.7**6)
        direct = self.saved["direct"]
        for result, center, width in (
            (self.saved["original"], common - y, old + 2e-5 * 6.7**6),
            (direct, x - y, allowance),
        ):
            # The two subtraction orders differ by a few last digits in hartree.
            self.certify(result, np.stack((center - width, center, center + width)), 5e-5)
        self.assertLess(direct["joint"][1], -30.069)
        self.assertGreater(direct["joint"][1], -30.070)
        self.assertGreater(direct["first_contact_K"], 2e-5)
        self.assertAlmostEqual(direct["first_contact_K"] * (5.1**6 + 6.7**6) + direct["nominal"][1], -30)
        self.assertEqual(tuple(np.flatnonzero(self.rules[direct["witnesses"][-1]]) + 1), (2, 3, 4, 5, 7))

    def test_independent_boltzmann_integrals_and_dual_bounds(self):
        cfg, known, _ = score.hydrogen_excitation()
        knots = np.asarray(cfg["r_A"])
        raw = score.load_diagnostic(gas.ARCHIVE)
        radii = np.asarray(raw["radii_A"])
        grid, noise = np.asarray(raw["D_K"]), np.asarray(raw["noise_K"])
        checked = 0
        for (t, fields), row in zip(gas.references(cfg, known), self.saved["rows"], strict=True):
            self.assertEqual(t, row["T_K"])
            for name, source in (("native", "ci"), ("transfer", "post")):

                def measure(lo, hi, method, carry=False, field=fields[source], temperature=t):
                    r, volume = direct_nodes(knots, lo, hi, panels=3, order=18)
                    terms = []
                    for sign in (-1, 0, 1):
                        moved = grid + sign * noise
                        if carry:
                            moved[:, -1] = grid[:, -1] - sign * noise[:, -1]
                        delta = direct_values(r, radii, moved, method == "scaled")
                        args = r, volume, knots, field, np.ones(9), temperature
                        change = direct_shifts(*args, delta=delta)
                        if carry:
                            repeated = moved[:, -2, None] * (5.1 / r) ** 6
                            change = direct_shifts(*args, delta=repeated) - change
                        terms.append(change.sum(axis=1))
                    return np.asarray(terms)

                self.certify(
                    row[name]["carry_minus_interpolated"], measure(5.1, 6.7, "scaled", True), 1e-10
                )
                for method in ("scaled", "linear"):
                    left = measure(2.4, 2.7, method)
                    right = measure(4.55, 6.7, method)
                    result = row[name][method]
                    self.certify(result, right - left[::-1], 1e-10)
                    self.assertAlmostEqual(max(self.rules @ left[2]), result["inner_max"], delta=1e-10)
                    self.assertAlmostEqual(max(self.rules @ right[2]), result["outer_max"], delta=1e-10)
                    self.assertTrue(result["both_negative"])
                    checked += 1
        self.assertEqual(checked, 24)

    def test_invalid_angular_or_numerical_inputs(self):
        grid = self.plan["orientations"]
        self.assertRaises(DomainError, trial.rules, grid[:-1])
        for k, value in ((0, -1), (1, 1.01), (2, float("nan")), (3, 0), (2, True)):
            bad = copy.deepcopy(grid)
            bad[0][k] = value
            self.assertRaises(DomainError, trial.rules, bad)
        self.assertRaises(DomainError, trial.rules, [grid[0]] * 9)
        for v in (-1, float("inf"), float("nan")):
            bad = self.rules.copy()
            bad[0, 1] = v
            self.assertRaises(DomainError, trial.bounds, bad, self.chosen, np.ones((3, 9)))
        self.assertRaises(DomainError, trial.bounds, self.rules, True, np.ones((3, 9)))
        reversed_bounds = np.ones((3, 9))
        reversed_bounds[0, 2] += 0.01
        self.assertRaises(DomainError, trial.bounds, self.rules, self.chosen, reversed_bounds)

    def test_replay_keeps_failed_expectation(self):
        current = trial.evaluate()
        expected = {
            "original_nominal_below_minus_30": True,
            "original_joint_reaches_minus_30": True,
            "direct_joint_reaches_minus_30": False,
            "carry_always_more_negative": True,
            "native_ordering": True,
        }
        for recorded in (current, self.saved):
            self.assertEqual(recorded["tests"], expected)
            self.assertFalse(recorded["original_forecast_passed"])
            self.assertTrue(recorded["post_reveal"] and recorded["numerical_only"])
            self.assertFalse(recorded["grants"] or recorded["admitted"] or recorded["writes_to_chemdb"])
            self.assertEqual(recorded["colour"], "Estimated")
        for key in ("original", "direct"):
            for field in ("nominal", "joint"):
                np.testing.assert_allclose(current[key][field], self.saved[key][field], atol=1e-10, rtol=0)
        for a, b in zip(current["rows"], self.saved["rows"], strict=True):
            for name in ("native", "transfer"):
                for field in ("scaled", "linear", "carry_minus_interpolated"):
                    np.testing.assert_allclose(
                        a[name][field]["joint"], b[name][field]["joint"], atol=1e-12, rtol=0
                    )
        rejected = subprocess.run(
            [sys.executable, "-IB", "-Werror", HERE / "exterior_angles.py", "--output"],
            capture_output=True,
            timeout=30,
            check=False,
        )
        self.assertEqual(rejected.returncode, 2)
        self.assertEqual(rejected.stdout, b"")
        self.assertEqual(json.loads(rejected.stderr)["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")


if __name__ == "__main__":
    unittest.main()
