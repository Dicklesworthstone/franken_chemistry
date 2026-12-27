"""Controls for derivative-free pressure windows and inverse reading constraints."""
import sys
import unittest
from copy import deepcopy
from decimal import Decimal
from fractions import Fraction
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from solvent_coordinates import (
    PRESSURES,
    TEMPS,
    match_series,
    reference_possible,
    tables,
)
from solvent_recheck import recheck
from test_thermal_activity import run_cli
from thermal_estimates import DomainError, mw
from thermal_recheck import calorimetry_envelope, calorimetry_recheck, single_exceptions


def panel(*densities, temps=(290, 300, 310)):
    profiles = []
    for x in (.25, .5, .75):
        rows = []
        for i, (edge, middle) in enumerate(densities, 1):
            values = middle if x == .5 else [edge]*len(temps)
            rows.append({"pressure_Pa": i*1000000,
                         "density_kg_m3": [v if isinstance(v, list) else [v, v] for v in values]})
        profiles.append({"x_first": x, "isobars": rows})
    return {"pair": ["A", "B"], "molar_mass_g_mol": {"A": 100, "B": 100},
            "T_K": list(temps), "profiles": profiles}


class CoordinateTests(unittest.TestCase):
    def test_source_match_is_unique_for_the_whole_series(self):
        keys = list(product(TEMPS, PRESSURES))
        source = {(.4, t, p): (i, .7) for i, (t, p) in enumerate(keys)}
        thesis = {(.41, t, p): i for i, (t, p) in enumerate(keys)}
        self.assertEqual(match_series(source, thesis), {.4: .41})
        thesis.update({(.42, t, p): i for i, (t, p) in enumerate(keys)})
        with self.assertRaisesRegex(DomainError, "unique"):
            match_series(source, thesis)
        for x in (.41, .42):
            thesis[x, *keys[-1]] += 1
        with self.assertRaisesRegex(DomainError, "unique"):
            match_series(source, thesis)
        with self.assertRaisesRegex(DomainError, "dissertation"):
            tables(b"changed")

    def test_pure_reference_cancels_even_with_nonzero_excess(self):
        # Density 1000 makes volume affine for these two molar masses.
        row = {x: (1000, 2*x-1) for x in map(Decimal, (".2", ".5", ".7", ".8"))}
        self.assertTrue(reference_possible(row))
        row[Decimal(".5")] = (1000, Decimal(".5"))
        self.assertFalse(reference_possible(row))


class WindowTests(unittest.TestCase):
    def test_common_calibration_cannot_move_opposite_corners_independently(self):
        grid = panel((1000, [[999.95, 1000.05], [1000.95, 1001.05], [999.95, 1000.05]]))
        out = calorimetry_recheck(**grid, shared_offset_kg_m3=2)["absolute_isobars"]
        row, = out["resolved"]
        self.assertEqual(row, out["strongest"])
        left, right = row["interval_J_mol_K_MPa"]
        self.assertLess(right, 0)
        for u, errors in product(range(-2, 3), product((-.05, .05), repeat=3)):
            a, b, c = [100000/(v+e+u) for v, e in zip([1000, 1001, 1000], errors, strict=True)]
            self.assertLessEqual(left, 3*(2*b-a-c))
            self.assertGreaterEqual(right, 3*(2*b-a-c))

    def test_unequal_window_integrates_a_cubic_not_its_center(self):
        # V=100+0.0001*(T-300)^3. At 300 V'' vanishes, while the
        # unit-area triangular kernel has mean T-300 = 10/3 K.
        grid = panel((1000, [100000/v for v in (99.9, 100, 100.8)]), temps=(290, 300, 320))
        out = calorimetry_recheck(**grid)
        self.assertEqual(out["observable"], "local_slope")
        self.assertEqual(out["joint_zero"], "excluded")
        self.assertIsNone(out["projections"])
        self.assertEqual(out["absolute_isobars"]["excludes_zero"], 1)
        for value in out["absolute_isobars"]["strongest"]["interval_J_mol_K_MPa"]:
            self.assertAlmostEqual(value, -.6)

    def test_absolute_sign_is_independent_of_the_affine_null(self):
        grid = panel((1000, [1000, 1250, 1000]))
        grid["molar_mass_g_mol"] = {"A": 60, "B": 100}
        for profile in grid["profiles"]:
            profile["isobars"][0]["density_kg_m3"][1] = [1250, 1250]
        out = calorimetry_recheck(**grid)
        self.assertEqual(out["joint_zero"], "compatible")
        self.assertEqual(out["absolute_isobars"]["excludes_zero"], 3)
        best = out["absolute_isobars"]["strongest"]
        self.assertEqual((best["x_first"], best["interval_J_mol_K_MPa"]), (.25, [-108, -108]))

    def test_extrema_against_all_density_corners_in_si(self):
        bands = [[998, 1001], [1100, 1105], [1210, 1213]]
        grid = panel((1000, bands), temps=(270, 290, 320))
        values = []
        for corner in product(*bands):
            a, b, c = (Fraction(1, 10*rho) for rho in corner)
            values.append(290*10**6*2*((b-a)/20-(c-b)/30)/50)
        out = calorimetry_recheck(**grid)["absolute_isobars"]
        lo, hi = out["strongest"]["interval_J_mol_K_MPa"]
        self.assertLessEqual(lo, min(values))
        self.assertGreaterEqual(hi, max(values))
        self.assertAlmostEqual(lo, float(min(values)))
        self.assertAlmostEqual(hi, float(max(values)))


class PressureEnvelopeTests(unittest.TestCase):
    def test_one_stock_assay_can_change_the_sign(self):
        fixed = (1000, [1000, 1250, 1000])
        args = panel(fixed, fixed)
        args["molar_mass_g_mol"] = {"A": 40, "B": 120}
        for row in args["profiles"][2]["isobars"]:
            row["density_kg_m3"][1] = [2000, 2000]
        exact = calorimetry_envelope(**args)
        self.assertEqual(exact["windows"][0]["monotone_J_mol_K"], [-6, -6])
        args["profiles"][1]["x_first"] = [.5, .5]
        self.assertEqual(calorimetry_envelope(**args), exact)
        args["profiles"][1]["x_first"] = [.45, .55]
        out = run_cli(dict(operation="calorimetry_envelope", inputs=args))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        row, = out["windows"]
        self.assertEqual(row["x_first"], [.45, .55])
        # 6[-(120-80x)/5 + 30(x-.25)/.5] at the two assay limits.
        self.assertEqual(row["monotone_J_mol_K"], [-28.8, 16.8])
        self.assertEqual(row["monotone_J_mol_K"], row["trapezoid_J_mol_K"])
        self.assertFalse(row["excludes_zero"])
        self.assertEqual(row["absolute_quadrature_bound_J_mol_K"], 0)

    def test_uncertain_mass_and_chord_use_the_same_fractions(self):
        fixed = (1000, [1000, 1250, 1000])
        args = panel(fixed, fixed)
        args["molar_mass_g_mol"] = {"A": 40, "B": 120}
        args["profiles"].append(deepcopy(args["profiles"][0]))
        for profile, x in zip(args["profiles"], ([.1, .3], .5, [.65, .75], [.85, .95]), strict=True):
            profile["x_first"] = x
            for knot in profile["isobars"]:
                knot["density_kg_m3"][1] = [1250, 1250]
        out = calorimetry_envelope(**args)
        self.assertEqual(out["anchors"], [[.1, .3], [.85, .95]])
        self.assertEqual([row["x_first"] for row in out["windows"]], [.5, [.65, .75]])
        # Each stock's response varies with M(x), yet all lie on the same line.
        for row in out["windows"]:
            self.assertEqual(row["monotone_J_mol_K"], [0, 0])

    def test_assay_vertices_with_one_offset_and_unequal_steps(self):
        args = panel((960, [975, 1100, 983]), (970, [1000, 1130, 1010]),
                     (990, [1020, 1190, 1040]), temps=(276, 288, 320))
        args.update(molar_mass_g_mol={"A": 72, "B": 138}, shared_offset_kg_m3=.65)
        labels = ([.125, .25], [.375, .5], [.75, .875])
        for profile, x in zip(args["profiles"], labels, strict=True):
            profile["x_first"] = x
            profile["isobars"][-1]["pressure_Pa"] = 6000000
        out = run_cli(dict(operation="calorimetry_envelope", inputs=args))
        row, = out["windows"]
        corners = []
        for points in product(*labels):
            case = deepcopy(args)
            for profile, x in zip(case["profiles"], points, strict=True):
                profile["x_first"] = x
            corners.extend(calorimetry_envelope(**case)["windows"])
        for key in ("monotone_J_mol_K", "trapezoid_J_mol_K"):
            self.assertEqual(row[key], [min(c[key][0] for c in corners), max(c[key][1] for c in corners)])
        error = "absolute_quadrature_bound_J_mol_K"
        self.assertEqual(row[error], max(c[error] for c in corners))
        args["profiles"].reverse()
        self.assertEqual(out, calorimetry_envelope(**args))
        args["pair"].reverse()
        for profile in args["profiles"]:
            profile["x_first"] = [1-v for v in reversed(profile["x_first"])]
        flipped, = calorimetry_envelope(**args)["windows"]
        self.assertEqual(flipped, dict(row, x_first=[.5, .625]))

    def test_assays_must_separate_stocks_and_remain_local_to_envelope(self):
        args = panel((1000, [1000]*3), (1000, [1000]*3))
        middle = args["profiles"][1]
        for bad in ([], [.5], [.3, .5, .6], [False, .5], [.4, float("nan")], [0, .2], [.8, 1],
                    [.6, .4], [.2, .4], [.25, .5], [.5, .75], [.7, .8], .75, [[.4], [.6]]):
            middle["x_first"] = bad
            with self.subTest(bad=bad), self.assertRaises(DomainError):
                calorimetry_envelope(**args)
        middle["x_first"] = [.4, .6]
        with self.assertRaises(DomainError):
            calorimetry_recheck(**args)
        with self.assertRaises(DomainError):
            single_exceptions(**args)
        middle["shift"] = 1
        with self.assertRaises(DomainError):
            calorimetry_envelope(**args)

    def test_scope_changes_the_sign_test_and_interpolation_matters(self):
        fixed = (1000, [1000, 1001, 1000])
        args = dict(panel(fixed, fixed), shared_offset_kg_m3=.65)
        baseline = calorimetry_envelope(**args)
        self.assertEqual(baseline, calorimetry_envelope(**args, offset_scope="global"))
        windows = {}
        for scope in ("global", "feed", "state", "feed_temperature", "reading"):
            result = run_cli(dict(operation="calorimetry_envelope", inputs=dict(args, offset_scope=scope)))
            self.assertEqual(result.get("offset_scope", "global"), scope)
            row, = result["windows"]
            windows[scope] = row
            self.assertEqual(row["trapezoid_J_mol_K"][1] < 0, scope in ("global", "feed", "state"))
            self.assertEqual(row["excludes_zero"], scope in ("global", "feed"))
        # State offsets -0.65 then +0.65 for every stock and temperature.
        # Interpolate each drop by 10% linear and 90% u³ or 1-(1-u)³,
        # with respective means 11/40 and 29/40. Both are strictly compressing.
        lo, hi = windows["state"]["monotone_J_mol_K"]
        for side in (-1, 1):
            change = 0
            for i, j in product(range(3), repeat=2):
                rho = 1000 + (i == j == 1)
                a, b = (Fraction(100000, rho+u) for u in (Fraction(-13, 20), Fraction(13, 20)))
                c = (-3, 6, -3)[j]*(-1, 2, -1)[i]
                mean = Fraction(11 if c*side > 0 else 29, 40)
                change += c*(a+(b-a)*mean)/2
            self.assertLess(lo, change)
            self.assertGreater(hi, change)
            self.assertGreater(side*change, Fraction(1, 10))

    def test_pressure_drift_shared_by_every_stock(self):
        # A needs u[2]-u[1] >= 2, B needs u[3]-u[2] >= 2. Checking
        # each stock separately would accept ±1. Together they need ±2.
        args = panel(*[(1000, [1000]*3)]*3)
        for profile, series in zip(args["profiles"], ([1002, 1000, 1005], [995, 1003, 1001],
                                                       [998, 1000, 1001]), strict=True):
            for row, d in zip(profile["isobars"], series, strict=True):
                row["density_kg_m3"] = [[d, d]]*3
        with self.assertRaisesRegex(DomainError, "all stocks"):
            calorimetry_envelope(**args, offset_scope="state", shared_offset_kg_m3=1)
        calorimetry_envelope(**args, offset_scope="reading", shared_offset_kg_m3=1)
        fixed = deepcopy(args)
        for profile in fixed["profiles"]:
            for row, u in zip(profile["isobars"], (-2, 0, 2), strict=True):
                row["density_kg_m3"] = [[lo+u, hi+u] for lo, hi in row["density_kg_m3"]]
        out = calorimetry_envelope(**args, offset_scope="state", shared_offset_kg_m3=2)
        self.assertEqual(out["windows"], calorimetry_envelope(**fixed)["windows"])
        for scope in ("global", "feed", "feed_temperature"):
            with self.assertRaisesRegex(DomainError, "compression"):
                calorimetry_envelope(**args, offset_scope=scope, shared_offset_kg_m3=2)

    def test_offset_scope_and_nonadjacent_bounds(self):
        args = panel((1000, [1003]*3), (1000, [[996, 1005]]*3), (1000, [1000]*3))
        with self.assertRaisesRegex(DomainError, "all stocks"):
            calorimetry_envelope(**args, offset_scope="state", shared_offset_kg_m3=1)
        for bad in (None, "day", [], 1, True, {"state": True}):
            with self.assertRaisesRegex(DomainError, "scope"):
                calorimetry_envelope(**args, offset_scope=bad)

    def test_flat_isotherms_and_affine_cancellation(self):
        fixed = (1000, [1000, 1250, 1000])
        args = panel(fixed, fixed, fixed)
        report = run_cli(dict(operation="calorimetry_envelope", inputs=args))
        self.assertEqual((report["colour"], report["admitted"], report["grants"]), ("Estimated", False, []))
        row, = report["windows"]
        self.assertEqual(row["monotone_J_mol_K"], [-240, -240])
        self.assertEqual(row["absolute_quadrature_bound_J_mol_K"], 0)
        self.assertTrue(row["excludes_zero"])
        args["molar_mass_g_mol"] = {"A": 50, "B": 100}
        for profile in args["profiles"]:
            for reading in profile["isobars"]:
                reading["density_kg_m3"][1] = [1250, 1250]
        row, = calorimetry_envelope(**args)["windows"]
        self.assertEqual(row["monotone_J_mol_K"], [0, 0])
        self.assertFalse(row["excludes_zero"])

    def test_opposite_smooth_histories_have_identical_knots(self):
        # All nine volumes fall from 100 to 80 cm³/mol over 1 MPa.
        # At the central feed and temperature replace the straight line
        # by 100-20u² or 80+20(1-u)². Their integrals are 90 ± 10/3.
        args = panel((1000, [1000]*3), (1250, [1250]*3))
        row, = calorimetry_envelope(**args)["windows"]
        self.assertEqual(row["trapezoid_J_mol_K"], [0, 0])
        self.assertEqual(row["monotone_J_mol_K"], [-240, 240])
        self.assertEqual(row["absolute_quadrature_bound_J_mol_K"], 240)
        for polynomial in ((100, 0, -20), (100, -40, 20)):
            area = sum(Fraction(c, i+1) for i, c in enumerate(polynomial))
            change = 6*(area-90)
            self.assertEqual(abs(change), 20)
            self.assertLess(row["monotone_J_mol_K"][0], change)
            self.assertGreater(row["monotone_J_mol_K"][1], change)

    def test_interior_density_cannot_maximize_both_drops(self):
        args = panel((1000, [1000]*3), (1000, [1000, [900, 1500], 1000]),
                     (1000, [1000, 1250, 1000]), temps=(280, 300, 310))
        for profile, x in zip(args["profiles"], (.1, .2, .7), strict=True):
            profile["x_first"] = x
            for knot, p in zip(profile["isobars"], [1, 4, 5], strict=True):
                knot["pressure_Pa"] = p*10**6
        # Compression tightens the shared middle volume to [80, 100].
        # Its signed temperature coefficient is 3. The greatest possible
        # quadrature error is 3/2 * max(3*(100-V)+(V-80)) = 90.
        row, = calorimetry_envelope(**args)["windows"]
        self.assertEqual(row["trapezoid_J_mol_K"], [-150, -30])
        self.assertEqual(row["absolute_quadrature_bound_J_mol_K"], 90)
        self.assertEqual(row["monotone_J_mol_K"], [-240, 0])
        self.assertFalse(row["excludes_zero"])

    def test_one_offset_applies_across_the_path(self):
        args = panel((1000, [1000, 1200, 1000]), (1000, [1000, 1250, 1000]))
        row, = calorimetry_envelope(**args, shared_offset_kg_m3=3)["windows"]
        self.assertTrue(row["excludes_zero"])
        lo, hi = row["monotone_J_mol_K"]
        for shift in range(-3, 4):
            base, left, right = (Fraction(100000, d+shift) for d in (1000, 1200, 1250))
            self.assertLessEqual(lo, 6*(right-base))
            self.assertGreaterEqual(hi, 6*(left-base))
            self.assertGreaterEqual(row["absolute_quadrature_bound_J_mol_K"], 3*(left-right))

    def test_impossible_compression_and_missing_span(self):
        for args in [panel((1000, [1000]*3)), panel((1000, [1000]*3), (900, [1000]*3))]:
            with self.assertRaises(DomainError):
                calorimetry_envelope(**args)
        grid = panel((1000, [1000]*3), (1000, [1000]*3))
        for shift in (-1, True, 1000):
            with self.assertRaises(DomainError):
                calorimetry_envelope(**grid, shared_offset_kg_m3=shift)


class RecheckTests(unittest.TestCase):
    def test_single_exception_uses_every_other_temperature_and_composition(self):
        args = panel((1000, [1000, 1000, 1000, 1001]), temps=(270, 290, 310, 330))
        args["profiles"].append(dict(args["profiles"][0], x_first=.9))
        self.assertEqual(calorimetry_recheck(**args)["joint_zero"], "excluded")
        out = single_exceptions(**args)
        self.assertEqual(out["tried"], 16)
        only, = out["compatible_if_omitted"]
        self.assertEqual((only["x_first"], only["T_K"], only["offset_kg_m3"]), (.5, 330, [-1, -1]))
        args["profiles"][2]["isobars"][0]["density_kg_m3"][0] = [999, 999]
        self.assertEqual(single_exceptions(**args)["compatible_if_omitted"], [])

    def test_single_exception_requires_local_positive_volume(self):
        row = (1000, [1000, 1000, 1000])
        with self.assertRaisesRegex(DomainError, "one isobar"):
            single_exceptions(**panel(row, row))
        # A released endpoint can approach zero volume under these bands.
        with self.assertRaisesRegex(DomainError, "unbounded density"):
            single_exceptions(**panel(([100, 2000], [[100, 2000]]*3)))

    def test_public_command_projects_the_reading_not_the_volume(self):
        args = panel((1000, [1000, [998, 1006], 1000]))
        out = run_cli({"operation": "calorimetry_recheck", "inputs": args})
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertEqual((out["cells"], out["centers_excluded"]), (9, 1))
        self.assertEqual(out["projections"][0], {
            "x_first": .5, "T_K": 300, "pressure_Pa": 1000000, "offset_kg_m3": [-2, -2],
            "center_excluded": True, "strict_below_kg_m3": 2})
        args["profiles"].reverse()
        self.assertEqual(out, calorimetry_recheck(**args))

    def test_integral_can_cancel_even_if_both_local_slopes_are_excluded(self):
        # Opposite 25 cm³/mol deviations at the two pressures.
        left, right = (800, [800, 1000, 800]), (4000, [4000, 2000, 4000])
        for p in (left, right):
            self.assertEqual(calorimetry_recheck(**panel(p))["joint_zero"], "excluded")
        out = calorimetry_recheck(**panel(left, right))
        self.assertEqual((out["observable"], out["joint_zero"]), ("pressure_change", "compatible"))

    def test_shared_pressure_must_have_one_volume(self):
        levels = [(800, [800, 1000, 800]), (4000, [4000, [2000, 4000], 4000]),
                  (5000, [5000, 5000, 5000])]
        for pair in (levels[:2], levels[1:]):
            self.assertEqual(calorimetry_recheck(**panel(*pair))["joint_zero"], "compatible")
        self.assertEqual(calorimetry_recheck(**panel(*levels))["joint_zero"], "excluded")

    def test_two_temperature_windows_cannot_choose_different_shared_values(self):
        values = [800, [800, 1000], 1000, 1000]
        for triple in (values[:3], values[1:]):
            self.assertEqual(calorimetry_recheck(**panel((1000, triple)))["joint_zero"], "compatible")
        args = panel((1000, values), temps=(290, 300, 310, 320))
        self.assertEqual(calorimetry_recheck(**args)["joint_zero"], "excluded")

    def test_integration_tie_and_pressure_scale(self):
        args = panel((800, [800, 1000, 800]), (4000, [4000]*3))
        for row in args["profiles"]:
            row["isobars"][1]["pressure_Pa"] = 3000000
        # -150 at the first pressure, zero at the second, over 2 MPa.
        for bound, answer in [(149.999999, "excluded"), (150, "compatible")]:
            out = calorimetry_recheck(**args, quadrature_error_J_mol_K=bound)
            self.assertEqual(out["joint_zero"], answer)

    def test_shared_relaxation_contains_exact_null_and_can_exclude_centers(self):
        # Equal true readings satisfy the null for EVERY common offset.
        args = panel((1000, [1000, [998, 1006], 1000]))
        out = calorimetry_recheck(**args, shared_offset_kg_m3=10)
        best = out["projections"][0]
        self.assertEqual(out["joint_zero"], "unresolved")
        self.assertLessEqual(best["offset_kg_m3"][0], -2)
        self.assertGreaterEqual(best["offset_kg_m3"][1], -2)
        self.assertGreater(best["strict_below_kg_m3"], 1.8)
        self.assertLess(best["strict_below_kg_m3"], 2)
        far = panel((1000, [1000, [1050, 1060], 1000]))
        self.assertEqual(calorimetry_recheck(**far, shared_offset_kg_m3=10)["joint_zero"], "excluded")

    def test_compression_constrains_every_projection_and_rejects_impossible_inputs(self):
        grid = panel((1000, [1000]*3), (1000, [1000]*3))
        for row in grid["profiles"]:
            row["isobars"][1]["density_kg_m3"] = [[970, 1010]]*3
        out = calorimetry_recheck(**grid)
        self.assertEqual(out["centers_excluded"], 9)
        self.assertEqual(out["projections"][0]["offset_kg_m3"], [10, 20])
        grid["profiles"][1]["isobars"][1]["density_kg_m3"][1] = [970, 999]
        with self.assertRaisesRegex(DomainError, "compression"):
            calorimetry_recheck(**grid)

    def test_bad_coordinates_errors_and_changed_inputs_refuse(self):
        args = panel((1000, [1000]*3))
        for field, value in (("T_K", [1, 2, 2]), ("T_K", [False, 2, 3]), ("shared_offset_kg_m3", 1000),
                             ("quadrature_error_J_mol_K", 1), ("shared_offset_kg_m3", -1),
                             ("profiles", args["profiles"]*2), ("profiles", [])):
            with self.subTest(field=field), self.assertRaises(DomainError):
                calorimetry_recheck(**{**args, field: value})
        wrong = deepcopy(args)
        wrong["profiles"][1]["isobars"][0]["pressure_Pa"] = 1
        with self.assertRaisesRegex(DomainError, "unaligned"):
            calorimetry_recheck(**wrong)
        with self.assertRaisesRegex(DomainError, "lock mismatch"):
            recheck({})

    def test_reused_basis_checks_individual_endpoints_and_one_pivot_allowance(self):
        a, b = [[1, 2], [-1, -1]], [4, -1]
        costs = [[1, 0], [0, 1], [-1, 1]]
        points = mw["region_projections"](a, b, costs, iter(range(100)))
        self.assertEqual([[mw["dot"](c, v) for v in pair] for c, pair in zip(costs, points, strict=True)],
                         [[0, 4], [0, 2], [-4, 2]])
        with self.assertRaisesRegex(ValueError, "pivot limit"):
            mw["region_projections"](a, b, costs, iter(range(2)))


if __name__ == "__main__":
    unittest.main()
