"""Public synthetic controls for the fixed archive comparison. No published rows or parameters."""

import json
import math
import random
import subprocess
import sys
import unittest
from copy import deepcopy
from dataclasses import replace
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import acid_contrast as c


def parameters(a=13, b=27):
    return {
        "subgroups": {
            "CH3": ["1", 0.25, 0.25],
            "CH2": ["1", 0.25, 0.25],
            "HCOOH": ["20", 1.0, 1.0],
            "COOH": ["20", 0.25, 0.25],
        },
        "interaction_K": {"1": {"20": a}, "20": {"1": b}},
    }


COLD = c.Reading(c.COLD, (4, 5), 5, F(230), F(11, 20))
WARM = c.Reading(c.WARM, (1, 4), 4, F(240), F(11, 20))
MASS = {1: F(40), 4: F(80), 5: F(100)}


def models(params):
    return {row.pair: c.Binary(row.pair, params, F(220)) for row in (COLD, WARM)}


class Curvature(unittest.TestCase):
    def test_bound_against_direct_gibbs_and_both_interaction_directions(self):
        for a, b in [(0, 0), (1, 340), (460, 2)]:
            p = parameters(a, b)
            p["subgroups"]["CH2"][2] = 0.19
            p["subgroups"]["HCOOH"][1] = 0.75
            for model in models(p).values():
                group, bulk = c.activity.group_models(model.pair, model.counts, p)
                t = float(model.t_min)
                profile = bulk.at(t)

                def energy(v, profile=profile, t=t):
                    return profile([v, 1 - v])[0] / (c.R * t) + v * math.log(v) + (1 - v) * math.log1p(-v)

                def slope(v, group=group, t=t):
                    m, n = group.log_gamma([v, 1 - v], t)
                    return math.log(v / (1 - v)) + m - n

                for i in range(1, 20):
                    x = F(i, 20)
                    y = float(x)
                    lo = model.curvature_bound(x, x)
                    hi = model.curvature_bound(x, x, point_upper=True)
                    self.assertLessEqual(lo, hi)
                    self.assertLessEqual(hi - lo, F(1, 10**40))
                    self.assertLessEqual(model.curvature_bound(x - F(1, 20), x + F(1, 20)), lo)
                    self.assertAlmostEqual(
                        float(lo), (slope(y + 1e-6) - slope(y - 1e-6)) / 2e-6, delta=1e-6
                    )
                    self.assertAlmostEqual(
                        float(lo), (energy(y + 1e-5) + energy(y - 1e-5) - 2 * energy(y)) / 1e-10, delta=6e-5
                    )

    def test_joint_bounds_cover_direct_values_with_complement(self):
        p = parameters()
        for row in (WARM, COLD):
            model = models(p)[row.pair]
            self.assertGreater(model.floor, 0)
            group, _ = c.activity.group_models(model.pair, model.counts, p)
            xs, coarse, tight = model.box(row, F(1, 20))
            self.assertEqual(xs[4], (row.fraction(4) - F(1, 20), row.fraction(4) + F(1, 20)))
            for k in row.pair:
                self.assertLessEqual(coarse[k][0], tight[k][0])
                self.assertGreaterEqual(coarse[k][1], tight[k][1])
            for j in range(11):
                x = float(row.x_first) + (j - 5) / 100
                for dt in range(-3, 4):
                    gamma = group.log_gamma([x, 1 - x], float(row.temperature) + dt)
                    for k, z, g in zip(row.pair, (x, 1 - x), gamma, strict=True):
                        self.assertLessEqual(float(tight[k][0]), math.log(z) + g + 1e-12)
                        self.assertGreaterEqual(float(tight[k][1]), math.log(z) + g - 1e-12)

    def test_no_logarithm_of_zero(self):
        model = models(parameters())[WARM.pair]
        _, _, bounds = model.box(replace(WARM, x_first=F(1, 100)), F(1, 20))
        self.assertIsNone(bounds[1][0])
        self.assertEqual(bounds[4][1], 0)
        self.assertLess(bounds[4][0], 0)

    def test_nonconvex_falls_back_and_refuses_sharp_ordering(self):
        p = parameters(2000, 2000)
        for v in p["subgroups"].values():
            v[1] *= 4
            v[2] *= 4
        both = models(p)
        m = both[WARM.pair]
        self.assertIsNone(m.floor)
        report = m.stability()
        self.assertEqual(report["grid_at_minimum_T"], 999)
        self.assertGreater(report["negative_upper_bounds"], 0)
        self.assertLess(report["witness"]["upper"], 0)
        _, coarse, fallback = m.box(WARM, F(1, 20))
        self.assertEqual(coarse, fallback)
        with self.assertRaises(c.DomainError):
            c.separation(both, COLD, WARM, F(0))

    def test_curvature_domain_and_interaction_checks(self):
        with self.assertRaises(c.DomainError):
            models(parameters(-1, 0))
        m = models(parameters())[WARM.pair]
        with self.assertRaises(c.DomainError):
            m.curvature_bound(F(0), F(1), point_upper=True)
        for row in (COLD, replace(WARM, temperature=F(221))):
            with self.assertRaises(c.DomainError):
                m.box(row, F(0))


class Comparisons(unittest.TestCase):
    def test_cold_assignment_is_not_required_but_warm_assignment_matters(self):
        data = {r.source: r for r in (WARM, COLD)}
        boxes = {key: {k: (r.fraction(k),) * 2 for k in r.pair} for key, r in data.items()}
        result = c.conflicts(data, boxes)
        self.assertEqual(result, {"assigned": 1, "unassigned": 0, "warm_blocked_components": [4]})
        data[c.COLD] = replace(COLD, crystal=4)
        self.assertEqual(result, c.conflicts(data, boxes))
        data[c.WARM] = replace(WARM, crystal=1)
        self.assertEqual(c.conflicts(data, boxes)["assigned"], 0)
        with self.assertRaises(c.DomainError):
            c.panel(data, parameters(), MASS)

    def test_touching_intervals_are_not_counted(self):
        touching = replace(WARM, temperature=COLD.temperature + 6)
        data = {r.source: r for r in (touching, COLD)}
        boxes = {key: {k: (r.fraction(k),) * 2 for k in r.pair} for key, r in data.items()}
        self.assertEqual(c.conflicts(data, boxes)["assigned"], 0)
        with self.assertRaises(c.DomainError):
            c.separation(models(parameters()), COLD, touching, F(0))

    def test_two_different_cold_rows_can_block_both_species(self):
        other = c.Reading((99, 1), (1, 2), 2, COLD.temperature, F(3, 5))
        data = {r.source: r for r in (WARM, COLD, other)}
        boxes = {key: {k: (r.fraction(k),) * 2 for k in r.pair} for key, r in data.items()}
        self.assertEqual(c.conflicts(data, boxes)["unassigned"], 1)
        boxes[c.COLD][4] = (None, F(4, 5))
        self.assertEqual(c.conflicts(data, boxes)["unassigned"], 0)

    def test_bracket_requires_actual_opposite_sign_at_named_corner(self):
        m = models(parameters())
        cut = c.threshold(m, COLD, WARM)
        self.assertLess(cut["ordering_possible_at"] - cut["excluded_through"], 0.0001)
        self.assertLess(cut["ln_ratio_upper_at_corner"], 0)
        self.assertGreater(cut["ln_ratio_lower_at_exclusion"], 0)
        for key in ("excluded_through", "ordering_possible_at"):
            r = cut[key]
            values = []
            for row, sign in ((COLD, -1), (WARM, 1)):
                model = m[row.pair]
                pair = [f"C{k}" for k in row.pair]
                counts = {f"C{k}": v for k, v in model.counts.items()}
                g = c.activity.group_models(pair, counts, model.parameters)
                t = float(row.temperature) - sign * 3
                x = float(row.fraction(4)) + sign * r
                first = x if pair[0] == "C4" else 1 - x
                values.append(
                    math.log(x) + c.activity.group_support(pair, 84500, t, first, g)[pair.index("C4")]
                )
            self.assertEqual(values[0] > values[1], key == "excluded_through")
        self.assertIsNone(c.threshold(m, replace(COLD, x_first=F(4, 5)), WARM))

    def test_no_permission_or_mechanism_claim(self):
        out = c.panel({r.source: r for r in (COLD, WARM)}, parameters(), MASS)
        self.assertTrue(out["post_reveal"])
        self.assertEqual(out["colour"], "Estimated")
        self.assertFalse(out["admitted"] or out["grants"] or out["writes_to_chemdb"])
        self.assertEqual(len(out["tests"]), 4)
        for r in out["tests"]:
            self.assertEqual("warm_solid_activity_upper" in r, r["unifac_conflict"])


class Stocks(unittest.TestCase):
    def test_shared_extreme_is_attained_and_stronger_than_independent(self):
        x, y, q = F(3, 5), F(2, 5), F(1, 100)
        separate, shared = c.impurity_ratios(x, y, MASS)
        self.assertGreater(shared, separate)
        n4 = 1 - q
        nc = x * n4
        nw = y * n4 + (1 - y) * q * MASS[1] / MASS[4]
        cold = nc / (n4 + q * (x * MASS[4] + (1 - x) * MASS[5]) / 18)
        warm = nw / (nw + (1 - y) * n4 + y * q * MASS[4] / 18)
        self.assertEqual(cold / warm, shared)
        self.assertEqual(c.impurity_ratios(x, y, MASS, F(0)), (x / y, x / y))

    def test_first_possible_stock_errors_use_finite_molar_masses(self):
        x, y = F(3, 5), F(2, 5)
        for ratio in (F(1), F("1.2649"), x / y):
            limits = c.stock_switch(x, y, MASS, ratio)
            for i, name in enumerate(("independent", "shared_c4")):
                lo, hi = map(F, (limits[name]["excluded_through"], limits[name]["ordering_possible_at"]))
                self.assertLessEqual(hi - lo, F(1, 2**40))
                self.assertGreaterEqual(c.impurity_ratios(x, y, MASS, lo)[i], ratio)
                # Explicit balance on each stock. Use 18 g/mol impurity in
                # the cold stocks and actual C4 as the warm partner impurity.
                a = 1 - hi
                cold = x * a / (a + hi * (x * MASS[4] + (1 - x) * MASS[5]) / 18)
                target = y * (a if i else 1) + (1 - y) * hi * MASS[1] / MASS[4]
                other = (1 - y) * a + (y * hi * MASS[4] / 18 if i else 0)
                self.assertLess(cold / (target / (target + other)), ratio)
            self.assertLessEqual(limits["independent"]["ordering_possible_at"],
                                 limits["shared_c4"]["ordering_possible_at"])
        self.assertEqual(c.stock_switch(x, y, MASS, x / y)["independent"]["excluded_through"], 0)
        already = c.stock_switch(y, x, MASS, F(1))
        for item in already.values():
            self.assertIsNone(item["excluded_through"])
            self.assertEqual(item["ordering_possible_at"], 0)

    def test_no_switch_claim_for_inexact_inputs_or_infeasible_masses(self):
        for ratio in (F(99, 100), True, 1.2649):
            with self.assertRaises(c.DomainError):
                c.stock_switch(F(3, 5), F(2, 5), MASS, ratio)
        with self.assertRaises(c.DomainError):
            c.stock_switch(F(99, 100), F(1, 100), {1: 17, 4: 18, 5: 18}, F(1))

    def test_generated_common_lots_allow_mixed_contamination(self):
        rng = random.Random(55426)
        for _ in range(1000):
            x, y = (F(rng.randint(1, 99), 100) for _ in range(2))
            separate, common = c.impurity_ratios(x, y, MASS)
            self.assertLessEqual(separate, common)
            target, cold, warm = (F(rng.randint(0, 100), 10000) for _ in range(3))
            b = target * MASS[4] / rng.randint(18, 300)

            def actual(z, impurity, solvent, target=target, b=b):
                added = impurity * F(rng.randint(0, 100), 100)
                a = z * (1 - target) + (1 - z) * added * MASS[solvent] / MASS[4]
                extra = (impurity - added) * MASS[solvent] / rng.randint(18, 300)
                return a / (a + z * b + (1 - z) * (1 - impurity + extra))

            self.assertGreaterEqual(actual(x, cold, 5) / actual(y, warm, 1), common)

    def test_reject_invalid_inputs(self):
        for q, minimum in ((-1, 18), (1, 18), (0, 0), (0, 41)):
            with self.assertRaises(c.DomainError):
                c.impurity_ratios(F(3, 5), F(2, 5), MASS, F(q), F(minimum))

    def test_disabled_checks_missing_sources_and_extra_arguments_refuse(self):
        for options, args in ((["-O"], []), ([], []), ([], ["extra"])):
            result = subprocess.run(
                [sys.executable, "-IB", "-Werror", *options, str(HERE / "acid_contrast.py"), *args],
                cwd=HERE,
                timeout=10,
                check=False,
                capture_output=True,
                text=True,
            )
            self.assertEqual(result.returncode, 2, result.stderr)
            try:
                out = json.loads(result.stdout)
            except json.JSONDecodeError as error:
                self.fail(f"Invalid refusal JSON at character {error.pos}")
            self.assertEqual(out["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            self.assertFalse(out["admitted"] or out["grants"])
            self.assertNotIn("tests", out)


def archive_checks():
    """Opt in only from a private source directory. Never print the input rows."""

    class Archive(unittest.TestCase):
        @classmethod
        def setUpClass(cls):
            s = c.study
            trial = s.trial
            cls.doc = s.document(
                s.pinned(trial.ROOT / "j.fluid.2018.12.035.json", trial.SOURCES[trial.ACIDS][0])
            )
            cls.rows = c.observations(cls.doc)
            p = s.activity_inputs(
                {"CH3": "[1]CH2", "CH2": "[1]CH2", "COOH": "[20]COOH", "HCOOH": "[20]COOH"}
            )
            cls.models = {
                k: c.Binary(k, p, min(r.temperature - c.DT for r in cls.rows.values() if r.pair == k))
                for k in {r.pair for r in cls.rows.values()}
            }
            cls.output = c.run()

        def test_archived_denominators_and_stress(self):
            self.assertEqual(self.output["interiors"], 271)
            self.assertEqual(len(self.models), 10)
            self.assertEqual(self.output["minimum_gap_K"], 1)
            self.assertEqual([k for k, m in self.models.items() if m.floor is None], [(1, 5)])
            expect = [(8, 4, 24, 19), (7, 2, 10, 7), (4, 1, 5, 2), (3, 0, 1, 0)]
            for test, totals in zip(self.output["tests"], expect, strict=True):
                pooled = test["pooled"]
                self.assertEqual(
                    tuple(
                        pooled[arm][flag]
                        for arm in ("ideal", "unifac")
                        for flag in ("assigned", "unassigned")
                    ),
                    totals,
                )
                self.assertEqual(pooled["unifac"]["warm_blocked_components"], [4])
            stress = self.output["tests"][-1]
            self.assertGreater(stress["gamma_ratio_required_above"], 1.2649)
            self.assertAlmostEqual(stress["independent_stocks_above"], 1.19155560333)
            self.assertAlmostEqual(stress["shared_c4_stock_above"], 1.22551258205)
            self.assertLess(stress["unifac_unsplit_lower"], 0)
            self.assertGreater(stress["unifac_min_log_ratio"][0], 0.02983)

        def test_stress_stock_switches_against_nominal_and_supplier_allowances(self):
            limits = self.output["stock_limits"]
            self.assertEqual(limits["x_half_width"], 0.05)
            for name, equal, stated in (("independent", 0.04087598, 7.47), ("shared_c4", 0.08518279, 13.98)):
                neutral = limits["equal_activity_coefficients"][name]
                numeric = limits["ratio_1_2649"][name]
                self.assertLess(numeric["ordering_possible_at"], 0.01)
                self.assertGreater(neutral["excluded_through"], 0.01)
                self.assertAlmostEqual(neutral["excluded_through"], equal, places=7)
                self.assertAlmostEqual(1e6 * numeric["ordering_possible_at"], stated, places=2)

        def test_each_temperature_and_fraction_box_against_direct_activities(self):
            checked = 0
            for row in self.rows.values():
                model = self.models[row.pair]
                groups, _ = c.activity.group_models(model.pair, model.counts, model.parameters)
                for radius in c.RADII:
                    _, _, bounds = model.box(row, radius)
                    for dx in (-radius, 0, radius):
                        x = float(max(0, min(1, row.x_first + dx)))
                        for dt in (-c.DT, 0, c.DT):
                            values = groups.log_gamma([x, 1 - x], float(row.temperature + dt))
                            for k, z, g in zip(row.pair, (x, 1 - x), values, strict=True):
                                low, high = bounds[k]
                                if z == 0:
                                    self.assertIsNone(low)
                                else:
                                    if low is not None:
                                        self.assertGreaterEqual(math.log(z) + g, float(low) - 1e-11)
                                    self.assertLessEqual(math.log(z) + g, float(high) + 1e-11)
                                checked += 1
            self.assertEqual(checked, 271 * 4 * 3 * 3 * 2)

        def test_stress_and_switch_against_independent_bulk_gibbs(self):
            cut = self.output["composition_threshold"]
            for dx, expected in [
                (0.05, 1),
                (cut["excluded_through"], 1),
                (cut["ordering_possible_at"], -1),
            ]:
                values = []
                for key, direction in [(c.COLD, -1), (c.WARM, 1)]:
                    r = self.rows[key]
                    model = self.models[r.pair]
                    counts = {f"C{k}": v for k, v in model.counts.items()}
                    names = list(counts)
                    g = c.activity.group_models(names, counts, model.parameters)
                    # For these specific rows C4 comes first when cold and second when warm.
                    first = float(r.x_first) - dx
                    t = float(r.temperature) - direction * 3
                    gamma = c.activity.group_support(names, 84500, t, first, g)
                    values.append(
                        math.log(first if key == c.COLD else 1 - first) + gamma[names.index("C4")]
                    )
                gap = values[0] - values[1]
                self.assertGreater(gap * expected, 0)
                if dx == 0.05:
                    self.assertAlmostEqual(
                        gap, self.output["tests"][-1]["unifac_min_log_ratio"][0], places=12
                    )

        def test_nonconvex_grid_with_two_independent_differences(self):
            m = self.models[(1, 5)]
            t = float(m.t_min)
            groups, bulk = c.activity.group_models(m.pair, m.counts, m.parameters)
            profile = bulk.at(t)

            def slope(x):
                a, b = groups.log_gamma([x, 1 - x], t)
                return math.log(x / (1 - x)) + a - b

            def energy(x):
                return profile([x, 1 - x])[0] / (c.R * t) + x * math.log(x) + (1 - x) * math.log1p(-x)

            count = 0
            for i in range(1, 1000):
                x = F(i, 1000)
                negative = m.curvature_bound(x, x, point_upper=True) < 0
                y = float(x)
                self.assertEqual(slope(y + 1e-6) < slope(y - 1e-6), negative)
                self.assertEqual(energy(y + 1e-5) + energy(y - 1e-5) < 2 * energy(y), negative)
                count += negative
            self.assertEqual(count, 97)

        def test_wrong_method_pressure_and_lost_row_fail_before_scoring(self):
            for case in ("method", "pressure", "row"):
                doc = deepcopy(self.doc)
                group = next(g for g in doc["PureOrMixtureData"] if g["nPureOrMixtureDataNumber"] == 13)
                if case == "method":
                    group["Property"][0]["ePresentation"] = "Fitted"
                elif case == "pressure":
                    group["Constraint"][0]["nConstraintValue"] = 100
                else:
                    group["NumValues"].pop()
                with self.assertRaises((AssertionError, c.DomainError)):
                    c.observations(doc)

    return Archive


if __name__ == "__main__":
    if "--archive" in sys.argv:
        sys.argv.remove("--archive")
        Archive = archive_checks()
    unittest.main()
