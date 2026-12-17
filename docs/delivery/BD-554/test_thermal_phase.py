"""Independent geometry and heat checks for the binary vapor diagnostics."""
from decimal import Decimal
from fractions import Fraction
from itertools import combinations, product
from math import exp, log
from pathlib import Path
from random import Random
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_phase as study
from test_thermal_activity import run_cli
from test_thermal_surface import A, B, C
from thermal_entropy import tie_vapor, vapor_reference_ceiling
from thermal_estimates import DomainError, R
from thermal_response import surface_response, tie_drift
from thermal_surface import AREA, Surface, surface_equilibrium

TIE = dict(pair=["A", "B"], T_K=300, tie_x_first=[.2, .8])
DRIFT = dict(pair=["A", "B"], T_K=[300, 301], pure_pressure_Pa=dict(A=[3000, 3000], B=[2000, 2000]),
             log_correction_span=0, y_first=[[.1, .2], [.8, .9]])
SLOPE = "minimum_peak_abs_heat_slope_J_mol"
WIDTH = "upper_bound_on_minimum_width"


def box(x, p=(900, 1000), y=(.3, .4)):
    return dict(x_first=list(x), pressure_Pa=list(p), y_first=list(y))


def complement(band):
    return [1-band[1], 1-band[0]]


def max_overlap(rows):
    """Brute force all corners of the rectangle arrangement, including edges."""
    pressures = {p for r in rows for p in r["pressure_Pa"]}
    fractions = {y for r in rows for y in r["y_first"]}
    return max((sum(r["pressure_Pa"][0] <= p <= r["pressure_Pa"][1]
                    and r["y_first"][0] <= y <= r["y_first"][1] for r in rows)
                for p, y in product(pressures, fractions)), default=0)


class VaporIntervals(unittest.TestCase):
    def test_cli_conflict_witnesses_and_extra_width(self):
        rows = [box([.25, .26]), box([.4, .4], [950, 1250], [.5, .6]),
                box([.6, .65], [1200, 1300], [.35, .45])]
        out = run_cli(dict(operation="tie_vapor", inputs=dict(TIE, vapor=rows, anchor=.5)))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertEqual(out["interior_rows"], [0, 1, 2])
        self.assertTrue(out["layer"]["excluded"])
        bulk = out["bulk"]
        self.assertTrue(bulk["excluded"])
        self.assertEqual(bulk["minimum_incompatible_rows"], 2)
        self.assertEqual(bulk["pressure_Pa"], dict(extra_half_width=100, witness=[2, 0]))
        self.assertEqual(bulk["y_first"]["witness"], [1, 0])
        self.assertAlmostEqual(bulk["y_first"]["extra_half_width"], .05)
        self.assertEqual(bulk["interval"], [.4, 1])
        self.assertEqual(out["layer"]["interval"], [.4, .65])

    def test_strict_liquid_interior_but_closed_vapor_boxes(self):
        rows = [box([.2, .3], [1, 1]), box([.7, .8], [2, 2]), box([.4, .45]),
                box([.45, .65], [1000, 1100], [.4, .5])]
        out = tie_vapor(**TIE, vapor=rows)
        self.assertEqual(out["interior_rows"], [2, 3])
        self.assertTrue(out["layer"]["excluded"])
        self.assertFalse(out["bulk"]["excluded"])
        self.assertEqual(out["bulk"]["minimum_incompatible_rows"], 0)
        self.assertEqual(out["bulk"]["y_first"]["witness"], [])
        self.assertEqual(tie_vapor(**TIE, vapor=rows[:2])["interior_rows"], [])

    def test_exact_replicates_block_anchor_and_each_observable_can_decide(self):
        for other in (box([.5, .5], y=[.41, .5]), box([.5, .5], p=[1001, 1100])):
            rows = [box([.5, .5]), other]
            anchored = tie_vapor(**TIE, vapor=rows, anchor=.5)
            free = tie_vapor(**TIE, vapor=rows)
            for k in ("bulk", "layer"):
                self.assertIsNone(anchored[k]["interval"])
                self.assertEqual(anchored[k]["max_width"], 0)
                self.assertEqual(free[k]["max_width"], .5)

    def test_exhaustive_ties_and_minimum_omissions(self):
        rng = Random(8117)
        grid = [i/8 for i in range(9)]
        for _ in range(80):
            rows = [box(sorted(rng.choices(grid, k=2)), sorted(rng.choices(range(1, 6), k=2)),
                        sorted(rng.choices(grid, k=2))) for _ in range(rng.randint(1, 8))]
            anchor = rng.choice([None, .25, .5, .75])
            out = tie_vapor(**TIE, vapor=rows, anchor=anchor)
            widest = dict(layer=0., bulk=0.)
            for a, b in combinations(grid, 2):
                if anchor is not None and not a < anchor < b:
                    continue
                inside = [r for r in rows if a < r["x_first"][0] and r["x_first"][1] < b]
                if not inside:
                    widest["layer"] = max(widest["layer"], b-a)
                if max_overlap(inside) == len(inside):
                    widest["bulk"] = max(widest["bulk"], b-a)
            for key, width in widest.items():
                self.assertEqual(out[key]["max_width"], width)
                if width:
                    interval = out[key]["interval"]
                    self.assertEqual(interval[1]-interval[0], width)
                    self.assertFalse(tie_vapor(**dict(TIE, tie_x_first=interval), vapor=rows)[key]["excluded"])
            interior = [rows[i] for i in out["interior_rows"]]
            self.assertEqual(out["bulk"]["minimum_incompatible_rows"], len(interior)-max_overlap(interior))

    def test_reversing_both_axes_and_order_preserves_decision(self):
        rows = [box([.23, .25]), box([.4, .5], y=[.61, .63]), box([.65, .68], p=[1020, 1200])]
        rev = [box(complement(r["x_first"]), r["pressure_Pa"], complement(r["y_first"])) for r in rows[::-1]]
        left = tie_vapor(**TIE, vapor=rows, anchor=.43)
        right = tie_vapor(**dict(TIE, pair=["B", "A"]), vapor=rev, anchor=.57)
        for key in ("layer", "bulk"):
            self.assertAlmostEqual(left[key]["max_width"], right[key]["max_width"])
            self.assertEqual(left[key]["excluded"], right[key]["excluded"])
        for key in ("pressure_Pa", "y_first"):
            self.assertAlmostEqual(left["bulk"][key]["extra_half_width"], right["bulk"][key]["extra_half_width"])

    def test_malformed_vapor_intervals_refuse(self):
        row = box([.25, .25])
        for patch in (dict(anchor=0), dict(anchor=True), dict(tie_x_first=[.5, .5]), dict(vapor=[]),
                      dict(T_K=float("inf")), dict(pair=["A", "A"]), dict(vapor=[row]*257),
                      *(dict(vapor=[dict(row, **bad)]) for bad in
                        (dict(pressure_kPa=[1, 2]), dict(x_first=[-.1, .1]), dict(pressure_Pa=[0, 10]),
                         dict(y_first=[1., .2]), dict(x_first=[0, float("nan")])))):
            with self.subTest(patch=patch), self.assertRaises(DomainError) as err:
                tie_vapor(**(dict(TIE, vapor=[row]) | patch))
            self.assertFalse(err.exception.detail["admitted"])
            self.assertTrue(err.exception.detail["fix"])


def vertices(rows):
    """Independent polygon intersections in the two multipliers, for strictly interior y bands."""
    planes = []
    for r in rows:
        p = Fraction(str(r["predicted_pressure_Pa"]))
        a = p*Fraction(str(r["predicted_y_first"]))
        b = p-a
        l, h = (Fraction(str(v)) for v in r["y_first"])
        low, high = (Fraction(str(v)) for v in r["pressure_Pa"])
        planes.append([(a, b, high), (-a, -b, -low), (a*(l-1), b*l, 0), (a*(1-h), -b*h, 0)])
    best = 0
    for (a, b, c), (e, f, g) in combinations((line for region in planes for line in region), 2):
        det = a*f-b*e
        if not det:
            continue
        u, v = (c*f-b*g)/det, (a*g-c*e)/det
        if u > 0 and v > 0:
            count = sum(all(i*u+j*v <= k for i, j, k in region) for region in planes)
            best = max(best, count)
    return best


def ceiling(rows):
    return vapor_reference_ceiling(["A", "B"], 300, rows)["maximum_joint_hits"]


class ReferenceCeiling(unittest.TestCase):
    def test_two_common_scales_touch_a_single_joint_corner(self):
        # The first two require u=2 and v=1. The third requires u=v.
        first = dict(predicted_pressure_Pa=6, predicted_y_first=.5, pressure_Pa=[9, 9], y_first=[.6, .7])
        second = dict(first, predicted_pressure_Pa=4, predicted_y_first=.25, pressure_Pa=[5, 5], y_first=[.4, .4])
        third = dict(first, pressure_Pa=[1, 20], y_first=[.5, .5])
        out = run_cli(dict(operation="vapor_reference_ceiling",
                           inputs=dict(pair=["A", "B"], T_K=300, vapor=[first, second, third])))
        self.assertEqual((out["maximum_joint_hits"], out["minimum_misses"]), (2, 1))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertEqual(ceiling([first, second]), 2)
        self.assertEqual(ceiling([first, dict(second, pressure_Pa=[5.000001, 6])]), 1)

    def test_zero_multiplier_cannot_rescue_two_rows(self):
        first = dict(predicted_pressure_Pa=1, predicted_y_first=.5, pressure_Pa=[1, 1], y_first=[0, 1])
        second = dict(first, predicted_pressure_Pa=2, predicted_y_first=.75)
        self.assertEqual(ceiling([first, second]), 1)
        self.assertEqual(ceiling([dict(first, y_first=[v, v]) for v in (0, 1)]), 0)

    def test_against_exact_polygon_vertices_and_component_reversal(self):
        rng = Random(3089)
        for _ in range(32):
            data = [dict(predicted_pressure_Pa=rng.randint(1, 9), predicted_y_first=rng.randint(1, 7)/8,
                         pressure_Pa=sorted(rng.choices(range(1, 11), k=2)),
                         y_first=sorted(rng.choices([i/8 for i in range(1, 8)], k=2))) for _ in range(6)]
            reverse = [dict(r, predicted_y_first=1-r["predicted_y_first"], y_first=complement(r["y_first"]))
                       for r in data[::-1]]
            self.assertEqual(ceiling(data), vertices(data))
            self.assertEqual(ceiling(data), ceiling(reverse))

    def test_invalid_pressure_and_endpoints_refuse(self):
        row = dict(predicted_pressure_Pa=5, predicted_y_first=.25, pressure_Pa=[5, 6], y_first=[.3, .4])
        for change in (dict(predicted_y_first=0), dict(predicted_pressure_Pa=False),
                       dict(pressure_Pa=[1, 0]), dict(y_first=[.2, 1.1]), dict(pressure_kPa=[1, 2])):
            with self.assertRaises(DomainError):
                ceiling([row | change])


class ThermalDrift(unittest.TestCase):
    def test_cli_constant_enthalpy_saturates_inverse_temperature_bound(self):
        # A linear slope in 1/T is the exact extremizer of the bound.
        slope = 19991
        odds = 1.5*exp((1/300-1/301)*slope/R)
        args = dict(DRIFT, y_first=[[.5, .6], [odds/(1+odds), .8]])
        out = run_cli(dict(operation="tie_drift", inputs=args))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertIsNone(out["surface"])
        self.assertAlmostEqual(out[SLOPE], slope, delta=1e-7)
        reverse = tie_drift(**dict(args, pair=["B", "A"], y_first=list(map(complement, args["y_first"]))))
        self.assertAlmostEqual(reverse[SLOPE], slope, delta=1e-7)

    def test_pressure_and_vapor_ratio_allowances_and_zero_gap(self):
        out = tie_drift(**dict(DRIFT, pure_pressure_Pa=dict(A=[1, 2], B=[5, 10]), log_correction_span=log(2)))
        self.assertAlmostEqual(out[SLOPE], log(2)*R*300*301)
        for patch in (dict(log_correction_span=3), dict(y_first=[[.1, .5], [.5, .9]])):
            out = tie_drift(**dict(DRIFT, profiles=dict(A=A, B=B), **patch))
            self.assertEqual(out[SLOPE], 0.)
            self.assertEqual(out["surface"][WIDTH], 1.)

    def test_site_envelopes_and_unequal_surface_bound(self):
        profiles = dict(A=B, B=C)
        model = Surface(DRIFT["pair"], profiles)
        for (i, j), w in model.np.ndenumerate(model.energy):
            self.assertLessEqual(model.site_floor[i]+model.site_floor[j], 2*w+1e-10)
            self.assertGreaterEqual(model.site_ceiling[i]+model.site_ceiling[j], 2*w-1e-10)
        out = tie_drift(**DRIFT, profiles=profiles)
        spans = [sum(a*(hi-lo) for a, lo, hi in zip(areas, model.site_floor, model.site_ceiling, strict=True))
                 /(2*AREA) for areas in model.areas]
        self.assertAlmostEqual(out["surface"][WIDTH], max(spans)/(out[SLOPE]-min(spans)))
        zero = tie_drift(**DRIFT, profiles=dict(A=A, B=A))
        self.assertEqual(zero["surface"][WIDTH], 0.)

    def test_moving_common_tangent_matches_finite_difference(self):
        args = dict(pair=["A", "B"], profiles=dict(A=dict(A, volume_A3=100), B=B),
                    x_first=.4, T_K=298, pressure_Pa=100000)
        a, b = surface_response(**args)["liquids"]
        slope = (b["excess_H_J_mol"]-a["excess_H_J_mol"])/(b["x_first"]-a["x_first"])
        ts = [297.99, 298.01]
        points = [surface_equilibrium(**dict(args, T_K=t), pure_pressure_Pa=dict(A=3000, B=2000)) for t in ts]
        self.assertNotEqual(points[0]["liquids"][0]["x_first"], points[1]["liquids"][0]["x_first"])
        ys = [[r["y_first"]]*2 for r in points]
        out = tie_drift(**dict(DRIFT, T_K=ts, y_first=ys, profiles=args["profiles"]))
        self.assertGreater(abs(slope), 1)
        self.assertAlmostEqual(out[SLOPE], abs(slope), delta=.001)

    def test_missing_branch_information_refuses(self):
        for patch in (dict(T_K=[301, 300]), dict(T_K=[300, 300]), dict(y_first=[[.1, .2]]),
                      dict(pure_pressure_Pa={"A": [1, 2]}), dict(log_correction_span=-.1),
                      dict(y_first=[[0, .1], [.5, 1]]), dict(pure_pressure_Pa=dict(A=[0, 2], B=[1, 2])),
                      dict(T_K=[100, 101], profiles=dict(A=A, B=B)), dict(log_correction_span=float("nan"))):
            with self.subTest(patch=patch), self.assertRaises(DomainError):
                tie_drift(**dict(DRIFT, **patch))


class MaskedComparison(unittest.TestCase):
    def test_only_liquid_coordinates_can_affect_projection(self):
        xs = [i/17 for i in range(18)]
        rows = [[None, str(x), None, None] + ([None] if 0 < x < 1 else []) for x in xs]
        self.assertEqual(study.fractions(rows), xs[1:-1])
        for bad in (rows[:-1], rows[::-1], rows[:3]+rows[2:3]+rows[4:], rows[:-2]+[rows[1][:3], rows[-1]]):
            with self.assertRaises(DomainError):
                study.fractions(bad)
        with self.assertRaises(DomainError):
            study.predict(dict(fractions=xs))

    def test_pressure_units_and_decimal_interval_edges(self):
        measured = [((Decimal("20450"), Decimal(20)), (Decimal(".29"), Decimal(".002")))]
        row, = study.bands([.23], measured, Decimal(".01"), 5)
        self.assertEqual(row, box([.22, .24], [20350, 20550], [.28, .30]))

    def test_no_promotion_on_partial_coverage_or_a_tied_control(self):
        results = {k: dict(predicted=16, total=16, joint=13, MAE_Pa=10, MAE_y=.02) for k in study.ARMS}
        results["surface"].update(MAE_Pa=9, MAE_y=.019)
        self.assertTrue(study.passes(results))
        for k, change in (("surface", dict(joint=12)), ("surface", dict(MAE_Pa=10)),
                          ("original", dict(MAE_y=.019)), ("dortmund", dict(predicted=15))):
            self.assertFalse(study.passes(results | {k: results[k] | change}))


if __name__ == "__main__":
    unittest.main()
