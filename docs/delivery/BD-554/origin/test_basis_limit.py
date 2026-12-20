"""Independent finite-grid, outer join, statistical and decision checks for the H2 sensitivity study."""

import copy
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.integrate import quad

sys.path.insert(0, str(Path(__file__).resolve().parent))
import basis_limit as model
import fluid
import score
import stretch_basis_check
from study import DomainError


class Continuation(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.ctx = model.stretch_angles.inputs()
        cls.steps = model.steps(cls.ctx)
        cls.lock, cls.archive = score.hydrogen_basis_limit()
        cls.rows = cls.archive["rows"]

    def test_two_point_identity(self):
        for n in (4, 5):
            for power in (2.5, 3, 3.5):
                for amplitude in (-453.0, 0, 216):
                    newer = -12.5 + amplitude / n**power
                    older = -12.5 + amplitude / (n - 1) ** power
                    self.assertAlmostEqual(newer + model.factor(n, power) * (newer - older), -12.5)
        for n, p in [(1, 3), (False, 3), (5, 0), (5, math.nan)]:
            self.assertRaises(DomainError, model.factor, n, p)

    def test_components_at_all_poses(self):
        # Obtain the QZ increment independently from all three fragments, without high_rigid.
        five, qz, _, _ = stretch_basis_check.inputs(self.ctx.design)
        four, triple = [
            np.asarray([c["energies_K"] for c in score.load_diagnostic(name)["curves"]])
            for name in ("H2.qz.json", "H2.cc-tz.json")
        ]
        reference = five[:, :, 0] - four[:, :, 0]
        corr = (five[:, :, 1] - five[:, :, 0]) - (four[:, :, 1] - four[:, :, 0])
        increment = (qz[:, :, 3] - qz[:, :, 1]) - (triple[:, :, 3] - triple[:, :, 1])
        np.testing.assert_allclose(self.steps, [corr, increment, reference], rtol=0, atol=1e-10)
        for i in range(6):
            grid = model.grids(self.ctx, self.steps, i)
            np.testing.assert_allclose(
                grid["primary"] + grid["finite"], grid["mp2"] + grid["increment"], rtol=0, atol=1e-10
            )
            np.testing.assert_allclose(
                grid["total_mp2"] - grid["primary"], reference * 64 / 61, rtol=0, atol=1e-10
            )
            for k, power in self.lock["powers"].items():
                v = corr * 4**power / (5**power - 4**power) + increment * 3**power / (4**power - 3**power)
                np.testing.assert_allclose(grid[k] - grid["finite"], v, rtol=0, atol=1e-10)

    def test_replay_and_errors(self):
        self.assertEqual(self.lock, model.design(self.ctx))
        self.assertEqual(
            len({seed for group in self.lock["inner"] + self.lock["outer"] for seed in group}), 96
        )
        for r, old in zip(self.rows, self.ctx.baseline["rows"], strict=True):
            np.testing.assert_allclose(r["blocks"]["finite"], old["blocks"]["rotating"], atol=1e-10, rtol=0)
            self.assertAlmostEqual(r["classical"]["finite"], old["classical"]["rotating"], places=10)
            finite = np.array(r["blocks"]["finite"])
            for k, cell in r["changes"].items():
                samples = np.array(r["blocks"][k]) - finite
                self.assertAlmostEqual(samples[:, 2].mean(), cell["mean"])
                self.assertAlmostEqual(samples[:, 2].std(ddof=1) / math.sqrt(8), cell["SE"])

            def exterior(m):
                return np.array(m["quantum_minus_classical"])[:, 0, :] + sum(m["classical_terms"][0].values())

            for k, m in r["matched"].items():
                x, y = np.array(r["blocks"][k]), exterior(m)
                self.assertAlmostEqual(m["combined"]["mean"], x[:, 2].mean() + y[:, 2].mean())
                self.assertAlmostEqual(
                    m["classical"], r["classical"][k] + sum(m["classical_terms"][0].values())
                )
                if k == "finite":
                    continue
                x -= finite
                y -= exterior(r["matched"]["finite"])
                for stats, a, b in [
                    (m["paired"], x[:, 2], y[:, 2]),
                    (m["paired"]["last_step"], x[:, 2] - x[:, 1], y[:, 2] - y[:, 1]),
                ]:
                    self.assertAlmostEqual(stats["mean"], a.mean() + b.mean(), places=12)
                    self.assertAlmostEqual(
                        stats["SE"], math.sqrt((a.var(ddof=1) + b.var(ddof=1)) / 8), places=12
                    )
        self.assertRaises(DomainError, model.combine, np.zeros((7, 3)), np.zeros((8, 3)))

    def test_direct_integral_across_joins(self):
        _, _, coeff, _ = model.tail.inputs()
        for index in (0, 5):
            row = self.rows[index]
            pot = model.stretch_paths.Potentials(model.grids(self.ctx, self.steps, index))
            for k in model.MATCHED:
                surface = pot.surfaces[k]
                for j, start in enumerate(self.lock["joins_A"]):

                    def integrand(r, s=surface, a=start, t=row["T_K"]):
                        x = (r - a) / (19 - a)
                        f = x * x * (3 - 2 * x)
                        right = sum(c * (19 / r) ** n for n, c in enumerate(coeff.T, 5))
                        left = s.spline(r)
                        joined = (1 - f) * left + f * right
                        return r * r * (s.w @ (np.exp(-left / t) - np.exp(-joined / t)))

                    area, err = quad(integrand, start, 19, points=[14, 16], epsabs=1e-10)
                    self.assertLess(err, 1e-9)
                    self.assertAlmostEqual(
                        area * 2 * math.pi / fluid.MOLAR,
                        row["matched"][k]["classical_terms"][j]["join"],
                        places=10,
                    )

    def test_schedule_and_contrary_outcomes(self):
        self.assertEqual(model.assess(self.lock, self.rows), self.archive["checks"])
        rows = copy.deepcopy(self.rows)
        rows[0]["matched"]["slow"]["seeds"].reverse()
        self.assertRaises(DomainError, model.assess, self.lock, rows)
        self.assertRaises(DomainError, model.assess, self.lock, self.rows[::-1])
        cases = {
            "finite_positive": (0, "quantum", "finite"),
            "primary_negative": (0, "quantum", "primary"),
            "matched_negative": (0, "matched", "fast", "combined"),
            "matched_positive": (3, "matched", "slow", "combined"),
            "matched_change": (0, "matched", "primary", "paired"),
            "mp2_dominates": (2, "changes", "mp2"),
            "slices": (2, "matched", "finite", "combined", "last_step"),
            "joins": (5, "matched", "primary", "switch_changes", 1),
        }
        for key, path in cases.items():
            rows = copy.deepcopy(self.rows)
            entry = rows
            for part in path:
                entry = entry[part]
            entry["SE"] = 100
            tests = model.assess(self.lock, rows)
            self.assertFalse(tests[key])
            self.assertFalse(tests["passed"])


if __name__ == "__main__":
    unittest.main()
