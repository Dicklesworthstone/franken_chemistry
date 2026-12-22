"""Exercise the registered dry design without starting an electronic calculation."""

import copy
import json
import math
import subprocess
import sys
import unittest
from itertools import combinations, product
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_gas as gas
import score
import tail_design as design
from study import DomainError


def independent(a, r, b):
    """Interpolate unit vectors in the original coordinates rather than using the factored powers."""
    distance = np.array([a, b])
    out = []
    for x, pos, scale in ((distance, r, 0), (-(distance**-1), -(r**-1), 6), (-(distance**-2), -(r**-2), 6)):
        out.append([np.interp(pos, x, vec * distance**scale) / r**scale for vec in np.eye(2)])
    return np.array(out)


class Design(unittest.TestCase):
    def test_cancel_before_taking_absolute_values(self):
        values = np.arange(1.0, 16.0)
        for sign in (-1, 1):
            self.assertEqual(design.angular_gap(sign * values), 1)
        values[0] = -1
        self.assertEqual(design.angular_gap(values), 0)
        self.assertEqual(design.angular_gap(np.zeros(15)), 0)
        # The two means are equal in a half-and-half mixture even when every vertex separates them.
        w = np.zeros((16, 9))
        w[:8, 0], w[8:, 1] = 1, 1
        points = np.zeros((9, 2))
        points[0], points[1] = (1, 0), (-1, 0)
        row = design.candidate(5.9, points, w)
        for pair in row["pairs"].values():
            self.assertLess(pair["angular_margin_K"], 0)
            self.assertGreater(pair["column_margin_K"], 0)
            self.assertEqual(pair["poses"], [1, 2])

    def test_exact_contact_guard_and_coherent_errors(self):
        predicted = np.zeros(9)
        half = np.full(9, 0.5)
        for sign in (-1, 1):
            y = sign * half
            self.assertTrue(design.residuals(predicted, y, half)["compatible"])
            y[4] += sign * design.PAD / 2
            self.assertTrue(design.residuals(predicted, y, half)["compatible"])
            y[4] += sign * design.PAD
            self.assertEqual(design.residuals(predicted, y, half)["rejected_poses"], [5])
        col = np.full((9, 2), 0.01)
        w = np.full((16, 9), 1 / 9)
        r = 5.7
        c = independent(5.1, r, 6.7)
        for key, (i, j) in zip(("LS", "LP", "SP"), combinations(range(3), 2), strict=True):
            observed = design.candidate(r, col, w)["pairs"][key]
            gap = abs(float((c[i] - c[j]) @ col[0]))
            shifts = np.array(list(product((-1, 1), repeat=3)))
            width = sum(max(shifts @ np.r_[c[k], 1]) for k in (i, j))
            self.assertAlmostEqual(observed["angular_margin_K"], gap - width * 2e-5, places=15)
            self.assertAlmostEqual(observed["column_contact_K"] * width, gap, places=15)

    def test_profiles_and_selection(self):
        for a, r, b in [(2.4, 2.7, 2.95), (5.1, 5.9, 6.7)]:
            c = design.coefficients(a, r, b)
            np.testing.assert_allclose(c, independent(a, r, b), atol=1e-15, rtol=1e-14)
            for i, powers in enumerate(((0, 1), (-6, -7), (-6, -8))):
                for p in powers:
                    self.assertAlmostEqual(c[i] @ np.array([a**p, b**p]), r**p)
        cases = [{"r_A": k / 100, "objective_K": 0.0} for k in range(511, 670)]
        cases[5]["objective_K"] = 1
        cases[6]["objective_K"] = 1 + 5e-13
        self.assertEqual(design.select(cases), cases[5])
        cases[6]["objective_K"] += 2e-12
        self.assertEqual(design.select(cases), cases[6])
        with self.assertRaises(DomainError):
            design.select(cases[::-1])
        witnesses = {"LS": [7, 8], "LP": [6, 8], "SP": [1, 2]}
        self.assertEqual(design.smallest(witnesses, design.PAIRS), [1, 8])
        witnesses["SP"] = []
        self.assertEqual(design.smallest(witnesses, design.PAIRS), [])

    def test_invalid_inputs_and_time_caps(self):
        for args in [
            (5.1, 5.1, 6.7),
            (5.1, 6.7, 6.7),
            (5.1, 6.8, 6.7),
            (0, 3, 4),
            (True, 2, 3),
            (2.4, math.inf, 4),
        ]:
            with self.assertRaises(DomainError):
                design.coefficients(*args)
        w = np.full((16, 9), 1 / 9)
        for invalid in (w[1:], w + 1.0, -w):
            with self.assertRaises(DomainError):
                design.candidate(5.8, np.zeros((9, 2)), invalid)
        with self.assertRaises(DomainError):
            design.residuals(np.zeros(9), np.ones(9), -np.ones(9))
        with self.assertRaises(DomainError):
            design.historical(np.ones((8, 9)), np.ones((8, 9)))
        for seconds in (True, 3600, -2):
            with self.assertRaises(DomainError):
                design.evaluate(seconds)
        for args in ([], ["--spent-s", "3600"], ["--execute"]):
            result = subprocess.run(
                [sys.executable, "-IB", "-Werror", design.__file__, *args],
                check=False,
                capture_output=True,
                timeout=20,
            )
            self.assertEqual(result.returncode, 2)
            self.assertFalse(result.stdout)
            self.assertEqual(json.loads(result.stderr)["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.saved = score.load_diagnostic(design.ARCHIVE)
        old = score.load_diagnostic(gas.ARCHIVE)
        cls.field = np.asarray(old["D_K"])
        cls.noise = np.asarray(old["noise_K"])
        cls.knots = old["radii_A"]
        cls.endpoints = cls.field[:, -2:]
        # Fix the masses of the three tilt groups and their two nonconstant twist moments.
        a, b, phi, cls.w = np.array(score.load_diagnostic("H2.exterior-lock.json")["orientations"]).T
        q = (1 - a**2) * (1 - b**2)
        basis = np.vstack(
            (np.repeat(np.eye(3), 3, axis=1), a * b * np.sqrt(q) * np.cos(phi), q * np.cos(2 * phi))
        )
        cls.vertices = []
        for support in combinations(range(9), 5):
            v = np.zeros(9)
            x, _, rank, _ = np.linalg.lstsq(basis[:, support], basis @ cls.w, rcond=1e-12)
            if rank == 5 and min(x) > 1e-12:
                v[list(support)] = x
                np.testing.assert_allclose(basis @ v, basis @ cls.w, atol=1e-13, rtol=0)
                cls.vertices.append(v)

    def test_all_distances_and_angular_extrema(self):
        self.assertEqual(len(self.vertices), 15)
        rows = self.saved["search"]
        self.assertEqual([v["r_A"] for v in rows], [i / 100 for i in range(511, 670)])
        top = []
        radii = np.array([v["r_A"] for v in rows])
        curves = [gas.interpolate(self.field, radii, k) for k in ("linear", "scaled")]
        for j, row in enumerate(rows):
            a = independent(5.1, row["r_A"], 6.7)
            y = self.endpoints @ a.T
            np.testing.assert_allclose(
                y[:, :2], np.column_stack([c[:, j] for c in curves]), atol=1e-15, rtol=0
            )
            shifts = np.asarray(list(product((-1.0, 1.0), repeat=3)))
            err = np.max(shifts[:, :2] @ a.T + shifts[:, 2, None], axis=0)
            margins = []
            for pair, (first, second) in zip(("LS", "LP", "SP"), combinations(range(3), 2), strict=True):
                state = row["pairs"][pair]
                delta = y[:, first] - y[:, second]
                signed = self.vertices @ delta
                np.testing.assert_allclose(
                    state["signed_range_K"], [min(signed), max(signed)], rtol=0, atol=1e-15
                )
                least = 0 if min(signed) * max(signed) <= 0 else min(abs(signed))
                cost = err[first] + err[second]
                margins.append(least - cost * 2e-5)
                self.assertAlmostEqual(state["angular_margin_K"], margins[-1], places=14)
                self.assertAlmostEqual(
                    state["original_margin_K"], abs(self.w @ delta) - cost * 2e-5, places=14
                )
                self.assertAlmostEqual(state["exact_target_margin_K"], least - (cost - 2) * 2e-5, places=14)
                self.assertAlmostEqual(state["column_margin_K"], max(abs(delta)) - cost * 2e-5, places=14)
                self.assertAlmostEqual(state["column_contact_K"] * cost, max(abs(delta)), places=14)
                self.assertAlmostEqual(state["angular_contact_K"] * cost, least, places=14)
                for key, noise in [("poses", 2e-5), ("tight_poses", 5e-6)]:
                    poses = [i + 1 for i, v in enumerate(delta) if abs(v) - cost * noise > 1e-12]
                    self.assertEqual(state[key], poses)
            self.assertAlmostEqual(row["objective_K"], min(margins[:2]), places=14)
            top.append((min(margins[:2]), row["r_A"]))
        self.assertEqual(max(top)[1], 5.74)
        self.assertEqual(self.saved["chosen"]["r_A"], max(top)[1])
        self.assertGreater(max(top)[0], 1e-4)
        self.assertTrue(all(v["pairs"]["SP"]["exact_target_margin_K"] < 0 for v in rows))
        self.assertTrue(all(v["pairs"]["SP"]["column_margin_K"] < 0 for v in rows))

    def test_selected_column_and_conditional_poses(self):
        chosen = self.saved["chosen"]
        a = independent(5.1, chosen["r_A"], 6.7)
        for i, key in enumerate(("L", "S", "P")):
            model = chosen["models"][key]
            lower = (self.endpoints - 2e-5) @ a[i] - 2e-5
            upper = (self.endpoints + 2e-5) @ a[i] + 2e-5
            np.testing.assert_allclose(
                model["reported_range_K"], np.column_stack((lower, upper)), rtol=0, atol=1e-15
            )
            np.testing.assert_allclose(model["prediction_K"], (lower + upper) / 2, rtol=0, atol=1e-15)
            np.testing.assert_allclose(model["half_width_K"], (upper - lower) / 2, rtol=0, atol=1e-15)
        self.assertEqual(chosen["separate_L"], [1])
        self.assertEqual(chosen["separate_all"], [])
        self.assertEqual(chosen["tight_separate_all"], [1])
        pair = next(r for r in self.saved["search"] if r["r_A"] == chosen["r_A"])["pairs"]
        self.assertEqual(pair["LS"]["poses"], list(range(1, 8)))
        self.assertEqual(pair["LP"]["poses"], list(range(1, 8)))
        self.assertEqual(pair["SP"]["tight_poses"], list(range(1, 7)))
        self.assertEqual(
            self.saved["tests"],
            dict.fromkeys(
                (
                    "expected_radius",
                    "angular_margin",
                    "angular_SP_unresolved",
                    "exact_target_SP_unresolved",
                    "no_full_separation",
                    "tight_separation",
                    "five_sufficient",
                    "four_rejections",
                    "last_rejected",
                ),
                True,
            ),
        )

    def test_every_omitted_column_all_eight_corners(self):
        self.assertEqual([v["r_A"] for v in self.saved["history"]], self.knots[1:-1])
        for j, row in enumerate(self.saved["history"], 1):
            self.assertFalse(row["compatible"])
            c = independent(*self.knots[j - 1 : j + 2])
            for k, name in enumerate(("L", "S", "P")):
                case = row["models"][name]
                errors = []
                for signs in product((-1, 1), repeat=3):
                    moved = self.field[:, j - 1 : j + 2] + self.noise[:, j - 1 : j + 2] * signs
                    errors.append(moved[:, ::2] @ c[k] - moved[:, 1])
                low, high = np.min(errors, axis=0), np.max(errors, axis=0)
                np.testing.assert_allclose(case["residual_K"], (low + high) / 2, atol=1e-13, rtol=0)
                np.testing.assert_allclose(case["half_width_K"], (high - low) / 2, atol=1e-13, rtol=0)
                bad = np.flatnonzero((low > 1e-12) | (high < -1e-12)) + 1
                self.assertGreater(len(bad), 0)
                self.assertEqual(case["rejected_poses"], bad.tolist())
                self.assertFalse(case["compatible"])

    def test_cost_custody_replay_and_mutations(self):
        report = self.saved
        self.assertTrue(report["dry_only"] and report["post_reveal"] and report["numerical_only"])
        self.assertEqual(report["colour"], "Estimated")
        self.assertFalse(
            any(
                report[k]
                for k in (
                    "admitted",
                    "writes_to_chemdb",
                    "executed",
                    "grants",
                    "original_forecast_passed",
                    "last_gap_prediction_passed",
                )
            )
        )
        raw = score.load_diagnostic("H2.exterior.json")
        arr = raw["rows"]
        groups = {"dz": [], "dz_tight": []}
        for a, b in zip(arr[::2], arr[1::2], strict=True):
            self.assertEqual(a["job"][1:], b["job"][1:])
            groups[a["job"][0]].append(a["wall_s"] + b["wall_s"])
        time = raw["elapsed_s"] - math.fsum(r["wall_s"] for r in arr)
        stress = 120 + time + 9 * max(groups["dz"]) + 3 * max(groups["dz_tight"])
        self.assertEqual(report["budget"]["jobs"], 24)
        self.assertAlmostEqual(report["budget"]["observed_max_stress_s"], stress)
        self.assertIs(design.verify(report, 20), report)
        for key, value in [
            ("executed", True),
            ("admitted", True),
            ("original_forecast_passed", True),
            ("search", report["search"][:-1]),
            ("history", []),
            ("passed", False),
        ]:
            with self.assertRaises(DomainError):
                design.verify({**report, key: value}, 30)
        changed = copy.deepcopy(report)
        changed["chosen"]["models"]["S"]["prediction_K"][0] += 1e-9
        with self.assertRaises(DomainError):
            design.verify(changed, 45)


if __name__ == "__main__":
    unittest.main()
