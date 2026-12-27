"""Analytic tests and an opt-in replay against the pinned vapor and liquid tables."""

import argparse
import itertools
import sys
import unittest
from fractions import Fraction as F
from math import log
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import naphthalene_transfer as n
from thermal_estimates import R

SOURCE = None
VAPOR_ONLY = False


def point(x, fn, fe):
    return {"x": (F(x),) * 2, n.NAP: (F(fn),) * 2, n.ETH: (F(fe),) * 2}


def differentiated(model, first, second, t, x):
    """Differentiate extensive excess G at fixed moles of the other component."""
    _, _, groups, bulk = model.build(first, second)
    calc = bulk.at(t)

    def extensive(h):
        total = 1 + h
        return total * calc([(x + h) / total, (1 - x) / total])[0] / (R * t)

    h = min(x / 50, 1.0e-5)
    slope = (extensive(-2 * h) - 8 * extensive(-h) + 8 * extensive(h) - extensive(2 * h)) / (12 * h)
    return log(x) + slope, log(x) + groups(t).log_gamma([x, 1 - x], t)[0]


class Arithmetic(unittest.TestCase):
    def test_fraction_reference_and_sign(self):
        g = n.fugacity(F(2), F(1, 2), 0, 0, 0)
        self.assertEqual(g, (0, 0))
        g = n.fugacity(F(5), F(1, 4), F(1, 10), F(1, 50))
        self.assertAlmostEqual(float(g[0]), log(4.9 * 0.23) - 0.001)
        self.assertAlmostEqual(float(g[1]), log(5.1 * 0.27) + 0.001)
        self.assertEqual(n.diff((3, 4), (1, 2)), (1, 3))

    def test_invalid_bands_and_archives_refuse(self):
        for call in (
            lambda: n.fugacity(1, 1, 1, 0),
            lambda: n.fugacity(2, F(".001"), 0, F(".001")),
            lambda: n.fugacity(2, 1, 0, 0, -1),
            lambda: n.bounded(0.5, 0),
            lambda: n.bounded(F(".5"), F(".5")),
            lambda: n.ceiling([(2, 1)]),
            lambda: n.read_vle(b""),
            lambda: n.parse_block(""),
            lambda: n.pressure_pairs([]),
        ):
            with self.assertRaises(n.DomainError) as error:
                call()
            self.assertEqual(error.exception.detail["fix"], n.FIX)
            self.assertFalse(error.exception.detail["grants"] or error.exception.detail["admitted"])

    def test_gibbs_duhem_excludes_even_when_signs_agree(self):
        a = point(".2", 0, 0)
        self.assertEqual(n.twoway(a, point(".25", "1", "-.2")), "gibbs_duhem")
        self.assertEqual(n.twoway(a, point(".25", "1", "-.35")), "gibbs_duhem")
        for y in (F(-1, 4), F(-1, 3)):
            b = point(".25", 1, y)
            self.assertEqual(n.twoway(a, b), "unresolved")
            self.assertEqual(n.twoway(b, a), "unresolved")
        self.assertEqual(n.twoway(point(".25", 1, 1), a), "order")

    def test_overlap_permits_opposite_order(self):
        a = point(".2", 0, 0)
        b = point(".25", -1, ".24")
        self.assertEqual(n.twoway(a, b), "order")
        b["x"] = (F(".15"), F(".25"))
        self.assertEqual(n.twoway(a, b), "unresolved")
        self.assertEqual(n.twoway(b, a), "unresolved")

    def test_equilibrium_ideal_gases_across_liquid_fractions(self):
        rows = []
        for i in range(1, 30):
            x = F(i, 30)
            rows.append(
                {"x": (x, x), n.NAP: n.fugacity(3, x, 0, 0, 0), n.ETH: n.fugacity(4, 1 - x, 0, 0, 0)}
            )
        for a, b in itertools.combinations(rows, 2):
            self.assertEqual(n.twoway(a, b), "unresolved")

    def test_same_reference_touching_and_nontransitive_overlap(self):
        self.assertEqual(n.gap((0, 1), (1, 2)), 0)
        self.assertEqual(n.gap((5, 9), (-1, 2)), 3)
        for choices in itertools.combinations([(a, b) for a in range(4) for b in range(a, 4)], 4):
            best = max(
                k
                for k in range(1, 5)
                for subset in itertools.combinations(choices, k)
                if max(x for x, _ in subset) <= min(y for _, y in subset)
            )
            self.assertEqual(n.ceiling(choices), best)

    def test_two_components_do_not_decouple_measured_y_in_the_input(self):
        row = n.Reading(1, F(8), F(300), F(".98"), F(".999"))
        g = n.intervals(row)
        self.assertAlmostEqual(float(g[n.NAP][0]), log(7.9945 * 0.00095) - 0.001)
        self.assertAlmostEqual(float(g[n.ETH][1]), log(8.0055 * 0.99905) + 0.001)
        self.assertEqual(g["x"], (F(".01945"), F(".02055")))
        more = n.intervals(row, True, True)
        for k, (l, r) in g.items():
            self.assertLess(more[k][0], l)
            self.assertGreater(more[k][1], r)

    def test_subdivision_preserves_all_eight_boxes(self):
        class Quadratic:
            name = "probe"

            def box(self, _first, _second, _temperature, x):
                a, b = x
                return a * (1 - b), b * (1 - a)

        lo, hi = n.refine(Quadratic(), "A", "B", (300, 300), (F(0), F(1)), 8)
        self.assertEqual(lo, 0)
        self.assertGreaterEqual(hi, F(1, 4))
        self.assertLess(hi, F(1, 2))


class SharedPressure(unittest.TestCase):
    def test_complementary_vapor_excludes_a_spurious_pressure_match(self):
        # Both component intervals overlap if each gets its own vapor reading.
        def band(i, p, x):
            return n.intervals(n.Reading(i, F(p), F(310), 1 - F(x), F(".5")))

        a, b = band(1, 10, ".4999"), band(2, "10.032", ".5001")
        self.assertEqual(n.twoway(a, b), "unresolved")
        ab, ba = n.pressure_limit(a, b), n.pressure_limit(b, a)
        self.assertGreater(n.extra_log_error(a, b, ab, ba), 0)
        self.assertEqual(n.extra_log_error(a, b, ab, ba), n.extra_log_error(b, a, ba, ab))
        self.assertEqual(n.extra_log_error(a, a, 0, 0), 0)
        self.assertEqual(n.extra_log_error(a, a, F(-1, 10000), 0), F(1, 40000))

    def test_vapor_extrema_and_ideal_liquids_share_pressures(self):
        ys = (F(".25"), F(".8"))
        for x in (F(".05"), F(".5"), F(".9")):
            values = [float(x) * log(1 - y) + float(1 - x) * log(y)
                      for y in (*ys, min(ys[1], max(ys[0], 1 - x)))]
            self.assertAlmostEqual(float(n.vapor_support(x, ys, False)), min(values))
            self.assertAlmostEqual(float(n.vapor_support(x, ys, True)), max(values))
        gas = {}
        for i in range(1, 11):
            x = F(i, 11)
            p = 3 * x + 4 * (1 - x)
            gas[i] = n.intervals(n.Reading(i, p, F(310), 1 - x, 4 * (1 - x) / p))
        limits = {(a, b): n.pressure_limit(gas[a], gas[b]) if a != b else 0 for a in gas for b in gas}
        self.assertTrue(n.consistent_pressures(tuple(gas), gas, limits))

    def test_opposite_vapor_order_cannot_hide_in_pressure_uncertainty(self):
        rows = []
        for t, size in n.SIZE.items():
            for k in range(size):
                rows.append(n.Reading(len(rows) + 1, F(1), t, F(".6") - F(k, 20), F(".51" if k else ".5")))
        intervals = [n.intervals(r, stress=True) for r in rows[:2]]
        self.assertEqual(n.twoway(*intervals), "unresolved")
        cases = n.vle(rows, [])["cases"]["stress"]
        for bath, size in n.SIZE.items():
            key = str(float(bath))
            extra = cases["coupled"]["additional_exclusions"]
            self.assertEqual(cases["coupled"]["minimum_rows_in_conflict"][key], 1)
            count = sum(len(extra[tag].get("vapor_odds", [])) for tag in extra if tag.split()[0] == key)
            self.assertEqual(count, size - 1)

    def test_pressure_cycles_against_independent_integer_assignments(self):
        # Integer difference bounds admit integer solutions by rounding down.
        ids = (1, 2, 3)
        gas = {i: {"ln_p": (-1, 1)} for i in ids}
        directed = [(1, 2), (2, 3), (3, 1)]
        for costs in itertools.product(range(-2, 3), repeat=3):
            limits = {(i, j): 0 if i == j else 2 for i in ids for j in ids}
            limits.update(zip(directed, costs, strict=True))
            feasible = any(
                all(p[j - 1] - p[i - 1] <= limits[i, j] for i, j in directed)
                for p in itertools.product(range(-1, 2), repeat=3)
            )
            self.assertEqual(n.consistent_pressures(ids, gas, limits), feasible)
            if costs == (-1, -1, -1):
                self.assertFalse(feasible)
                for pair in directed:
                    self.assertTrue(n.consistent_pressures(pair, gas, limits))


class VaporArchive(unittest.TestCase):
    def test_supported_conflicts_and_retained_denominators(self):
        result = n.audit(SOURCE, vapor_only=True)
        self.assertFalse(result["grants"] or result["admitted"])
        self.assertNotIn("design", result)
        vle = result["vle"]
        self.assertEqual((vle["rows"], vle["pairs"]), (22, 54))
        for key, case in vle["cases"].items():
            self.assertFalse(case["models"] or case["subdivided"])
            joint = case["coupled"]
            self.assertEqual(joint["minimum_rows_in_conflict"], case["minimum_rows_in_conflict"])
            new = sorted(pair for group in joint["additional_exclusions"].values()
                         for pairs in group.values() for pair in pairs)
            self.assertEqual(new, [[1, 3], [16, 18]] if key == "vapor" else [])
            self.assertEqual(new, sorted(w["pair"] for w in joint["support_witnesses"]))

    def test_directed_pressure_margins_independently(self):
        # Optimize over the two endpoints and the interior maximum in Decimal.
        from decimal import Decimal, localcontext

        def dec(r):
            return Decimal(r.numerator) / r.denominator

        def score(x, y):
            return x * (1 - y).ln() + (1 - x) * y.ln()

        gas = {r.index: n.intervals(r, extra_y=True) for r in n.read_vle(SOURCE.read_bytes())}
        with localcontext() as ctx:
            ctx.prec = 95
            for i, j in ((3, 1), (16, 18)):
                a, b = gas[i], gas[j]
                ya, yb = [list(map(dec, v["y"])) for v in (a, b)]
                required = []
                for x in map(dec, a["x"]):
                    ymax = min(ya[1], max(ya[0], 1 - x))
                    required.append(min(score(x, y) for y in yb) - score(x, ymax))
                margin = (dec(b["ln_p"][0] - a["ln_p"][1]) + min(required)) / 2 - dec(n.ERROR)
                lower = n.extra_log_error(a, b, n.pressure_limit(a, b), n.pressure_limit(b, a))
                self.assertGreater(lower, 0)
                self.assertLessEqual(dec(lower), margin)
                self.assertLess(margin - dec(lower), Decimal("1e-55"))


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.raw = SOURCE.read_bytes()
        cls.rows = n.read_vle(cls.raw)
        cls.params = n.bath.parameters()
        cls.report = n.audit(SOURCE)

    def test_phase_order_units_and_loss_of_last_row_are_detected(self):
        for bad in (
            self.raw.replace(b"Liquid", b"Vapour"),
            self.raw.replace(b"Vapour", b"Liquid"),
            self.raw.replace(b"P [kPa]", b"P [MPa]"),
            self.raw + self.raw,
        ):
            with self.assertRaises(n.DomainError):
                n.read_vle(bad)
        body = self.raw.decode().partition(n.HEAD)[2].partition("</table>")[0]
        for bad in (
            body.rsplit("<tr>", 1)[0],
            body.replace("Ethanol (1)", "Ethanol (2)"),
            body.replace('class="r"', 'class="s"', 1),
        ):
            with self.assertRaises(n.DomainError):
                n.parse_block(bad)
        self.assertFalse(self.report["admitted"] or self.report["grants"])
        self.assertEqual(len(self.rows), 22)
        with self.assertRaises(n.DomainError):
            n.pressure_pairs(self.rows[:-1])

    def test_registered_and_supplemental_denominators(self):
        data = self.report["vle"]
        self.assertEqual((data["rows"], data["pairs"]), (22, 54))
        self.assertFalse(any(data["tangent_refusals"].values()))
        for scenario in data["cases"].values():
            for m, channels in scenario["models"].items():
                for ch, results in channels.items():
                    groups = results["pairs"]
                    self.assertEqual(sum(x["pairs"] for x in groups.values()), 54)
                    self.assertEqual(groups["298.15"]["pairs"] + groups["313.15"]["pairs"], 27)
                    self.assertEqual(groups["298.15 extra"]["pairs"], 7)
                    for k, v in groups.items():
                        self.assertLessEqual(
                            v["excluded"], scenario["subdivided"][m][ch]["pairs"][k]["excluded"]
                        )
        target = data["cases"]["printed"]
        for m, expected in zip(n.MODELS, ((16, 4), (7, 3), (1, 1)), strict=True):
            groups = target["models"][m]["total"]["pairs"]
            self.assertEqual(
                (
                    groups["298.15"]["excluded"] + groups["313.15"]["excluded"],
                    groups["298.15 extra"]["excluded"],
                ),
                expected,
            )

    def test_conflict_floor_by_exhaustive_independent_subsets(self):
        for scenario in self.report["vle"]["cases"].values():
            edges = [
                pair
                for grp in scenario["stability_exclusions"].values()
                for rows in grp.values()
                for pair in rows
            ]
            for t, size in n.SIZE.items():
                ids = [r.index for r in self.rows if r.temperature == t]
                largest = max(
                    k
                    for k in range(size + 1)
                    for good in itertools.combinations(ids, k)
                    if all(a not in good or b not in good for a, b in edges)
                )
                self.assertEqual(size - largest, scenario["minimum_rows_in_conflict"][str(float(t))])

    def test_differentiate_both_vapor_components_and_all_matched_designs(self):
        checked = 0
        for name in ("original", "dortmund"):
            model = n.Model(name, self.params)
            for r in self.rows:
                for first, second, x in (
                    (n.NAP, n.ETH, 1 - r.liquid_ethanol),
                    (n.ETH, n.NAP, r.liquid_ethanol),
                ):
                    value, group = differentiated(model, first, second, float(r.temperature), float(x))
                    self.assertAlmostEqual(value, group, delta=2e-8)
                    lo, hi = model.box(first, second, (r.temperature,) * 2, (x,) * 2)
                    self.assertTrue(float(lo) - 1e-11 <= group <= float(hi) + 1e-11)
                    checked += 1
            for label, test in self.report["design"].items():
                low, high = test["log_fugacity_ratio"][name]
                for dt in (-0.02, 0.0, 0.02):
                    results = []
                    for solvent in (n.ETH, n.HEP):
                        values = []
                        for x in (0.0195, 0.020, 0.0205):
                            val, gamma = differentiated(model, n.NAP, solvent, float(label) + dt, x)
                            self.assertAlmostEqual(val, gamma, delta=2e-8)
                            checked += 1
                            values.append(val)
                        results.append(values)
                    for e, h in itertools.product(*results):
                        self.assertTrue(low <= e - h <= high)
        self.assertEqual(checked, 268)

    def test_no_extrapolated_saturation_and_common_pressure_assumption(self):
        tests = self.report["design"]
        self.assertFalse(tests["298.15"]["cold_rows"][n.ETH])
        self.assertEqual(list(map(len, tests["310"]["cold_rows"].values())), [2, 6])
        for case in tests.values():
            self.assertFalse(case["tangent_refusals"])
            self.assertGreater(min(case["margin_lower"].values()), 0)
            lo, hi = case["log_fugacity_ratio"]["ideal"]
            self.assertAlmostEqual(hi, log(205 / 195))
            self.assertAlmostEqual(lo, -hi)


def load_tests(loader, _standard, _pattern):
    tests = loader.loadTestsFromTestCase(Arithmetic)
    tests.addTests(loader.loadTestsFromTestCase(SharedPressure))
    if SOURCE:
        tests.addTests(loader.loadTestsFromTestCase(VaporArchive))
        if not VAPOR_ONLY:
            tests.addTests(loader.loadTestsFromTestCase(Archive))
    return tests


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--vle", type=Path)
    parser.add_argument("--vapor-only", action="store_true")
    args, rest = parser.parse_known_args()
    if args.vapor_only and not args.vle:
        parser.error("--vapor-only requires --vle")
    SOURCE = args.vle
    VAPOR_ONLY = args.vapor_only
    unittest.main(argv=[sys.argv[0], *rest])
