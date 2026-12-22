"""Independent precision checks for H₂ tail contrasts. All distances and errors use Å and K."""

import copy
import json
import subprocess
import sys
import unittest
from fractions import Fraction as Q
from itertools import combinations
from math import comb
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import explore
import score
import tail_bounds as bound
import tail_resolution as resolution
from study import DomainError

A, B, E = Q("5.1"), Q("6.7"), Q("0.000020")


def basis(r):
    """Interpolate r^6 D directly in each inverse coordinate. Return signed weights and slopes."""
    weights, slopes = [], []
    for p, sign in ((1, 1), (2, -1)):
        f = (A**-p - r**-p) / (A**-p - B**-p)
        df = p * r ** (-p - 1) / (A**-p - B**-p)
        for x, u, du in ((A, 1 - f, -df), (B, f, df)):
            weights.append(sign * u * (x / r) ** 6)
            slopes.append(sign * (du - 6 * u / r) * (x / r) ** 6)
    return tuple(weights), tuple(slopes)


def combine(row, values):
    return sum(u * v for u, v in zip(row, values, strict=True))


def factor(r):
    w, dw = basis(r)
    s = w[0] + w[2]
    t = 2 + w[0] + w[1] - w[2] - w[3]
    derivative = (dw[0] + dw[2]) * t - s * (dw[0] + dw[1] - dw[2] - dw[3])
    return s / (A**6 * t), derivative / (A**6 * t**2)


def certificate(left, right, endpoints, h, sign):
    """Bernstein coefficients of r^8 (2h ± residual) on this subinterval.

    Each original interpolation weight times r^8 is quadratic. Determine that part
    by three exact values. Convert the power basis in u=(r-left)/(right-left)
    to degree eight Bernstein form, independently of the curvature bound.
    """

    def quadratic(r):
        return sign * r**8 * combine(basis(r)[0], endpoints)

    a, m, b = (quadratic(x) for x in (left, (left + right) / 2, right))
    powers = [2 * h * comb(8, j) * left ** (8 - j) * (right - left) ** j for j in range(9)]
    powers[0] += a
    powers[1] += 4 * m - 3 * a - b
    powers[2] += 2 * (b + a - 2 * m)
    return [sum(powers[j] * comb(i, j) / comb(8, j) for j in range(i + 1)) for i in range(9)]


def primal(matrix, baseline):
    """Minimize h by enumerating vertices of the five-dimensional feasible polyhedron in µK."""
    bounds = np.eye(5)[:4]
    rows = np.vstack((bounds, -bounds, np.c_[matrix, [-2] * 3], np.c_[-matrix, [-2] * 3], -np.eye(5)[4]))
    limits = np.r_[[20.0] * 8, -baseline, baseline, 0.0]
    feasible = []
    for active in combinations(range(len(rows)), 5):
        try:
            vertex = np.linalg.solve(rows[list(active)], limits[list(active)])
        except np.linalg.LinAlgError:
            continue
        if np.all(rows @ vertex <= limits + 1e-8):
            feasible.append(vertex[4])
    return min(feasible)


class Resolution(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.saved = score.load_diagnostic(resolution.ARCHIVE)
        old = score.load_diagnostic("H2.exterior-gas.json")
        angles = score.load_diagnostic("H2.exterior-angles.json")
        cls.ends = [tuple(Q(str(v)) for v in row[-2:]) for row in old["D_K"]]
        cls.means = []
        for raw in angles["weights"]:
            w = tuple(Q(str(v)) for v in raw)
            cls.means.append(tuple(combine(w, z) / sum(w) for z in zip(*cls.ends, strict=True)))
        cls.left, cls.right = map(Q, cls.saved["bracket_A"])

    def test_continuous_optimum_from_original_coordinates(self):
        a, b = self.left, self.right
        self.assertLess(b - a, Q("1e-18"))
        self.assertGreater(factor(a)[1], 0)
        self.assertLess(factor(b)[1], 0)
        self.assertEqual(self.saved["optimum_A"], float((a + b) / 2))
        self.assertAlmostEqual(float(a), 5.517471182428578, places=14)
        for i in range(161):
            r = A + Q(i, 100)
            w, _ = basis(r)
            value, slope = factor(r)
            self.assertEqual(w, bound.columns(r))
            self.assertEqual(w[0] + w[2], A**6 * bound.kernel(r))
            self.assertEqual(w[1] + w[3], -(B**6) * bound.kernel(r))
            self.assertLess(value, factor(a)[0])
            self.assertEqual(slope > 0, r < a)
        loss = 1 - factor(Q("5.52"))[0] / factor(a)[0]
        self.assertAlmostEqual(float(loss), self.saved["grid_relative_loss_upper"], places=16)
        self.assertLess(loss, Q("0.0001"))

    def test_fixed_endpoints_over_the_entire_interval(self):
        d = self.saved
        angular = [A**6 * x - B**6 * y for x, y in self.means]
        poses = [A**6 * x - B**6 * y for x, y in self.ends]
        self.assertLess(max(angular), 0)
        self.assertEqual(angular.index(max(angular[1:])), d["angular_index"])
        self.assertEqual(max(range(9), key=lambda i: abs(poses[i])) + 1, d["pose"])
        self.assertEqual((d["angular_index"], d["pose"], d["constant_poses"]), (10, 4, [8]))
        cases = [*d["poses"], d["original_mean"], d["least_favorable"]]
        for row, (x, y) in zip(cases, self.ends + [self.means[0], self.means[10]], strict=True):
            contrast = A**6 * x - B**6 * y
            self.assertEqual(row["contrast_K_A6"], float(contrast))
            for tag in ("fixed", "equal"):
                lo, h = map(Q, row[tag]["bracket_K"])
                self.assertTrue(0 <= lo <= h <= E)
                self.assertLess(h - lo, Q("1e-21"))
                e = E if tag == "fixed" else h
                w = basis(self.left)[0]
                # Necessary bound from the two limiting endpoint discrepancies and this radius.
                scaled = abs(combine(w, (x, y, x, y)))
                if tag == "fixed":
                    lower = max(Q(0), (scaled - e * (w[0] + w[2] - w[1] - w[3])) / (2 * (1 - w[2] + w[1])))
                else:
                    lower = scaled / (2 + sum(map(abs, w)))
                self.assertEqual(lo, lower)
                errors = bound.shifts(contrast, e, Q(d["factor_bounds"][1]))
                self.assertLessEqual(max(map(abs, errors)), e)
                self.assertEqual(list(map(float, errors)), row[tag]["errors_K"])
                self.assertEqual(float(h), row[tag]["contact_K"])
                ends = tuple(v + t for v, t in zip((x, y, x, y), errors, strict=True))
                for left, right in ((A, self.left), (self.left, self.right), (self.right, B)):
                    for sign in (1, -1):
                        self.assertGreaterEqual(min(certificate(left, right, ends, h, sign)), 0)
                self.assertEqual(h == 0, tag == "fixed" and row is d["poses"][7])

    def test_primal_vertices_match_the_dual_and_exact_contact(self):
        for group, expected in zip(
            self.saved["triplets"], ([5.11, 5.52, 6.69], [5.2, 5.52, 6.6]), strict=True
        ):
            self.assertEqual(group["r_A"], expected)
            mat = [basis(Q(str(r)))[0] for r in expected]
            cols = list(zip(*mat, strict=True))
            for tag, ends in (("angular", self.means[10]), ("column", self.ends[3])):
                raw = group[tag]
                signal = [combine(row, ends + ends) for row in mat]
                dual = tuple(map(Q, raw["dual"]))
                errors = tuple(map(Q, raw["errors_K"]))
                h = Q(raw["exact_K"])
                self.assertEqual(sum(map(abs, dual)), 1)
                self.assertEqual(combine(dual, cols[1]), 0)
                self.assertEqual(combine(dual, cols[2]), 0)
                penalty = E * sum(abs(combine(dual, v)) for v in cols)
                self.assertEqual(combine(dual, signal) - penalty, 2 * h)
                self.assertEqual(max(map(abs, errors)), E)
                residual = [v + combine(row, errors) for row, v in zip(mat, signal, strict=True)]
                self.assertEqual(list(map(abs, residual)), [2 * h] * 3)
                self.assertEqual(raw["cancel_K"], float(h))
                self.assertEqual(raw["contact_K"], float(h))
                self.assertEqual(raw["separated"], h > Q("5e-6"))
                result = primal(np.array(mat, float), np.array(signal, float) * 1e6)
                self.assertAlmostEqual(result, float(h * 10**6), places=7)

    def test_both_signs_and_constant_coefficient_boundary(self):
        probes = tuple(map(Q, ("5.11", "5.52", "6.69")))
        threshold = E * (A**6 + B**6)
        for k in (Q(0), threshold / 2, threshold, threshold + Q("1e-12"), threshold * 2):
            for sign in (-1, 1):
                h, _, errors = bound.triplet(probes, sign * k, E)
                self.assertEqual(h == 0, k <= threshold)
                self.assertLessEqual(max(map(abs, errors)), E)
                for r in probes:
                    w = basis(r)[0]
                    delta = (w[0] + w[2]) * sign * k / A**6
                    self.assertLessEqual(abs(delta + combine(w, errors)), 2 * h)
                if h:
                    test = resolution.three(probes, sign * k)
                    self.assertEqual(test["exact_K"], str(h))
        # The decision guard requires separation strictly greater than 1e-12 K.
        h = bound.triplet(probes, 2 * threshold, E)[0]
        for pad, expected in ((Q(0), False), (Q("5e-13"), False), (Q("6e-13"), True)):
            k = threshold * (1 + (Q("5e-6") + pad) / h)
            self.assertEqual(resolution.three(probes, k)["separated"], expected)

    def test_refuse_malformed_and_unbudgeted_designs(self):
        for r in (A - 1, B + 1, 5.52, True):
            with self.assertRaises(DomainError):
                bound.columns(r)
        for points in ((A, A + 1, B), (A + 1,) * 3, (A + 1,), (A + 1, A + Q("0.1"), B - Q("0.1"))):
            with self.assertRaises(DomainError):
                bound.triplet(points, Q(1), E)
        with self.assertRaises(DomainError):
            bound.shifts(Q(1), Q(0), Q(1))
        with self.assertRaises(DomainError):
            bound.check_witness(Q(1), E, E, [Q(0)] * 4, Q(1))
        for secs in (False, 1.5, -1, 3600):
            with self.assertRaises(DomainError):
                resolution.evaluate(secs)
        for opts in (["--execute"], ["--spent-s", "3600"]):
            proc = subprocess.run(
                [sys.executable, "-IB", "-Werror", resolution.__file__, *opts],
                capture_output=True,
                text=True,
                timeout=30,
                check=False,
            )
            self.assertEqual((proc.returncode, proc.stdout), (2, ""))
            detail = json.loads(proc.stderr)
            self.assertEqual(detail["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            self.assertTrue(detail["fix"])

    def test_offline_projection_rejects_changed_results(self):
        design = score.load_diagnostic("H2.tail-design.json")
        view = explore.tail_series(design, self.saved)
        self.assertEqual(len(view["historical"]), 6)
        self.assertEqual(view["contacts"][0], [[5.52], 0, 0])
        self.assertLess(view["contacts"][2][1], 5e-6)
        self.assertGreater(view["contacts"][1][1], 5e-6)
        with self.assertRaises(DomainError):
            explore.tail_series({**design, "history": []}, self.saved)
        mutated = copy.deepcopy(self.saved)
        mutated["triplets"][1]["angular"]["contact_K"] = 6e-6
        with self.assertRaises(DomainError):
            explore.tail_series(design, mutated)

    def test_replay_preserves_the_miss_and_provenance(self):
        d = self.saved
        self.assertEqual((d["colour"], d["grants"]), ("Estimated", []))
        self.assertTrue(d["dry_only"] and d["post_reveal"] and d["numerical_only"])
        self.assertFalse(
            any(
                d[k]
                for k in ("admitted", "executed", "writes_to_chemdb", "original_forecast_passed", "passed")
            )
        )
        self.assertTrue(d["all_historical_columns_rejected"])
        self.assertEqual(d["single"], {"r_A": 5.52, "angular_contact_K": 0.0, "column_contact_K": 0.0})
        self.assertEqual(len(d["tests"]), 9)
        self.assertEqual([k for k, v in d["tests"].items() if not v], ["inset_separate"])
        self.assertIs(resolution.verify(d, 180), d)
        with self.assertRaises(DomainError):
            resolution.verify({**d, "passed": True, "executed": True}, 200)
        changed = copy.deepcopy(d)
        changed["triplets"][0]["angular"]["dual"][1] = "0"
        with self.assertRaises(DomainError):
            resolution.verify(changed, 220)


if __name__ == "__main__":
    unittest.main()
