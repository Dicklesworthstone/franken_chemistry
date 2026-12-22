"""Composition, temperature and activity checks. Archive tests require both local source folders."""

import argparse
import io
import json
import random
import sys
import unittest
from contextlib import redirect_stdout
from copy import deepcopy
from fractions import Fraction as F
from itertools import product
from math import exp, fsum, log
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check as replay
import indicator as d
import indicator_activity as a
from thermal_crystal import _group_curvature
from thermal_estimates import DomainError, Solid

PURE = GROUPS = None


def masses(x):
    return [n * (14027 * k + 31998) for n, k in zip(x, d.CARBONS, strict=True)]


def center_and_edges():
    for name, w in d.MASS.items():
        for left, right, offset in product((-1, 0, 1), (-1, 0, 1), (-1, 0, 1) if 0 < w < 1 else (0,)):
            yield name, d.candidate.weighed(d.A + d.TOL * left, d.B + d.TOL * right, w + d.TOL * offset)[0]


class Public(unittest.TestCase):
    def test_exact_mean_mass_and_pooled_amounts(self):
        for w in d.MASS.values():
            for x in d.candidate.weighed(d.A, d.B, w):
                self.assertEqual(sum(x), 1)
                self.assertEqual(sum(v * n for v, n in zip(x, d.CARBONS, strict=True)), F("12.72"))
                self.assertEqual(sum(masses(x)), 14027 * F("12.72") + 31998)
            self.assertEqual(d.candidate.weighed(d.A, d.B, w), d.candidate.commands(d.A, d.B, w))

    def test_mass_share_survives_independent_composition_error(self):
        changed = 0
        for name in d.MASS:
            for left, right, w in d.corners(name):
                pool, stock_b, stock_a = d.candidate.weighed(left, right, w)
                mass = masses(pool)
                self.assertEqual(sum(mass[:2]) / sum(mass), w)
                self.assertEqual(sum(pool), 1)
                for i, x in enumerate((stock_a, stock_b)):
                    self.assertEqual(sum(x), 1)
                    for j in range(2 * i, 2 * i + 2):
                        self.assertEqual(
                            mass[j] / sum(mass), (w if not i else 1 - w) * masses(x)[j] / sum(masses(x))
                        )
                wrong = masses(d.candidate.commands(left, right, w)[0])
                changed += sum(wrong[:2]) / sum(wrong) != w
        self.assertEqual(changed, 12)

    def test_refuse_bad_mole_and_mass_inputs(self):
        for key in range(3):
            for z in (True, False, "0.5", float("nan"), float("inf"), -0.001, 1.01):
                v = [d.A, d.B, F(".35")]
                v[key] = z
                with self.assertRaises(DomainError):
                    d.candidate.weighed(*v)

    def test_branch_switch_minimum_inside_mass_interval(self):
        # Equal synthetic cards. The maximum of the C12 and C14 branches
        # has a minimum at equal shares, away from both endpoint recipes.
        cards = [Solid(200, 320, 30000)] * 4

        def point(w):
            return F(1, 6), F(5, 6), F(w)

        values = [point(".49"), point(".51")]
        middle = d.candidate.clear(cards, d.candidate.weighed(*point(".5"))[0])
        self.assertLess(middle, min(d.candidate.clear(cards, d.candidate.weighed(*v)[0]) for v in values))
        (lo, hi), data = d.envelope(cards, values)
        self.assertLess(lo, middle)
        self.assertGreater(hi, middle)
        self.assertEqual(data["possible_last"], ["C14", "C12"])

    def test_zero_and_invalid_activity(self):
        self.assertEqual(d.ln(F(1)), (0, 0))
        self.assertEqual(a.penalty([F(".99"), F("1.1")], False), 0)
        self.assertGreater(a.penalty([F(".99"), F("1.1")], True), 0)
        with self.assertRaises(DomainError):
            a.read_table(Path.cwd(), "unfitted")
        with self.assertRaises(DomainError):
            d.envelope([], d.corners("pool"))
        with self.assertRaises(DomainError):
            d.envelope([Solid(200, 320, 30000)] * 4, [(d.A, d.B, F(1)), (d.A, d.B, F(".5"))])

    def test_activity_boundary_at_isothermal_equality(self):
        self.assertEqual(d.branch(Solid(200, 320, 30000), F(1), True), 320 - d.ICE)
        low, high = d.ln(F(".35"))
        self.assertTrue(low < high)
        self.assertAlmostEqual(float(low), log(0.35), places=14)
        self.assertEqual(
            a.state([Solid(200, 320, 30000)], {0: ("test", 0, 0, F(-2), F(2))})["state"], "unresolved"
        )

    def test_public_assumptions(self):
        self.assertEqual(len(list(center_and_edges())), 99)
        for name in d.MASS:
            for a0, b0, w in d.corners(name, True):
                self.assertEqual(d.candidate.commands(a0, b0, w), d.candidate.weighed(a0, b0, w))


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.variants = d.sensitivity.variants(PURE)
        cls.standard = d.analyze(PURE)
        cls.audit = a.analyze(PURE, GROUPS)
        cls.liquids = {k: a.Acids(GROUPS, k) for k in a.PAGES}

    def test_two_replays_and_changed_output(self):
        recipe = d.candidate.screen(PURE / "acids.json")
        training = d.candidate.chain.references(PURE / "acids.json")

        def encoded(record):
            return (
                json.dumps(record, sort_keys=True, allow_nan=False, separators=(",", ":")) + "\n"
            ).encode()

        new = encoded(recipe)
        replay.check_candidate(new, recipe, training)
        original = deepcopy(recipe)
        original.pop("corner_basis")
        for k, table in original["tests"].items():
            old = [
                d.candidate.prediction(
                    self.variants[k],
                    recipe["x8_in_A"] + da,
                    recipe["x12_in_B"] + db,
                    recipe["A_in_pool"] + df,
                )
                for da, db, df in product((-0.005, 0.005), repeat=3)
            ]
            table["corner_span_C"] = [[min(col), max(col)] for col in zip(*old, strict=True)]
        with redirect_stdout(io.StringIO()) as log_output:
            replay.check_candidate(encoded(original), recipe, training)
        self.assertIn("Historical", log_output.getvalue())
        for changed in (
            new.replace(b"false", b"0"),
            new.replace(b"35", b"36", 1),
            encoded(original) + b" ",
        ):
            with self.assertRaises(ValueError):
                replay.check_candidate(changed, recipe, training)

    def test_ideal_envelopes_and_fixed_selection(self):
        self.assertFalse(self.standard["admitted"] or self.standard["grants"])
        self.assertEqual(len(self.variants), 5)
        for key, cards in self.variants.items():
            rec = self.standard["sets"][key]
            for fill, x in center_and_edges():
                expected = (
                    max(
                        v.fusion_J_mol / (v.fusion_J_mol / v.tm_K - d.R * log(z))
                        for z, v in zip(x, cards, strict=True)
                        if z
                    )
                    - 273.15
                )
                lo, hi = rec["independent"]["fills"][fill]["clearing_C"]
                self.assertLessEqual(lo - 1e-10, expected)
                self.assertGreaterEqual(hi + 1e-10, expected)
            self.assertGreater(rec["independent"]["gap_K"]["mirror-pool"][0], 5)
            self.assertEqual(rec["independent"]["fills"]["equal"]["possible_last"], ["C14"])
        self.assertTrue(
            0.04509 < self.standard["sets"]["affine"]["old_pool_corners"]["largest_abs_K"] < 0.04510
        )

    def test_shared_and_independent_stock_gap(self):
        result = self.standard["donor_stock_comparison"]
        self.assertLess(result["separate_matched_pairs_gap_K"][1], 0)
        lo, hi = result["common_minimum_gap_K"]
        self.assertTrue(0.039 < lo <= hi < 0.042)
        self.assertEqual(result["common_stock_boxes"], 1024)
        cards = self.variants["donor"]
        for da, db in product(range(-5, 6), repeat=2):
            for dw, dv in product((-0.005, 0, 0.005), repeat=2):
                x = float(d.A) + da * 0.001
                y = 0.88 + db * 0.001
                first = d.candidate.clear(cards, d.candidate.weighed(x, y, 0.35 + dw)[0])
                second = d.candidate.clear(cards, d.candidate.weighed(x, y, 0.50 + dv)[0])
                self.assertGreaterEqual(second - first, lo - 1e-10)

    def test_all_activities_from_independent_bulk_derivatives(self):
        checked = 0
        for model in self.liquids.values():
            for w in d.MASS.values():
                x = list(map(float, d.candidate.weighed(d.A, d.B, w)[0]))
                for t in (280.0, 308.15, 350.0):
                    profile = model.bulk.at(t)
                    gammas = model.at(t).log_gamma(x, t)
                    for i, value in enumerate(gammas):

                        def total(delta, i=i, x=x, profile=profile, t=t):
                            n = x.copy()
                            n[i] += delta
                            return fsum(n) * profile([y / fsum(n) for y in n])[0] / (d.R * t)

                        h = 1e-4
                        # One-sided extrapolation also works at zero concentration.
                        derivative = (-3 * total(0) + 4 * total(h) - total(2 * h)) / (2 * h)
                        self.assertAlmostEqual(value, derivative, delta=1e-8)
                        checked += 1
        self.assertEqual(checked, 120)

    def test_stock_tolerance_intervals_include_every_grid_activity(self):
        checked = 0
        for model in self.liquids.values():
            ts = (F("308.05"), F("308.25"))
            bounds = {fill: model.drives(a.formulas(fill, True), ts) for fill in d.MASS}
            for fill, point in center_and_edges():
                x = list(map(float, point))
                for t in (ts[0], a.BATH, ts[1]):
                    gamma = model.at(float(t)).log_gamma(x, float(t))
                    for i, (_, lo, hi, low, high) in bounds[fill].items():
                        self.assertTrue(float(lo) - 1e-11 <= gamma[i] <= float(hi) + 1e-11)
                        self.assertTrue(float(low) - 1e-11 <= gamma[i] + log(x[i]) <= float(high) + 1e-11)
                        checked += 1
        self.assertEqual(checked, 2160)

    def test_global_curvature_against_full_matrix(self):
        rng = random.Random(41272)
        for model in self.liquids.values():
            floor = model.liquid_floor((F(280), F(350)))
            self.assertGreater(floor, F(".8"))
            for _ in range(160):
                y = [rng.expovariate(1) for _ in range(4)]
                x = [z / sum(y) for z in y]
                t = rng.uniform(280, 350)
                h = _group_curvature(x, model.at(t), t)
                v = [rng.uniform(-1, 1) for _ in range(4)]
                q = fsum(v[i] * v[j] * h[i][j] for i, j in product(range(4), repeat=2))
                self.assertGreaterEqual(q, float(floor) * fsum(z * z for z in v))

    def test_identical_group_sums_have_distinct_volume_laws(self):
        for key, result in self.audit["models"].items():
            values = [item["ln_gamma"]["C18"] for item in result["fills"].values()]
            if key == "original":
                self.assertLess(max(values) - min(values), 1e-12)
            else:
                self.assertGreater(max(values) - min(values), 1e-5)
            for fill, table in result["fills"].items():
                for k, row in table["sets"].items():
                    self.assertEqual(row["crossing"]["C"] < 35, row["nominal"]["state"] == "clear")
                    if fill == "pool":
                        self.assertEqual(row["nominal"]["state"], "clear")
                    if fill == "equal" and k == "donor":
                        self.assertEqual(row["stock_error"]["state"], "unresolved")

    def test_failure_and_precision_witnesses(self):
        self.assertFalse(self.audit["admitted"] or self.audit["grants"])
        for name, item in self.audit["models"].items():
            rows = item["pool_check"]
            found = [
                (p["a_b_w"], k)
                for p in rows["corners"]
                for k, v in p["states"].items()
                if v["state"] == "solid"
            ]
            self.assertEqual(len(found), 2 if name == "dortmund" else 0)
            for (_, b, w), k in found:
                self.assertEqual((b, w, k), (0.875, 0.345, "paper_T_donor_H"))
            grid = rows["x12_grid"]
            self.assertEqual(len(grid), 11)
            self.assertEqual(grid[4]["expanded"]["status"], "clear")
            self.assertEqual(grid[5]["exact"]["status"], "clear")
            self.assertEqual(
                grid[5]["expanded"]["status"], "counterexample" if name == "dortmund" else "clear"
            )
            for row in grid:
                for label, t in (("exact", 308.15), ("expanded", 308.05)):
                    x = list(
                        map(float, d.candidate.weighed(d.A - d.TOL, 0.88 - row["half_width"], 0.345)[0])
                    )
                    g = self.liquids[name].at(t).log_gamma(x, t)
                    ratio = max(
                        log(z * exp(a0)) + c.fusion_J_mol / d.R * (1 / t - 1 / c.tm_K)
                        for cards in self.variants.values()
                        for z, a0, c in zip(x, g, cards, strict=True)
                    )
                    lo, hi = row[label]["worst_drive"]
                    self.assertAlmostEqual(ratio, lo, delta=1e-11)
                    self.assertLessEqual(ratio, hi + 1e-11)


def load_tests(loader, _standard, _pattern):
    tests = loader.loadTestsFromTestCase(Public)
    if PURE:
        tests.addTests(loader.loadTestsFromTestCase(Archive))
    return tests


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sources", type=Path)
    parser.add_argument("--groups", type=Path)
    opts, extra = parser.parse_known_args()
    PURE, GROUPS = opts.sources, opts.groups
    if bool(PURE) != bool(GROUPS):
        parser.error("Use both --sources and --groups together.")
    unittest.main(argv=[sys.argv[0], *extra])
