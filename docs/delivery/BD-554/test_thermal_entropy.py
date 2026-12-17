"""Analytic vapor, entropy and convexity tests. No study outcomes."""
from decimal import Decimal
from itertools import product
from math import exp, log
from pathlib import Path
from random import Random
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_vapor as study
from test_thermal_activity import run_cli
from thermal_entropy import entropy_chords, tie_heat, vapor_entropy
from thermal_estimates import DomainError, R
from thermal_surface import _entropy_slack

BATH = dict(pair=["a", "b"], T_K=310, pressure_Pa=101325)
PURE = {"a": [2000, 2000], "b": [1000, 1000]}


def band(value, error=0.):
    return [value-error, value+error]


def observation(x, first=None, second=None, dx=0., correction=(0., 0.)):
    # Manufacture a vapor from true activities at the reference bath.
    a = 2000*(x if first is None else first)*exp(-correction[0])
    b = 1000*(1-x if second is None else second)*exp(-correction[1])
    return dict(x_first=band(x, dx), y_first=band(a/(a+b)), pressure_Pa=band(a+b),
                ln_correction=dict(a=band(correction[0]), b=band(correction[1])))


def heat(x, h=0., dx=0., dh=0.):
    return dict(x_first=band(x, dx), excess_H_J_mol=band(h, dh))


def request(vapor, *readings):
    return dict(BATH, pure_pressure_Pa=PURE, vapor=vapor, calorimetry=list(readings))


def entropy(x):
    return -R*(x*log(x)+(1-x)*log(1-x))


class Activities(unittest.TestCase):
    def test_cli_exact_ideal_entropy_with_pressure_corrections(self):
        args = request([observation(.25, correction=(.07, -.09))], heat(.25, 310, dh=31))
        out = run_cli(dict(operation="vapor_entropy", inputs=args))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        row, = out["rows"]
        for g in row["mixing_G_J_mol"]:
            self.assertAlmostEqual(g, -310*entropy(.25))
        for s, delta in zip(row["mixing_S_J_mol_K"], (.9, 1.1), strict=True):
            self.assertAlmostEqual(s, entropy(.25)+delta)

    def test_unsampled_feed_between_tangents_and_chord(self):
        a, x, b = .2, .37, .6
        args = request([observation(b), observation(a)], heat(x))
        low, high = vapor_entropy(**args)["rows"][0]["mixing_S_J_mol_K"]
        self.assertAlmostEqual(low, ((b-x)*entropy(a)+(x-a)*entropy(b))/(b-a))
        self.assertAlmostEqual(high, min(-R*(x*log(v)+(1-x)*log(1-v)) for v in (a, b)))
        self.assertLess(low, entropy(x))
        self.assertGreater(high, entropy(x))

    def test_shared_tangent_coexistence_does_not_identify_one_phase(self):
        args = request([observation(x, .7, .6) for x in (.1, .9)], heat(.33))
        for g in vapor_entropy(**args)["rows"][0]["mixing_G_J_mol"]:
            self.assertAlmostEqual(g, R*310*(.33*log(.7)+.67*log(.6)))

    def test_complementary_vapor_fractions_and_shared_pressure(self):
        v = dict(observation(.5), pressure_Pa=[900, 1100], y_first=[.4, .7])
        low, high = vapor_entropy(**request([v], heat(.5)))["rows"][0]["mixing_G_J_mol"]
        scale = R*310
        self.assertAlmostEqual(low, scale*log(900*(.7*.3/2e6)**.5))
        self.assertAlmostEqual(high, scale*log(1100*(.5*.5/2e6)**.5))

    def test_consistency_checks_before_entropy(self):
        for readings, reason in [
            ([observation(.8, 1.01, .3)], "pure liquids"),
            ([observation(.1, .6, .3), observation(.7, .3, .6)], "reversed"),
            ([observation(.3, .3, .3), observation(.7, .75, .5)], "chord"),
        ]:
            with self.assertRaisesRegex(DomainError, reason):
                vapor_entropy(**request(readings, heat(.5)))

    def test_pure_reference_extrema_appear_on_opposite_gibbs_limits(self):
        args = request([observation(.4)], heat(.4))
        args["pure_pressure_Pa"] = dict(a=[1900, 2200], b=[900, 1100])
        lo, hi = vapor_entropy(**args)["rows"][0]["mixing_G_J_mol"]
        for g, a, b in ((lo, 2200, 1100), (hi, 1900, 900)):
            self.assertAlmostEqual(g, 310*R*(.4*log(800/a)+.6*log(600/b)))

    def test_corrected_pure_limit_is_applied_to_both_species(self):
        for x, a, b, correction in ((.3, .5, .98, (0., -.08)), (.7, .98, .5, (-.08, 0.))):
            obs = observation(x, a, b, correction=correction)
            args = request([obs], heat(x))
            expected = 310*R*(x*log(a)+(1-x)*log(b))
            for g in vapor_entropy(**args)["rows"][0]["mixing_G_J_mol"]:
                self.assertAlmostEqual(g, expected)
            obs["ln_correction"] = dict(a=band(0.), b=band(0.))
            with self.assertRaisesRegex(DomainError, "pure liquids"):
                vapor_entropy(**args)

    def test_composition_boxes_cover_curved_gibbs_for_both_orientations(self):
        # g/RT = x ln x + (1-x) ln(1-x) + w x(1-x), stable for w < 2.
        rng = Random(508)
        for w in (-2., 0., 1.95):
            points = [rng.uniform(.05, .95) for _ in range(12)]
            vapor = [observation(x+rng.uniform(-.02, .02), x*exp(w*(1-x)**2),
                                 (1-x)*exp(w*x*x), dx=.02) for x in points]
            xs = sorted([rng.uniform(.04, .96) for _ in range(12)])
            heats = [heat(x+rng.uniform(-.01, .01), dx=.01) for x in xs]
            out = vapor_entropy(**request(vapor, *heats))
            rev = [v | dict(x_first=[1-b, 1-a], y_first=band(1-v["y_first"][0]))
                   for v in vapor for a, b in [v["x_first"]]]
            other = request(rev, *(heat(1-sum(r["x_first"])/2, dx=.01) for r in heats))
            for x, r, z in zip(xs, out["rows"], vapor_entropy(**dict(other, pair=["b", "a"]))["rows"],
                               strict=True):
                low, high = r["mixing_G_J_mol"]
                g = 310*(R*w*x*(1-x)-entropy(x))
                self.assertLessEqual(low, g)
                self.assertGreaterEqual(high, g)
                for a, b in zip(z["mixing_G_J_mol"], (low, high), strict=True):
                    self.assertAlmostEqual(a, b)

    def test_more_uncertainty_cannot_shrink_entropy_band(self):
        v = [observation(x) for x in (.2, .6)]
        narrow = request(v, heat(.3))
        wide = request([dict(r, x_first=band(r["x_first"][0], .01),
                             y_first=band(r["y_first"][0], .02)) for r in v], heat(.3, dx=.01, dh=30))
        wide["pure_pressure_Pa"] = dict(a=[1900, 2100], b=[950, 1050])
        (a, b), (l, h) = [vapor_entropy(**args)["rows"][0]["mixing_S_J_mol_K"] for args in (narrow, wide)]
        self.assertLess(l, a)
        self.assertGreater(h, b)

    def test_missing_identity_units_and_malformed_bands(self):
        v = observation(.4)
        args = request([v], heat(.7))
        for bad in (dict(pair=["a", "a"]), dict(pure_pressure_Pa={"a": [1, 2]}), dict(pressure_Pa=True),
                    dict(T_K=0), dict(vapor=[]), dict(calorimetry=[]), dict(calorimetry=[heat(.999, dx=.01)]),
                    dict(calorimetry=[dict(heat(.4), excess_H_J_mol=[0, float("inf")])])):
            with self.assertRaises(DomainError):
                vapor_entropy(**(args | bad))
        for bad in (dict(x_first=0.), dict(y_first=[0., .4]), dict(pressure_Pa=[5, 4]),
                    dict(ln_correction={"a": [0, 0]}), dict(y_first=[.1, True]), dict(pressure_kPa=1)):
            with self.assertRaises(DomainError):
                vapor_entropy(**request([v | bad], heat(.3)))


def gas_request():
    sample = dict(x_first=band(.25), y_first=band(.4), pressure_Pa=band(50000),
                  partial_volume_cm3_mol=dict(a=band(77), b=band(105)))
    model = dict(pure_B_cm3_mol=dict(a=band(-400), b=band(-1100)), cross_B_cm3_mol=band(-350),
                 pure_volume_cm3_mol=dict(a=band(80), b=band(100)))
    return dict(BATH, vapor=[sample], calorimetry=[heat(.25)], virial=model,
                pure_pressure_Pa=dict(a=band(80000), b=band(40000)))


class PressureTransfer(unittest.TestCase):
    def test_cli_partial_derivative_of_extensive_residual_gibbs(self):
        args = gas_request()
        out = run_cli(dict(operation="vapor_entropy", inputs=args))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))

        def residual(a, b):
            return 50000e-6*(-400*a*a-700*a*b-1100*b*b)/(a+b)

        g = -310*entropy(.25)
        for k, da, db, sat, pure, liquid, partial, x in (
                ("a", 1e-5, 0, 80000, -400, 80, 77, .25), ("b", 0, 1e-5, 40000, -1100, 100, 105, .75)):
            mu = (residual(.4+da, .6+db)-residual(.4-da, .6-db))/2e-5
            target = mu-1e-6*(pure*sat+liquid*(101325-sat)-partial*(101325-50000))
            for d in out["ln_corrections"][0][k]:
                self.assertAlmostEqual(d*R*310, target, delta=1e-7)
            g += x*target
        for limit in out["rows"][0]["mixing_G_J_mol"]:
            self.assertAlmostEqual(limit, g, delta=1e-6)

    def test_volume_cancellation_and_reversed_pressure_path(self):
        args = gas_request()
        args["virial"].update(pure_B_cm3_mol=dict(a=band(0), b=band(0)), cross_B_cm3_mol=band(0))
        corrections = []
        for p in (30000, 50000, 101325):
            corrections.append(vapor_entropy(**dict(args, pressure_Pa=p))["ln_corrections"][0])
        for name, delta in (("a", -3), ("b", 5)):
            shift = corrections[2][name][0]-corrections[0][name][0]
            self.assertAlmostEqual(shift*R*310, delta*(101325-30000)*1e-6)
        args["vapor"][0]["partial_volume_cm3_mol"] = args["virial"]["pure_volume_cm3_mol"]
        for p in (30000, 101325):
            out = vapor_entropy(**dict(args, pressure_Pa=p))
            for k, target in (("a", 2.4), ("b", -1.)):
                self.assertAlmostEqual(out["ln_corrections"][0][k][0]*R*310, target)

    def test_nonzero_intervals_match_exhaustive_corners(self):
        args = gas_request()
        row, = args["vapor"]
        row.update(pressure_Pa=[48000, 52000], y_first=[.36, .42])
        row["partial_volume_cm3_mol"]["a"] = [-2, 40]
        args["pure_pressure_Pa"]["a"] = [49000, 80000]
        model = args["virial"]
        model.update(pure_B_cm3_mol=dict(a=[-500, -300], b=[-1300, -900]), cross_B_cm3_mol=[-800, -150])
        model["pure_volume_cm3_mol"]["a"] = [70, 90]
        args["pressure_Pa"] = 50500
        out = vapor_entropy(**args)
        corners = []
        for p, sat, y, a, b, c, v, w in product((48000, 52000), (49000, 80000), (.36, .42),
                                               (-500, -300), (-1300, -900), (-800, -150), (70, 90), (-2, 40)):
            mixture = y*y*a+2*y*(1-y)*c+(1-y)**2*b
            mu = 2*(y*a+(1-y)*c)-mixture
            corners.append((p*mu-sat*a+v*(sat-50500)+w*(50500-p))*1e-6/(R*310))
        lo, hi = out["ln_corrections"][0]["a"]
        self.assertAlmostEqual(lo, min(corners))
        self.assertAlmostEqual(hi, max(corners))
        reverse = dict(row, x_first=band(.75), y_first=[.58, .64])
        other = vapor_entropy(**dict(args, vapor=[reverse], pair=["b", "a"], calorimetry=[heat(.75)]))
        for k in args["pair"]:
            for a, b in zip(out["ln_corrections"][0][k], other["ln_corrections"][0][k], strict=True):
                self.assertAlmostEqual(a, b)

    def test_reject_ambiguous_virial_inputs_and_dense_gas(self):
        args = gas_request()
        row, = args["vapor"]
        for change in (dict(virial={}), dict(virial=None),
                       dict(vapor=[dict(row, ln_correction=dict(a=band(0), b=band(0)))]),
                       dict(virial=dict(args["virial"], cross_B_cm3_mol=[0, False])),
                       dict(virial=dict(args["virial"], pure_volume_cm3_mol=dict(a=band(-1), b=band(1))))):
            with self.assertRaises(DomainError):
                vapor_entropy(**(args | change))
        for change in (dict(virial=dict(args["virial"], cross_B_cm3_mol=band(-20000))),
                       dict(pure_pressure_Pa=dict(a=band(800000), b=band(40000)))):
            with self.assertRaisesRegex(DomainError, "dilute gas"):
                vapor_entropy(**(args | change))


class TieLines(unittest.TestCase):
    def test_cli_excludes_partial_boxes_and_counts_every_feed(self):
        rows = [heat(.1, 1000, dx=.02), heat(.25, 100), heat(.5, 200), heat(.75, 100)]
        args = dict(BATH, tie_x_first=[.1, .9], calorimetry=rows)
        out = run_cli(dict(operation="tie_heat", inputs=args))
        self.assertEqual((out["total"], out["included_indices"], out["status"]), (4, [1, 2, 3], "incompatible"))
        self.assertEqual(out["extra_half_width_J_mol"], 50.)
        self.assertFalse(out["admitted"] or out["grants"])
        rows[2] = heat(.5, 200, dh=100)
        self.assertEqual(tie_heat(**args)["status"], "unresolved")
        self.assertEqual(tie_heat(**dict(args, tie_x_first=[.4, .6]))["status"], "insufficient")
        with self.assertRaises(DomainError):
            tie_heat(**dict(args, tie_x_first=[.5, .5]))
        rows[0] = heat(.1, dx=.11)
        with self.assertRaises(DomainError):
            tie_heat(**args)

    def test_repeated_coordinates_and_steep_lines(self):
        rows = [heat(.5, h, dx=.01) for h in (-500, 0, 500)]
        args = dict(BATH, tie_x_first=[.1, .9], calorimetry=rows)
        self.assertEqual(tie_heat(**args)["extra_half_width_J_mol"], 0.)
        for row in rows:
            row["x_first"] = [.5, .5]
        self.assertEqual(tie_heat(**args)["extra_half_width_J_mol"], 500.)

    def test_line_of_either_sign_against_linear_program(self):
        from scipy.optimize import linprog
        rng = Random(241)
        seen = set()
        for _ in range(48):
            rows = [heat(rng.uniform(.2, .8), rng.uniform(-1, 1), dx=.09, dh=rng.uniform(.01, .65))
                    for _ in range(5)]
            # Variables are slope, intercept, a common widening and heat per feed.
            # Require each predicted heat between the line's two endpoint values.
            def fits(s, rows=rows):
                lhs, rhs = [], []
                for i, row in enumerate(rows):
                    x, y = sorted(row["x_first"], reverse=(s < 0))
                    lo, hi = row["excess_H_J_mol"]
                    unit = [float(i == j) for j in range(len(rows))]
                    negative = [-v for v in unit]
                    lhs.extend([[x, 1, 0, *negative], [-y, -1, 0, *unit],
                                [0, 0, -1, *unit], [0, 0, -1, *negative]])
                    rhs.extend([0, 0, hi, -lo])
                bounds = [(0, None) if s > 0 else (None, 0), (None, None), (0, None)]
                bounds.extend([(None, None)]*len(rows))
                result = linprog([0, 0, 1]+[0]*len(rows), A_ub=lhs, b_ub=rhs, bounds=bounds)
                self.assertTrue(result.success)
                return result.fun

            radii = (fits(1), fits(-1))
            possible = tuple(v < 1e-9 for v in radii)
            seen.add(possible)
            out = tie_heat(**BATH, tie_x_first=[.05, .95], calorimetry=rows)
            self.assertAlmostEqual(out["extra_half_width_J_mol"], min(radii))
            self.assertEqual(out["status"], "unresolved" if any(possible) else "incompatible")
        self.assertTrue({(True, False), (False, True), (False, False)} <= seen)

    def test_separate_ties_and_vapor_intersection(self):
        tie = []
        study._contacts(tie, [dict(x_first=.2), dict(x_first=.9)])
        with self.assertRaises(DomainError):
            study._contacts(tie, [dict(x_first=.05), dict(x_first=.18)])
        observed = [((Decimal(p), Decimal(5)), (Decimal(y), Decimal(".01")))
                    for p, y in [(900, ".1"), (100, ".3"), (110, ".34")]]
        for width, delta in ((1, .02), (2, 0)):
            out = study._vapor_plateau([.202, .4, .8], observed, tie, .005, width)
            self.assertEqual(out, dict(included=2, gap_Pa=0., gap_y=delta))


class Chords(unittest.TestCase):
    def test_study_rejects_unregistered_inputs_before_contact_evaluation(self):
        for key in ("response", "pure_pressure_Pa", "fractions"):
            with self.assertRaisesRegex(DomainError, "different forecast inputs"):
                study.predict({key: [0, 1]})
        with self.assertRaises(DomainError):
            study.entropies({}, [[.1, .2]], 0)

    def test_exact_feed_counts_match_independent_all_triples(self):
        rng = Random(778)
        for _ in range(24):
            readings, points = [], [(0, 0, 0)]
            for i in range(1, 12):
                h, s, x = rng.uniform(-2000, 2000), rng.uniform(-5, 5), i/12
                readings.append(dict(heat(x, h, dh=10), mixing_S_J_mol_K=band(s, .1)))
                points.append((x, h-310*s-41, h-310*s+41))
            reference = _entropy_slack(points+[(1, 0, 0)], 310)
            out = entropy_chords(**BATH, readings=readings)
            self.assertEqual(len(out["blocked_indices"]), reference["blocked_feeds"])

    def test_cli_composition_can_resolve_conflict(self):
        # At 0.2 the 0.5 anchor forces G <= -40. At 0.1, -30 is possible.
        a = dict(heat(.5, -100), mixing_S_J_mol_K=[0., 0.])
        b = dict(heat(.2, -30), mixing_S_J_mol_K=[0., 0.])
        strict = run_cli(dict(operation="entropy_chords", inputs=dict(BATH, readings=[a, b])))
        self.assertEqual(strict["blocked_indices"], [1])
        self.assertAlmostEqual(strict["largest_gap_J_mol"], 10.)
        for more in ([a, dict(b, x_first=[.1, .3])], [dict(a, x_first=[.5, .75]), b]):
            self.assertEqual(entropy_chords(**BATH, readings=more)["status"], "unresolved")
        with self.assertRaises(DomainError):
            entropy_chords(**BATH, readings=[dict(a, mixing_S_J_mol_K=[2., 1.])])

    def test_joint_score_inclusive_boundary_refusals_and_order(self):
        obs = [((Decimal(100), None), (Decimal(".4"), None))]*3
        rows = [dict(pressure_Pa=105, y_first=.37, x_first=.1),
                dict(pressure_Pa=95, y_first=.430001, x_first=.3), dict(x_first=.8, refusal="failed")]
        out = study.compare([.1, .3, .8], rows, obs)
        self.assertEqual((out["total"], out["predicted"], out["joint"]), (3, 2, 1))
        self.assertAlmostEqual(out["MAE_y"], .0300005)
        self.assertEqual(out["MAE_Pa"], 5)
        with self.assertRaises(DomainError):
            study.compare([.1, .8, .3], rows, obs)

    def test_contrast_cannot_be_repaired_by_shared_offset(self):
        out = study.residuals([(1, 2), (2, 3), (5, 6)], [(3, 4), (2, 2), (0, 1)])
        self.assertEqual((out["model_low"], out["model_high"]), (1, 1))
        self.assertEqual(out["contrast_gap_J_mol_K"], 5)
        self.assertEqual(out["largest_gap_J_mol_K"], 4)


if __name__ == "__main__":
    unittest.main()
