"""Joint mixture constraints, phase switches and pure-free pressure projections."""
from decimal import Decimal
from fractions import Fraction
from itertools import product
import json
from math import exp, log
from pathlib import Path
from random import Random
import subprocess
import sys
import unittest

from scipy.optimize import linprog

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import thermal
from pressure_transfer import fold, projection_fold
from thermal_estimates import DomainError
from test_thermal_pressure import anchor, reading

P, Q, R = 1_000_000, 3_000_000, 5_000_000


def run(operation, observations, **options):
    return thermal.estimate(dict(operation="pressure_"+operation, inputs=dict(observations=observations, **options)))


def contrast():
    return [reading("AB", .8, P, 270), reading("AB", .7, P, 245), reading("AB", .8, Q, 270),
            reading("AC", .8, Q, 297), reading("AC", .7, Q, 245), reading("AC", .8, P, 270)]


def reverse(rows):
    return [dict(row, pair=row["pair"][::-1], x_first=round(1-row["x_first"], 8)) for row in reversed(rows)]


def independent_minimum(rows, pure, ordered):
    """Enumerate last crystals. Keep explicit log factors and pure points in a linear program."""
    keys = [(r["species"], r["pressure_Pa"]) for r in pure]
    bounds = [tuple(map(log, r["temperature_K"])) for r in pure]
    bounds.extend([(None, 0)]*(2*len(rows)))
    bounds.append((0, None))
    rate = len(bounds)-1
    terms, high, branches = [], [], []

    def add(limit, *coeffs):
        row = [0.]*len(bounds)
        for i, value in coeffs:
            row[i] += value
        terms.append(row)
        high.append(limit)

    for i, row in enumerate(rows):
        a, b = row["pair"]
        x, p = row["x_first"], row["pressure_Pa"]
        lower = []
        for name, fraction in [(a, x), (b, 1-x)]:
            m = keys.index((name, p))
            v = len(keys)+2*i+int(name == b)
            add(log(row["temperature_K"][1]), (m, 1), (v, 1))
            lower.append((-log(row["temperature_K"][0]), (m, -1), (v, -1)))
            for j, other in enumerate(rows):
                if other["pair"] != [a, b]:
                    continue
                y = other["x_first"] if name == a else 1-other["x_first"]
                if fraction == y or (ordered and fraction < y):
                    distance = abs(p-other["pressure_Pa"])/1e6
                    add(0, (v, 1), (len(keys)+2*j+int(name == b), -1), (rate, -distance))
        branches.append(lower)
    n = len(high)
    candidates = []
    for choice in product(*branches):
        for args in choice:
            add(*args)
        result = linprog([0]*rate+[1], A_ub=terms, b_ub=high, bounds=bounds, method="highs")
        if result.success:
            candidates.append(result.fun)
        elif result.status != 2:
            raise AssertionError(result.message)
        terms, high = terms[:n], high[:n]
    return min(candidates, default=None)


class Joint(unittest.TestCase):
    def test_shared_pure_requires_drift_even_when_pairs_pass(self):
        pure = [anchor(k, p, 335, 35) if k == "A" else anchor(k, p, 200)
                for k, p in product("ABC", (P, Q))]
        rows = [reading(k, .4, p, 297 if k == "AB" and p == Q else 270)
                for k, p in product(("AB", "AC"), (P, Q))]
        for subset in (rows[:2], rows[2:]):
            self.assertEqual(run("panel", subset, pure=pure)["minimum_log_rate_per_MPa"], [0, 0])
        for obs in (rows, reverse(rows)):
            result = run("panel", obs, pure=pure)
            self.assertTrue(result["constant_excluded"])
            self.assertEqual(result["conflicting_rows"], [0, 1, 2, 3])
            lo, hi = result["minimum_log_rate_per_MPa"]
            exact = Decimal("1.1").ln()/4
            self.assertLessEqual(lo, exact)
            self.assertGreaterEqual(hi, exact)
            self.assertLess(hi-lo, 1.1e-12)
            self.assertEqual(result["upper_witness"]["covers_lower_bound"], ["A"]*4)

    def test_three_pressure_cycle_survives_every_two_pressure_check(self):
        pure = [anchor(k, p, 330, 30) if k == "A" else anchor(k, p, 200)
                for k, p in product("ABCD", (P, Q, R))]
        rows = [reading(pair, .5, p, 270 if j else 280)
                for pair, ps in zip(["AB", "AC", "AD"], [(P, Q), (Q, R), (R, P)], strict=True)
                for j, p in enumerate(ps)]
        for omit in (P, Q, R):
            sub = [r for r in rows if r["pressure_Pa"] != omit]
            self.assertFalse(run("panel", sub, pure=pure)["constant_excluded"])
        result = run("panel", rows, pure=pure)
        self.assertAlmostEqual(result["minimum_log_rate_per_MPa"][1], 3*log(28/27)/8, places=11)
        self.assertEqual(len(result["conflicting_rows"]), 6)

    def test_impossible_peak_is_local_and_drift_cannot_repair_it(self):
        rows = [reading("AB", x, P, t) for x, t in [(.2, 260), (.4, 280), (.7, 270)]]
        pure = [anchor(k, P, 300) for k in "AB"]
        self.assertFalse(run("panel", rows, pure=pure)["constant_excluded"])
        out = run("panel", rows, pure=pure, ordered=True)
        self.assertTrue(out["constant_excluded"])
        self.assertIsNone(out["minimum_log_rate_per_MPa"])
        self.assertIsNone(out["upper_witness"])
        self.assertEqual(out["conflicting_rows"], [0, 1, 2])
        with self.assertRaisesRegex(DomainError, "ordering fails"):
            run("contrast", rows+[reading("AC", .3, Q, 275)])

    def test_repeated_and_reversed_measurements_require_intersection(self):
        pure = [anchor(k, P, 302) for k in "AB"]
        rows = [reading("AB", .1, P, 260, 1), reading("BA", .9, P, 262, 1)]
        self.assertFalse(run("panel", rows, pure=pure)["constant_excluded"])
        rows[1]["temperature_K"] = [261.00000001, 270]
        self.assertIsNone(run("panel", rows, pure=pure)["minimum_log_rate_per_MPa"])
        self.assertTrue(run("panel", [reading("AB", .5, P, 303)], pure=pure)["constant_excluded"])

    def test_explicit_switches_with_no_pressure_drift(self):
        pure = [anchor("A", P, 300), anchor("B", P, 200), anchor("A", Q, 200), anchor("B", Q, 310)]
        rows = [reading("AB", .5, P, 290), reading("BA", .5, Q, 300)]
        out = run("panel", rows, pure=pure, ordered=True)
        self.assertEqual(out["minimum_log_rate_per_MPa"], [0, 0])
        self.assertEqual(out["upper_witness"]["covers_lower_bound"], ["A", "B"])

    def test_incomplete_grids_against_enumerated_log_programs(self):
        rng = Random(86)
        categories = set()
        for case in range(10):
            pure = [anchor(k, p, rng.randint(268, 335), 13) for k, p in product("ABC", (P, Q, R))]
            rows = [reading(k, x, p, rng.randint(248, 313), 2)
                    for k, x, p in [("AB", .4, P), ("AB", .4, Q), ("AB", .7, R), ("AC", .4, Q)]]
            if case == 9:
                rows[-1] = reading("AC", .4, Q, 355)
            for ordered in (False, True):
                expected = independent_minimum(rows, pure, ordered)
                result = run("panel", rows, pure=pure, ordered=ordered)
                interval = result["minimum_log_rate_per_MPa"]
                if result["constant_excluded"]:
                    sub = [rows[i] for i in result["conflicting_rows"]]
                    self.assertTrue(run("panel", sub, pure=pure, ordered=ordered)["constant_excluded"])
                if expected is None:
                    self.assertIsNone(interval)
                    categories.add("impossible")
                    continue
                categories.add("drift" if expected else "constant")
                for v in interval:
                    self.assertAlmostEqual(v, expected, places=10)
                witness = result["upper_witness"]
                m = {(v["species"], v["pressure_Pa"]): sum(v["temperature_K"])/2 for v in witness["pure"]}
                for anchor_ in pure:
                    key = anchor_["species"], anchor_["pressure_Pa"]
                    if key in m:
                        l, h = anchor_["temperature_K"]
                        self.assertTrue(l <= m[key] <= h)
                for row, k in zip(rows, witness["covers_lower_bound"], strict=True):
                    p = row["pressure_Pa"]
                    self.assertIn(k, row["pair"])
                    def fraction(r):
                        return r["x_first"] if k == r["pair"][0] else 1-r["x_first"]
                    cap = 1
                    for other in rows:
                        if other["pair"] != row["pair"]:
                            continue
                        if fraction(other) == fraction(row) or (ordered and fraction(other) > fraction(row)):
                            q = other["pressure_Pa"]
                            cap = min(cap, other["temperature_K"][1]/m[k, q]*exp(interval[1]*abs(p-q)/1e6))
                    self.assertGreaterEqual(cap*m[k, p]+1e-9, row["temperature_K"][0])
        self.assertEqual(categories, {"impossible", "constant", "drift"})

    def test_six_rows_cancel_the_pure_curve_and_identify_width(self):
        rows = contrast()
        expected = 270*27/(3*270+297)
        for obs in (rows, reverse(rows)):
            result = run("contrast", obs)
            strongest = result["strongest"]
            self.assertEqual(strongest["species"], "A")
            self.assertEqual(result["conflicts"], 1)
            self.assertAlmostEqual(strongest["minimum_log_rate_per_MPa_lower"], log(1.1)/4)
            self.assertAlmostEqual(result["extra_half_width_K_lower"], expected)
            for i in range(6):
                self.assertEqual(run("contrast", obs[:i]+obs[i+1:])["conflicts"], 0)
        for width, expected_count in [(6, 1), (7, 0)]:
            widened = [dict(r, temperature_K=[r["temperature_K"][0]-width, r["temperature_K"][1]+width])
                       for r in rows]
            self.assertEqual(run("contrast", widened)["conflicts"], expected_count)
        rows[1]["temperature_K"] = [268, 268]
        self.assertEqual(run("contrast", rows)["extra_half_width_K_lower"], 1)

    def test_client_refusals(self):
        rows = [reading("AB", .2, P, 260), reading("AB", .2, Q, 270)]
        pure = [anchor(k, p, 330) for k, p in product("AB", (P, Q))]
        for opts in [dict(pure=pure, ordered=1), dict(pure=pure[1:]), dict(pure=pure+pure), dict(pure=None)]:
            with self.assertRaises(DomainError):
                run("panel", rows, **opts)
        with self.assertRaises(DomainError):
            run("contrast", rows[:1])


class Projection(unittest.TestCase):
    @staticmethod
    def training():
        # A and B are separately forced by colder blends richer in C and D.
        return [reading("AB", .4, P, 270)] + [
            reading(pair, x, p, value) for pair, p, t in
            [("AC", P, 300), ("AC", Q, 315), ("BD", P, 300), ("BD", Q, 330)]
            for x, value in [(.8, t), (.5, t-20)]]

    target = dict(pair=["B", "A"], x_first=.6, pressure_Pa=Q)

    def test_competition_and_reversed_pair(self):
        for rows in [self.training(), reverse(self.training())]:
            answer = run("projection", rows, target=self.target)
            self.assertEqual(answer["temperature_K"], [283.5, 297])
            self.assertEqual(answer["pure_readings"], 0)
            self.assertEqual(answer["colour"], "Estimated")
            self.assertFalse(answer["admitted"])
            self.assertEqual(answer["grants"], [])

    def test_link_two_paths_without_a_direct_comparison(self):
        rows = self.training()
        bridge = [r for r in rows if r["pressure_Pa"] == Q]
        rows.extend(dict(r, pressure_Pa=p, pair=[r["pair"][0], "E"]) for r, p in product(bridge, [Q, R]))
        # Loose pure bounds alone allow both wider and narrower ratios.
        # The P-Q and Q-R mixture comparisons pin the P-R endpoints.
        pure = [anchor(k, p, 360, 60) for k, p in product("AB", (P, R))]
        for anchors in (pure, None):
            result = run("projection", rows, target=dict(self.target, pressure_Pa=R), pure=anchors)
            self.assertEqual(result["temperature_K"], [283.5, 297])

    def test_missing_ratios_then_partial_measurements(self):
        rows = self.training()[:5]
        with self.assertRaises(DomainError) as caught:
            run("projection", rows, target=self.target)
        self.assertEqual(caught.exception.detail["uncapped_species"], ["B"])
        self.assertTrue(caught.exception.detail["missing_lower"])
        with self.assertRaisesRegex(DomainError, "insufficient pressure ratio support") as capped:
            run("projection", rows, target=self.target, pure=[anchor("B", Q, 330)])
        self.assertTrue(capped.exception.detail["missing_lower"])
        self.assertEqual(capped.exception.detail["uncapped_species"], [])
        out = run("projection", rows, target=self.target, pure=[anchor("B", Q, 330), anchor("B", P, 300)])
        self.assertEqual(out["pure_readings"], 2)
        self.assertEqual(out["temperature_K"], [283.5, 297])
        # Force A at the reference. B now needs only an upper limit.
        rows.append(reading("AB", .3, P, 245))
        out = run("projection", rows, target=self.target, pure=[anchor("B", Q, 301)])
        self.assertEqual(out["temperature_K"], [283.5, 301])

    def test_outward_endpoints_with_uncertain_anchors(self):
        rows = self.training()[:5]
        pure = [anchor("B", P, 310, 1), anchor("B", Q, 325, 2)]
        lo, hi = run("projection", rows, target=self.target, pure=pure)["temperature_K"]
        self.assertLessEqual(lo, Decimal(270*323)/311)
        self.assertGreaterEqual(hi, Decimal(270*327)/309)
        self.assertAlmostEqual(lo, 270*323/311)
        self.assertAlmostEqual(hi, 270*327/309)

    def test_contradiction_precedes_projection(self):
        with self.assertRaisesRegex(DomainError, "inconsistent constant"):
            run("projection", contrast(), target=dict(pair=["A", "B"], x_first=.7, pressure_Pa=Q))
        # At Q, A is forced at 315 K. A pure ceiling of 314 K is impossible.
        with self.assertRaisesRegex(DomainError, "inconsistent constant"):
            run("projection", self.training(), target=self.target, pure=[anchor("A", Q, 314)])
        for invalid in [[anchor("A", R, 330)], [anchor("C", P, 330)], []]:
            with self.assertRaises(DomainError):
                run("projection", self.training(), target=self.target, pure=invalid)

    def test_mask_precedes_inconsistent_training_and_anchor_selection(self):
        with self.assertRaisesRegex(DomainError, "invalid pressure target"):
            projection_fold([reading("AB", .4, 100_000, t) for t in (300, 301)],
                            {0: dict(self.target, temperature_K=[299, 300])}, [])
        # When no pure temperature is needed, its value and multiplicity are immaterial.
        plain = projection_fold(self.training(), {0: self.target}, [])
        self.assertEqual(plain[0]["status"], "unassisted")
        repeated = [anchor("A", Q, t) for t in (350, 351)]
        self.assertEqual(projection_fold(self.training(), {0: self.target}, repeated), plain)

    def test_reference_pressure_can_itself_be_missing(self):
        p, q = 100_000, 20_000_000
        rows = [reading("AB", .3, q, 245),
                reading("AC", .8, p, 300), reading("AC", .5, p, 290),
                reading("AC", .8, q, 315), reading("AC", .5, q, 305)]
        pure = [anchor("A", p, 340), anchor("A", q, 357),
                anchor("B", p, 300), anchor("B", q, 315)]
        target = dict(pair=["A", "B"], x_first=.3, pressure_Pa=p)
        answer = projection_fold(rows, {0: target}, pure)[0]
        self.assertEqual(answer["anchors"], (("B", p), ("B", q)))
        lo, hi = answer["span"]
        self.assertLessEqual(Fraction(lo), Fraction(700, 3))
        self.assertGreaterEqual(Fraction(hi), Fraction(700, 3))
        self.assertEqual(projection_fold(rows, {0: target}, pure[:2])[0]["status"], "unsupported")

    def test_masks_entire_pair_and_selects_by_support(self):
        rows = [reading("AB", .4, 100_000, 270), reading("AB", .3, 100_000, 245),
                reading("AC", .8, 100_000, 300), reading("AC", .5, 100_000, 290),
                reading("AC", .8, 40_000_000, 315), reading("AC", .5, 40_000_000, 305),
                reading("AB", .4, 40_000_000, 275), reading("AB", .3, 40_000_000, 285)]
        pure = [anchor(k, p, v) for k, v in [("A", 340), ("B", 300)]
                for p in (100_000, 20_000_000, 40_000_000)]
        # Both reference pressures are available. The earliest one suffices.
        rows += [reading("AC", .5, 20_000_000, 291)]
        pure[2] = anchor("A", 40_000_000, 357)
        train, targets = fold(rows, ("A", "B"))
        self.assertEqual(set(targets), {6, 7})
        changed = [dict(r, temperature_K=[0, 0], label="B") if i in targets else r for i, r in enumerate(rows)]
        self.assertEqual(fold(changed, ("A", "B")), (train, targets))
        results = projection_fold(train, targets, pure)
        self.assertEqual(results[6]["single_at_target"], ["B"])
        self.assertEqual(results[6]["anchors"], (("B", 40_000_000),))
        self.assertEqual(results[7]["anchors"], (("B", 100_000), ("B", 40_000_000)))
        self.assertEqual(results, projection_fold(train, targets, list(reversed(pure))))
        no_anchors = projection_fold(train, targets, [])
        self.assertEqual([r["status"] for r in no_anchors.values()], ["unsupported", "unsupported"])
        only_b = projection_fold(train, targets, [item for item in pure if item["species"] == "B"])
        self.assertEqual(results[6]["anchors"], only_b[6]["anchors"])
        # With no 20 MPa blends, even repeated pure bands there are ineligible.
        sparse = [row for row in train if row["pressure_Pa"] != 20_000_000]
        self.assertEqual(results, projection_fold(sparse, targets, pure+[anchor("B", 20_000_000, 299)]))
        with self.assertRaisesRegex(DomainError, "repeated pure"):
            projection_fold(train, targets, [*pure, anchor("A", 40_000_000, 305)])
        pure[2] = anchor("A", 40_000_000, 305)
        with self.assertRaisesRegex(DomainError, "inconsistent constant"):
            projection_fold(train, targets, pure)

    def test_cli_accepts_all_three_requests_and_refuses_leaks(self):
        def call(operation, rows, code=0, **kwargs):
            data = dict(operation=operation, inputs=dict(observations=rows, **kwargs))
            proc = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"thermal.py"), "-"],
                                  text=True, input=json.dumps(data), capture_output=True, timeout=20)
            self.assertEqual(proc.returncode, code, proc.stdout+proc.stderr)
            answer = json.loads(proc.stdout)
            self.assertFalse(answer["admitted"])
            self.assertEqual(answer["grants"], [])
            if code:
                self.assertEqual(answer["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
                self.assertTrue(answer["fix"])
            return answer

        rows = self.training()
        self.assertEqual(call("pressure_projection", rows, target=self.target)["temperature_K"], [283.5, 297])
        for invalid in [dict(self.target, pressure_Pa=P), dict(self.target, pressure_Pa=R),
                        dict(self.target, x_first=.60001), dict(self.target, temperature_K=[270, 280])]:
            call("pressure_projection", rows, 2, target=invalid)
        self.assertEqual(call("pressure_contrast", contrast())["strongest"]["at_lower_pressure"], [0, 1, 2])
        pure = [anchor(k, p, 350) for k, p in product("ABC", (P, Q))]
        self.assertTrue(call("pressure_panel", contrast(), pure=pure, ordered=True)["constant_excluded"])


if __name__ == "__main__":
    unittest.main()
