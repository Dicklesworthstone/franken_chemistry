"""Shared-knot cancellations, masked pressure scoring and post-reveal limits."""
from decimal import Decimal
from fractions import Fraction
from itertools import combinations, product
import json
from io import StringIO
from pathlib import Path
import random
import subprocess
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_curvature as study
from solvent_affine import ceiling
from solvent_resolution import bounds, calibration, rounding_witness
from test_thermal_density import BASE, PURE, profile, run_cli
from thermal import model
from thermal_estimates import DomainError
from thermal_panel import calorimetry_design, calorimetry_precision
from thermal_pressure import mixture_calorimetry, pressure_contrasts


def inputs(xs=(.25, .5, .75), width=0):
    return dict(BASE, profiles=[profile(x, width) for x in xs], feeds=[.25, .5, .75])


class Contrast(unittest.TestCase):
    def test_quadratic_volume_gives_known_change_without_any_neat_or_heat_input(self):
        # At 300 K, -T V_TT = -(1 + 2x + 4x(1-x)) per MPa.
        out = run_cli(dict(operation="pressure_contrasts", inputs=inputs()))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertEqual((out["reference_Pa"], out["anchors"]), (1000000, [.25, .75]))
        self.assertEqual([r["pressure_Pa"] for r in out["path"]], [3000000, 5000000])
        for r, expected in zip(out["path"], (-.5, -1), strict=True):
            self.assertAlmostEqual(r["estimate"], expected)
            self.assertEqual(r["interval"], [r["estimate"]]*2)

    def test_affine_pure_replacement_has_no_effect_even_with_uneven_feeds(self):
        request = inputs((0, .5, 1))
        feeds = [.125, .25, .625, .875]
        out = pressure_contrasts(**dict(request, feeds=feeds))
        rows = [r for r in out["path"] if r["pressure_Pa"] == 5000000]
        profiles = request["profiles"]
        changes = []
        for x in feeds:
            point = mixture_calorimetry(**BASE, profiles=profiles, x_first=x, initial_Cp_J_mol_K=150,
                                        pure_Cp_J_mol_K=PURE)["path"][-1]
            changes.append(point)
        for arm in ("density", "excess"):
            for i, r in enumerate(rows, 1):
                w = (feeds[i]-feeds[0])/(feeds[-1]-feeds[0])
                expected = changes[i][arm]-(1-w)*changes[0][arm]-w*changes[-1][arm]
                self.assertAlmostEqual(r["estimate"], expected)
        mirrored = dict(request, pair=["B", "A"], feeds=[1-x for x in reversed(feeds)],
                        profiles=[dict(p, x_first=1-p["x_first"]) for p in profiles])
        for row, original in zip(pressure_contrasts(**mirrored)["path"], out["path"][2:]+out["path"][:2], strict=True):
            self.assertAlmostEqual(row["estimate"], original["estimate"])

    def test_interpolation_cancels_shared_bands_before_varying_them(self):
        for row in pressure_contrasts(**inputs((.2, .8), 15))["path"]:
            self.assertEqual([row["estimate"], *row["interval"]], [0, 0, 0])
        args = inputs((.1, .5, .9), 1)
        full = pressure_contrasts(**dict(args, feeds=[.1, .5, .9]))
        half = pressure_contrasts(**dict(args, feeds=[.3, .5, .7]))
        for f, h in zip(full["path"], half["path"], strict=True):
            self.assertLess(*h["interval"])
            for whole, part in zip(f["interval"], h["interval"], strict=True):
                self.assertAlmostEqual(whole/2, part)

    def test_unbracketed_duplicate_and_unaligned_coordinates_refuse(self):
        for feeds in ([0, .5, .75], [.25, .5], [.2, .4, .75], [.25, .5, .8],
                      [.25, .5, .5], [.25, .75, .5], [.25, True, .75]):
            with self.subTest(feeds=feeds), self.assertRaises(DomainError):
                pressure_contrasts(**dict(inputs(), feeds=feeds))
        args = inputs()
        args["profiles"][-1]["isobars"][-1]["pressure_Pa"] += 1
        cmd = dict(operation="pressure_contrasts", inputs=args)
        result = subprocess.run([sys.executable, "-IB", "-Werror", str(Path(__file__).with_name("thermal.py")), "-"],
                                input=json.dumps(cmd), text=True, capture_output=True, timeout=10)
        self.assertEqual(result.returncode, 2)
        refusal = model.mw["document"](StringIO(result.stdout))
        self.assertEqual(refusal["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertNotIn("path", refusal)
        self.assertIn("shared pressures", refusal["fix"])


class PressureScoring(unittest.TestCase):
    def test_observed_chord_subtracts_both_anchors_at_both_pressures(self):
        obs, rows = {}, []
        for p in study.TARGETS:
            for x in map(Decimal, (".1", ".3", ".7")):
                # Strong pressure-dependent tilt plus a known central residual.
                value = 100+x*x+Decimal(p)*x
                if x == Decimal(".3") and p > 5000:
                    value += 2
                    rows.append(dict(x_first=.3, pressure_Pa=p*1000, estimate=1, interval=[-1, 3]))
                obs[x, 300, p] = value, Decimal(".1")
        forecast = dict(reference_Pa=5000000, anchors=[.1, .7], path=rows)
        data = dict(T_K=[280, 300, 320], feeds=[.1, .3, .7])
        out = study.compare(data, forecast, obs)
        self.assertEqual((out["hits"], out["mae"], out["zero_mae"], out["passed"]), (3, 1, 2, True))
        self.assertEqual((out["observation_band_excludes_zero"], out["density_band_excludes_zero"]), (3, 0))
        for bad in (rows[:-1], rows+[rows[0]]):
            with self.assertRaises(DomainError):
                study.compare(data, dict(forecast, path=bad), obs)
        for r in rows:
            r.update(estimate=4)
        self.assertFalse(study.compare(data, forecast, obs)["passed"])

    def test_tied_zero_control_fails_even_with_all_hits(self):
        data = dict(T_K=[280, 300, 320], feeds=[.1, .3, .7])
        rows = [dict(x_first=.3, pressure_Pa=p*1000, estimate=0, interval=[0, 0]) for p in study.TARGETS[1:]]
        forecast = dict(reference_Pa=5000000, anchors=[.1, .7], path=rows)
        obs = {(x, 300, p): (Decimal(100), Decimal(1)) for x, p in
               product(map(Decimal, (".1", ".3", ".7")), study.TARGETS)}
        result = study.compare(data, forecast, obs)
        self.assertEqual((result["hits"], result["zero_hits"], result["passed"]), (3, 3, False))

    def test_forecast_refuses_changed_projection_and_wrong_species(self):
        with self.assertRaisesRegex(DomainError, "lock mismatch"):
            study.predict({"cyclohexane": {}})
        with self.assertRaisesRegex(DomainError, "identities"):
            study.project({"Compound": []}, "1-hexene")


class MeasurementDesign(unittest.TestCase):
    def test_contrast_uses_six_cells_and_two_competing_error_bands(self):
        profiles = inputs()["profiles"]
        out = run_cli(dict(operation="calorimetry_design", inputs=dict(BASE, profiles=profiles)))
        self.assertEqual(out["choices"], 3)
        self.assertEqual(out["midpoint"], out["across_bands"])
        self.assertEqual(out["midpoint"]["pressures_Pa"], [1000000, 5000000])
        self.assertAlmostEqual(out["midpoint"]["estimate"], -1)
        self.assertAlmostEqual(out["midpoint"]["strict_half_width_J_mol_K"], .125)
        uncertain = calorimetry_design(**BASE, profiles=inputs(width=50)["profiles"])
        self.assertIsNone(uncertain["across_bands"])
        self.assertAlmostEqual(uncertain["midpoint"]["estimate"], -1)

    def test_intermediate_reference_and_repeated_extrema(self):
        # Broad density bands at the first pressure obscure any contrast
        # that uses it. The last segment must still be informative.
        profiles = inputs()["profiles"]
        for profile_row in profiles:
            level = profile_row["isobars"][0]
            level["density_kg_m3"] = [[500, 1500], [200, 600], [500, 1500]]
        out = calorimetry_design(**BASE, profiles=profiles)
        best = out["across_bands"]
        self.assertEqual(best["pressures_Pa"], [3000000, 5000000])
        self.assertAlmostEqual(best["estimate"], -.5)
        self.assertEqual(out, calorimetry_design(**BASE, profiles=profiles[::-1]))

    def test_exact_null_and_ambiguous_coordinates(self):
        profiles = inputs((.1, .2, .3, .4))["profiles"]
        for row in profiles:
            for level in row["isobars"]:
                level["density_kg_m3"] = [[711, 711], [708, 708], [701, 701]]
        # Equal densities make the molar-volume stencil affine in x,
        # including at fractions not exactly representable in binary.
        out = calorimetry_design(**BASE, profiles=profiles)
        self.assertEqual(out["choices"], 12)
        self.assertIsNone(out["midpoint"])
        self.assertIsNone(out["across_bands"])
        for invalid in (profiles[:2], profiles+[profiles[0]], profiles+[profile(0)]):
            with self.assertRaises(DomainError):
                calorimetry_design(**BASE, profiles=invalid)

    def test_selection_agrees_with_exhaustive_transfer_at_every_start_pressure(self):
        profiles = inputs((.1, .32, .51, .75, .9), width=.01)["profiles"]
        out = calorimetry_design(**BASE, profiles=profiles)
        rows = []
        for trio in combinations(profiles, 3):
            feeds = [p["x_first"] for p in trio]
            for start in (0, 1):
                selected = [dict(p, isobars=p["isobars"][start:]) for p in trio]
                for r in pressure_contrasts(**BASE, profiles=selected, feeds=feeds)["path"]:
                    lo, hi = r["interval"]
                    rows.append((abs(r["estimate"]), max(0, lo, -hi)))
        self.assertEqual(out["choices"], len(rows))
        for i, label in enumerate(("midpoint", "across_bands")):
            self.assertAlmostEqual(out[label]["strict_half_width_J_mol_K"]*8, max(r[i] for r in rows))


class Calibration(unittest.TestCase):
    @staticmethod
    def grid(start=0):
        # One unit dip in central molar volume at 300 K gives Cp
        # contrasts of -12 and +6.2 J/mol/K at the two baths.
        profiles = []
        for x in (.25, .5, .75):
            rho = [1000, 1010, 1000, 1000] if x == .5 else [1010]*4
            rows = [dict(pressure_Pa=p, density_kg_m3=[[v, v] for v in rho[start:start+3]])
                    for p in (1000000, 3000000)]
            profiles.append(dict(x_first=x, isobars=rows))
        return dict(pair=["A", "B"], molar_mass_g_mol=dict(A=101, B=101),
                    T_K=[290, 300, 310, 320][start:start+3], profiles=profiles)

    def test_touching_is_overlap_and_null_is_not_precision(self):
        args = dict(self.grid(), shared_offset_kg_m3=0, reading_error_kg_m3=0)
        out = run_cli(dict(operation="calorimetry_precision", inputs=args))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertEqual((out["separated"], out["best_Cp"]["sufficient_below_J_mol_K"],
                          out["impossible_from_J_mol_K"]), (1, 1.5, 1.5))
        tie = calorimetry_precision(**args, Cp_error_J_mol_K=1.5)
        self.assertEqual((tie["overlap"], tie["best"], tie["impossible_from_kg_m3"]), (1, None, 0))
        args["profiles"][1]["isobars"] = args["profiles"][0]["isobars"]
        zero = calorimetry_precision(**args)
        self.assertEqual((zero["overlap"], zero["best_Cp"], zero["impossible_from_J_mol_K"]), (1, None, 0))

    def test_shared_error_cancels_but_independent_errors_can_close_the_gap(self):
        args = self.grid()
        common = calorimetry_precision(**args, shared_offset_kg_m3=5, reading_error_kg_m3=0)
        individual = calorimetry_precision(**args, shared_offset_kg_m3=0, reading_error_kg_m3=5)
        self.assertEqual((common["separated"], individual["overlap"]), (1, 1))
        limit = common["best"]["sufficient_below_kg_m3"]
        self.assertTrue(0 < limit < common["impossible_from_kg_m3"] < 5)
        for shift in (-5, 0, 5):
            # Independently propagate the common shift. The two outer
            # feeds have zero temperature curvature for every offset.
            exact = 12*101000*(1/(1010+shift)-1/(1000+shift))
            self.assertLessEqual(abs(exact+12), common["best"]["shared_change_bound_J_mol_K"])
        loose = calorimetry_precision(**args, shared_offset_kg_m3=900, reading_error_kg_m3=0)
        self.assertEqual((loose["unresolved"], loose["separated"], loose["overlap"]), (1, 0, 0))

    def test_thresholds_bracket_direct_corner_crossing(self):
        # A direct extremum with no common shift does not require
        # derivatives. Follow the corner that makes the signal less negative.
        def upper(r):
            center = 1/(1010-r)-1/(1000+r)
            outer = 1/(1010+r)-1/(1010-r)
            return 12*101000*(center-outer)

        out = calorimetry_precision(**self.grid(), shared_offset_kg_m3=0, reading_error_kg_m3=1, Cp_error_J_mol_K=.1)
        self.assertLessEqual(upper(out["best"]["sufficient_below_kg_m3"]), -.8)
        self.assertGreaterEqual(upper(out["impossible_from_kg_m3"]), -.8)
        self.assertLessEqual(out["best_Cp"]["sufficient_below_J_mol_K"], -upper(1)/8)
        self.assertGreaterEqual(out["impossible_from_J_mol_K"], -upper(1)/8)

    def test_shift_moves_signal_and_sensitivity_together_near_contact(self):
        # The common shift that weakens the signal also reduces the
        # individual errors. Bounding the two separately loses this case.
        for mirror in (False, True):
            args = self.grid()
            if mirror:
                left, center, right = args["profiles"]
                left["isobars"], center["isobars"], right["isobars"] = (
                    center["isobars"], left["isobars"], center["isobars"])
            out = calorimetry_precision(**args, shared_offset_kg_m3=5, reading_error_kg_m3=2.51,
                                        Cp_error_J_mol_K=.001)
            self.assertEqual(out["separated"], 1)
            self.assertEqual(out["best_Cp"]["estimate"], 12 if mirror else -12)
            r = 2.51
            direct = min(12*101000*(1/(1000+e+r)+1/(1010+e+r)-2/(1010+e-r))/8 for e in range(-5, 6))
            self.assertLessEqual(out["best_Cp"]["sufficient_below_J_mol_K"], direct)
            self.assertGreaterEqual(out["impossible_from_J_mol_K"], direct)

    def test_adjacent_baths_combine_before_density_errors_and_match_direct_calorimetry(self):
        next_grid = self.grid(1)
        adjacent = dict(T_K=next_grid["T_K"], profiles=next_grid["profiles"][::-1])
        args = dict(self.grid(), shared_offset_kg_m3=.65, reading_error_kg_m3=.05, adjacent=adjacent)
        out = run_cli(dict(operation="calorimetry_precision", inputs=args))
        self.assertEqual((out["choices"], out["separated"], out["overlap"], out["Cp_T_K"]), (2, 1, 1, [300, 310]))
        a, b = out["best"]["Cp_weights"]
        self.assertEqual(out["best"]["volume_stencil"], [-2, 3, 0, -1])
        self.assertAlmostEqual(a+b, 1)
        self.assertAlmostEqual(300*a, 2*310*b)
        self.assertAlmostEqual(out["best"]["estimate"], -12*a+6.2*b)
        # An arbitrary change to the eliminated cell at 310 K has no
        # effect on this stencil. Keep the other stencil below it.
        for p in args["profiles"][1]["isobars"]:
            p["density_kg_m3"][2] = [1001, 1001]
        for p in adjacent["profiles"][1]["isobars"]:
            p["density_kg_m3"][1] = [1001, 1001]
        self.assertEqual(calorimetry_precision(**args)["best"], out["best"])

    def test_bad_errors_and_inconsistent_shared_coordinates_refuse(self):
        args = dict(self.grid(), shared_offset_kg_m3=0, reading_error_kg_m3=0)
        other = self.grid(1)
        adjacent = dict(T_K=other["T_K"], profiles=other["profiles"])
        for bad in (dict(Cp_error_J_mol_K=True), dict(shared_offset_kg_m3=-1),
                    dict(shared_offset_kg_m3=999, reading_error_kg_m3=1), dict(reading_error_kg_m3=float("inf")),
                    dict(adjacent=dict(adjacent, T_K=[301, 311, 321])), dict(adjacent={}), dict(profiles=[])):
            with self.subTest(bad=bad), self.assertRaises(DomainError):
                calorimetry_precision(**dict(args, **bad))
        adjacent["profiles"][0]["isobars"][0]["density_kg_m3"][0][1] += 1
        with self.assertRaisesRegex(DomainError, "shared cell"):
            calorimetry_precision(**args, adjacent=adjacent)
        with self.assertRaisesRegex(DomainError, "lock mismatch"):
            calibration({})

    def test_rounding_witness_reuses_temperatures_and_never_claims_exclusion(self):
        group = {i: self.grid(i) for i in (0, 1)}
        self.assertEqual(rounding_witness(group), dict(cells=24, status="unresolved"))
        for args in group.values():
            args["profiles"][1]["isobars"] = args["profiles"][0]["isobars"]
        out = rounding_witness(group)
        self.assertEqual((out["cells"], out["status"]), (24, "compatible"))
        self.assertLess(out["max_change_kg_m3"], .05)
        group[1]["profiles"][2]["isobars"][0]["density_kg_m3"][0] = [999, 999]
        with self.assertRaisesRegex(DomainError, "shared reading"):
            rounding_witness(group)


class SharedCells(unittest.TestCase):
    @staticmethod
    def grid(*peaks):
        return {(Fraction(i, 4), p): (100+p*i+(h if i == 2 else 0), 1)
                for p, h in enumerate(peaks) for i in (1, 2, 3)}

    def test_single_common_profile_cancels_arbitrary_tilts_and_offsets(self):
        self.assertEqual(bounds(self.grid(3, 3, 3)), dict(necessary=0, sufficient=0, status="compatible"))
        # Moving the middle and both ends by one at both pressures absorbs
        # exactly four units of change in the peak relative to the chord.
        self.assertEqual(bounds(self.grid(0, 4)), dict(necessary=1, sufficient=1, status="compatible"))

    def test_each_reference_comparison_fits_but_together_they_fail(self):
        for peak in (3, -3):
            self.assertEqual(bounds(self.grid(0, peak))["status"], "compatible")
        self.assertEqual(bounds(self.grid(0, 3, -3)), dict(necessary=1.5, sufficient=1.5, status="excluded"))

    def test_an_insufficient_construction_does_not_prove_exclusion(self):
        self.assertEqual(bounds(self.grid(0, 0, 4)), dict(necessary=1, sufficient=1.333334, status="unresolved"))
        grid = self.grid(0, 1)
        grid.popitem()
        with self.assertRaises(DomainError):
            bounds(grid)
        with self.assertRaises(DomainError):
            bounds({k: (y, 0) for k, (y, _) in self.grid(0, 1).items()})


class AffineLimit(unittest.TestCase):
    def test_both_signs_and_closed_hits(self):
        for slope in (-23, 23):
            residuals = {Fraction(i, 4): 1000+slope*i+(-1)**i for i in range(5)}
            self.assertEqual(ceiling(residuals), dict(n=5, hits=0, ceiling=5, minimax=1))
            residuals[0] += Fraction(1, 1000000)
            self.assertEqual(ceiling(residuals)["ceiling"], 4)

    def test_against_exhaustive_subsets_and_pair_slopes(self):
        rng = random.Random(247)
        for _ in range(12):
            points = [(Fraction(i, 7), Fraction(rng.randrange(-30, 30), 4)) for i in range(1, 7)]
            # A minimizer of the residual range occurs at a change of order.
            def radius(subset):
                slopes = [(a-b)/(x-y) for (x, a), (y, b) in combinations(subset, 2)]
                ranges = [[a-m*x for x, a in subset] for m in slopes]
                return min(max(v)-min(v) for v in ranges)/2

            n = max(k for k in range(2, 7) if any(radius(group) <= 1 for group in combinations(points, k)))
            result = ceiling(dict(points))
            self.assertEqual(result["ceiling"], n)
            self.assertAlmostEqual(result["minimax"], float(radius(points)))


if __name__ == "__main__":
    unittest.main()
