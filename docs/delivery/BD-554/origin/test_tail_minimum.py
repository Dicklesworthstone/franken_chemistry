"""Independent tests of a two-distance design and the continuous obstruction in #2151."""

import copy
import subprocess
import sys
import unittest
from fractions import Fraction as Q
from itertools import combinations, product
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import explore
import score
import tail_bounds as bound
import tail_cover as proof
import tail_minimum as study
import tail_pairs as pairs
from study import DomainError

A, B, E, H = Q("5.1"), Q("6.7"), Q("20e-6"), Q("5e-6")


def coeff(r):
    """The original inverse-coordinate interpolants, evaluated without a factored kernel."""
    result = []
    for p, sign in ((1, 1), (2, -1)):
        f = (A**-p - r**-p) / (A**-p - B**-p)
        result.extend([sign * (1 - f) * (A / r) ** 6, sign * f * (B / r) ** 6])
    return tuple(result)


def dot(a, b):
    return sum(x * y for x, y in zip(a, b, strict=True))


def primal(radii, choices, ends):
    """Minimize the larger absolute residual directly for all grid pairs, working in µK.

    A vertex at positive error has at most one free endpoint. If two endpoints
    are free, both residuals must be zero. Enumerate both cases and box corners.
    """
    x = np.asarray(list(map(float, radii)))
    a, b = float(A), float(B)
    cols = []
    for p in (1, 2):
        u = np.interp(x**-p, [b**-p, a**-p], [0, 1])
        sign = 1 if p == 1 else -1
        cols.extend((sign * u * (a / x) ** 6, sign * (1 - u) * (b / x) ** 6))
    rows = np.array(cols).T
    signal = rows @ np.array(ends + ends, dtype=float) * 1e6
    i, j = choices.T
    best = np.full(len(i), np.inf)
    for size in range(3):
        for free in combinations(range(4), size):
            fixed = [k for k in range(4) if k not in free]
            for corner in product((-20.0, 20.0), repeat=len(fixed)):
                base = signal + rows[:, fixed] @ np.array(corner)
                f, g = base[i], base[j]
                if size == 0:
                    best = np.minimum(best, np.maximum(abs(f), abs(g)))
                elif size == 1:
                    u, v = rows[i, free[0]], rows[j, free[0]]
                    for sign in (-1, 1):
                        den = u - sign * v
                        delta = np.divide(sign * g - f, den, out=np.zeros_like(f), where=den != 0)
                        delta = np.clip(delta, -20, 20)
                        best = np.minimum(best, np.maximum(abs(f + u * delta), abs(g + v * delta)))
                else:
                    u, v = rows[i, free[0]], rows[j, free[0]]
                    w, z = rows[i, free[1]], rows[j, free[1]]
                    det = u * z - v * w
                    self_consistent = (abs(w * g - z * f) <= 20 * abs(det)) & (
                        abs(v * f - u * g) <= 20 * abs(det)
                    )
                    best[(det != 0) & self_consistent] = 0
    return best / 2


def evaluate_form(polynomial, point):
    return sum(
        coefficient * point[0] ** i * point[1] ** j * point[2] ** k
        for (i, j, k), coefficient in polynomial.items()
    )


class Minimum(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.saved = score.load_diagnostic(study.ARCHIVE)
        gas = score.load_diagnostic("H2.exterior-gas.json")
        weights = score.load_diagnostic("H2.exterior-angles.json")["weights"]
        cls.ends = [tuple(Q(str(v)) for v in row[-2:]) for row in gas["D_K"]]
        cls.means = []
        for row in weights[1:]:
            w = tuple(Q(str(v)) for v in row)
            cls.means.append(tuple(dot(w, z) / sum(w) for z in zip(*cls.ends, strict=True)))
        cls.extremes = {"angular": cls.means[9], "column": cls.ends[3]}

    def test_entire_grid_against_primal_vertices(self):
        radii = [Q(i, 100) for i in range(511, 670)]
        self.assertEqual(tuple(radii), pairs.GRID)
        joint = np.array(list(combinations(range(len(radii)), 2)))
        self.assertEqual(len(joint), self.saved["pairs_tested"])
        self.assertEqual(len(joint), 12561)
        exact = {key: [] for key in self.extremes}
        fields = [pairs.data(r) for r in radii]
        for i, j in joint:
            normals = tuple(pairs.directions(fields[i], fields[j]))
            self.assertEqual(len(normals), 6)
            for key, (a, b) in self.extremes.items():
                value = pairs.threshold(normals, A**6 * a - B**6 * b, E)
                exact[key].append(float(value * 10**6))
        for name, ends in self.extremes.items():
            h = primal(radii, joint, ends)
            np.testing.assert_allclose(h, exact[name], atol=1e-7, rtol=0)
            winner = self.saved["grid"][name]
            self.assertEqual(np.count_nonzero(h > 5 + 5e-7), winner["above"])
            self.assertEqual(np.count_nonzero(abs(h - h.max()) < 1e-8), winner["ties"])
            self.assertEqual([float(radii[i]) for i in joint[np.argmax(h)]], winner["best"]["r_A"])
            self.assertAlmostEqual(h.max(), float(Q(winner["best"]["exact_K"]) * 10**6), places=7)
        self.assertEqual(self.saved["grid"]["angular"]["above"], 0)
        self.assertEqual(self.saved["grid"]["column"]["above"], 1316)

    def test_exact_pair_witnesses_at_contact(self):
        for name, ends in self.extremes.items():
            for row in (self.saved["planned"][name], self.saved["grid"][name]["best"]):
                h = Q(row["exact_K"])
                m = [coeff(Q(str(r))) for r in row["r_A"]]
                y = [dot(w, ends + ends) for w in m]
                errors = list(map(Q, row["errors_K"]))
                dual = list(map(Q, row["dual"]))
                self.assertLessEqual(max(map(abs, errors)), E)
                self.assertEqual(max(abs(a + dot(w, errors)) for w, a in zip(m, y, strict=True)), 2 * h)
                self.assertEqual(sum(map(abs, dual)), 1)
                self.assertEqual(
                    dot(y, dual) - E * sum(abs(dot(c, dual)) for c in zip(*m, strict=True)), 2 * h
                )
                self.assertEqual(row["separated"], h > H)
                self.assertEqual(row["contact_K"], float(h))

    def test_all_four_triangles_from_original_basis(self):
        # Each degree-ten homogeneous polynomial is determined by its values on
        # the 66-point degree-ten triangular lattice. Test all six forms there.
        data = self.saved["continuous"]
        records = {q["path"]: q["upper_K"] for q in data["triangle"]}
        self.assertEqual(list(records), ["0", "1", "2", "3"])
        mid = (A + B) / 2
        triangles = (
            ((A, A), (A, mid), (mid, mid)),
            ((A, mid), (A, B), (mid, B)),
            ((mid, mid), (mid, B), (B, B)),
            ((A, mid), (mid, B), (mid, mid)),
        )
        # Vertex order permutes barycentric coordinates but leaves each inequality unchanged.
        for actual, expected in zip(proof.split(proof.TRIANGLE), triangles, strict=True):
            self.assertCountEqual(actual, expected)
        a, b = self.means[9]
        k = abs(A**6 * a - B**6 * b)
        highest = Q(0)
        for p, triangle in enumerate(triangles):
            sites = {}
            for u in range(11):
                for v in range(11 - u):
                    point = (u, v, 10 - u - v)
                    x, y = (dot(point, vals) / 10 for vals in zip(*triangle, strict=True))
                    X, Y = coeff(x), coeff(y)
                    sites[point] = (
                        x**8 * y**8 * 10**10,
                        ((X[0] + X[2]) / A**6, *map(abs, X)),
                        ((Y[0] + Y[2]) / A**6, *map(abs, Y)),
                    )
            for j, ratio in enumerate(records[str(p)], 1):
                h = Q(ratio)
                self.assertLessEqual(h, H)
                highest = max(highest, h)
                norm, rays = proof.facet(triangle, j)
                for poly in (norm, *rays):
                    self.assertEqual(len(poly), 66)
                    self.assertTrue(all(min(key) >= 0 and sum(key) == 10 for key in poly))
                for point, (factor, x, y) in sites.items():
                    self.assertEqual(evaluate_form(norm, point), factor * (x[j] + y[j]))
                    for i, poly in enumerate(rays):
                        self.assertEqual(evaluate_form(poly, point), factor * (x[i] * y[j] - x[j] * y[i]))
                # Check both signs for all nonnegative barycentric coordinates, without sampling.
                signs = [1 if evaluate_form(ray, (1, 1, 1)) >= 0 else -1 for ray in rays[1:]]
                for key, value in norm.items():
                    self.assertGreaterEqual(value, 0)
                    allowance = 2 * h * value + E * dot(signs, [col[key] for col in rays[1:]])
                    self.assertGreaterEqual(allowance, k * abs(rays[0][key]))
        self.assertEqual(float(highest), data["angular_upper_K"])
        self.assertLess(highest, Q("4.483e-6"))

    def test_one_exact_report_is_insufficient_at_every_pose(self):
        r = Q(self.saved["single"]["min_at_A"])
        minimum = Q(self.saved["single"]["min_slack_K_A8"])
        self.assertTrue(A < r < B and minimum > 0)
        for i, ends in enumerate(self.ends):

            def cleared(t, ends=ends):
                basis = coeff(t)
                return t**8 * (E * sum(map(abs, basis)) - abs(dot(basis, ends + ends)))

            # Nonnegative quadratic Bernstein coefficients on both sides of the stored extremum.
            for left, right in ((A, r), (r, B)):
                a, m, b = [cleared(t) for t in (left, (left + right) / 2, right)]
                self.assertGreaterEqual(min(a, 2 * m - (a + b) / 2, b), minimum)
            if i == 3:
                self.assertEqual(cleared(r), minimum)

    def test_minima_require_every_competing_shape(self):
        def margins(t, rows):
            w = coeff(t)
            for pair in (w[:2], tuple(-x for x in w[2:])):
                gaps = [(b - a) * (t - A) / (B - A) + a - dot(pair, (a, b)) for a, b in rows]
                yield max(min(gaps), -max(gaps), Q(0)) - E * (1 + sum(pair)) - 2 * H

        result = self.saved
        self.assertEqual(
            [Q(x) for x in result["pose_four_L_margins_K"].values()],
            list(margins(Q("5.74"), [self.ends[3]])),
        )
        self.assertEqual(result["planned"]["column"]["r_A"], [5.74, 6.69])
        self.assertEqual(result["triplet"]["r_A"], [5.11, 5.52, 6.69])
        for a, b in self.means:
            self.assertLess(A**6 * a - B**6 * b, 0)
            self.assertLessEqual(A**6 * a - B**6 * b, A**6 * self.means[9][0] - B**6 * self.means[9][1])
        vertex_margins = list(margins(Q("5.52"), self.means))
        self.assertEqual([Q(x) for x in result["triplet"]["angular_L_margins_K"].values()], vertex_margins)
        self.assertGreater(min(vertex_margins), bound.PAD)
        self.assertGreater(Q(result["triplet"]["angular_contact_K"]), H + bound.PAD)
        enough = []
        for i, ends in enumerate(self.ends, 1):
            pair = primal([Q("5.74"), Q("6.69")], np.array([[0, 1]]), ends)[0]
            if pair > 5 + 5e-7 and min(margins(Q("5.74"), [ends])) > bound.PAD:
                enough.append(i)
        self.assertEqual(enough, result["sufficient_poses"])
        self.assertEqual(enough, [1, 2, 4, 5])
        self.assertEqual(result["minimum_distances"], {"column": 2, "angular": 3})

    def test_signs_zero_noise_and_refusals(self):
        r, s = Q("5.74"), Q("6.69")
        symmetric = []
        for sign in (1, -1):
            h, _, shift = pairs.certify((r, s), Q(15 * sign), E)
            symmetric.append(h)
            self.assertGreater(h, 0)
            self.assertLessEqual(max(map(abs, shift)), E)
            zero, _, zeros = pairs.certify((r, s), Q(sign), E)
            self.assertEqual(zero, 0)
            self.assertLessEqual(max(map(abs, zeros)), E)
            exact, _, _ = pairs.certify((r, s), Q(15 * sign), Q(0))
            self.assertEqual(exact, 15 * max(bound.kernel(r), bound.kernel(s)) / 2)
        self.assertEqual(*symmetric)
        self.assertEqual(pairs.certify((r, s), Q(0), Q(0))[0], 0)
        for points in ((A, s), (r, B), (r, r), (s, r), (r,), (5.74, s)):
            with self.assertRaises(DomainError):
                pairs.certify(points, Q(1), E)
        with self.assertRaises(DomainError):
            pairs.certify((r, s), Q(1), -E)
        with self.assertRaises(DomainError):
            proof.cover(Q(1), E, -H, lambda: None)
        for value in (3600, False, -1, 0.5):
            with self.assertRaises(DomainError):
                study.evaluate(value)
        command = [sys.executable, "-IB", "-Werror", study.__file__, "--execute"]
        result = subprocess.run(command, capture_output=True, check=False, timeout=30)
        self.assertEqual((result.stdout, result.returncode), (b"", 2))
        self.assertIn(b"FCHEM-RUNG-OUT-OF-DOMAIN", result.stderr)

    def test_explorer_distinguishes_preset_pair_from_grid_optimum(self):
        d = self.saved
        view = explore.minimum_series(d)
        self.assertEqual(view["pair"][0], [5.74, 6.69])
        self.assertEqual(view["best"], [5.62, 6.69])
        self.assertTrue(view["pair"][1] < H < view["pair"][2] < view["threshold"])
        self.assertEqual(view["poses"], [1, 2, 4, 5])
        with self.assertRaises(DomainError):
            explore.minimum_series({**d, "inset_prediction_passed": True})
        with self.assertRaises(DomainError):
            explore.minimum_series({**d, "minimum_distances": {"column": 2, "angular": 2}})

    def test_exact_replay_and_no_promotion(self):
        d = self.saved
        self.assertTrue(d["dry_only"] and d["post_reveal"] and d["numerical_only"])
        self.assertEqual(d["colour"], "Estimated")
        self.assertFalse(
            any(
                d[k]
                for k in (
                    "executed",
                    "admitted",
                    "grants",
                    "original_forecast_passed",
                    "inset_prediction_passed",
                    "writes_to_chemdb",
                )
            )
        )
        self.assertTrue(d["passed"] and all(d["tests"].values()) and len(d["tests"]) == 6)
        self.assertTrue(d["all_historical_columns_rejected"])
        self.assertIs(study.verify(d, 380), d)
        changed = copy.deepcopy(d)
        changed["continuous"]["triangle"][0]["upper_K"][0] = "1"
        with self.assertRaises(DomainError):
            study.verify(changed, 430)


if __name__ == "__main__":
    unittest.main()
