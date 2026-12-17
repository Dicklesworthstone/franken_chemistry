"""Independent limits and CLI journeys for cloud temperatures and liquid-layer uncertainty."""
from decimal import Decimal
from itertools import product
from math import fsum, log, sqrt
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_cloud as cloud
import solvent_ties as ties
from thermal_activity import _activity_slope, _solute_models
from thermal_cloud import _gap, liquid_cloud
from thermal_estimates import DomainError, R
from thermal_flash import liquid_flash
from thermal_layers import _ranges, liquid_layer_test
from test_solvent_blend import COUNTS, DORTMUND, MIX, ORIGINAL
from test_thermal_activity import run_cli
from test_thermal_flash import FEED, OPTIONS, SYMMETRIC

BINARY = dict(pair=["A", "B"], pressure_Pa=101325, bracket_K=[120, 620], counts=COUNTS, parameters=ORIGINAL)


class Cloud(unittest.TestCase):
    def test_critical_limit_for_symmetric_groups(self):
        # At x = 1/2 both tangencies merge. Symmetric R=Q=2 gives
        # g''/RT = 4 - 2(4d-d²), d = 2(1-tau)/(1+tau).
        tau = sqrt(2)/(4-sqrt(2))
        expected = -235/log(tau)
        result = run_cli(dict(operation="liquid_cloud", inputs=dict(BINARY, x_first=.5)))
        self.assertEqual((result["colour"], result["admitted"], result["grants"]), ("Estimated", False, []))
        self.assertAlmostEqual(result["cloud_K"], expected, delta=1e-6)
        left, right = result["numerical_bracket_K"]
        self.assertLess(left, expected)
        self.assertLess(expected, right)
        self.assertLessEqual(right-left, .010001)

    def test_binodal_precedes_local_instability_and_agrees_with_flash(self):
        x = .25
        result = liquid_cloud(x_first=x, **BINARY)
        t = result["cloud_K"]
        at, _ = _solute_models(["A", "B"], COUNTS, ORIGINAL)
        groups = at(t)
        self.assertGreater(_activity_slope([x, 1-x], groups, t), 0.)
        # By symmetry the incipient other liquid must have composition 1-x.
        a, b = groups.log_gamma([x, 1-x], t)
        self.assertAlmostEqual(log(x)+a, log(1-x)+b, delta=1e-9)
        for temp, n in zip(result["numerical_bracket_K"], (2, 1), strict=True):
            out = liquid_flash(dict(A=x, B=1-x), 101325, temp, counts=COUNTS, parameters=ORIGINAL)
            self.assertEqual(len(out["liquids"]), n)

    def test_gap_matches_bulk_gibbs_and_curvature_including_pure_edges(self):
        counts = {k: MIX[k] for k in "AB"}
        for inventory, params in ((COUNTS, ORIGINAL), (counts, DORTMUND)):
            at, bulk = _solute_models(["A", "B"], inventory, params)
            for t in (250., 350.):
                groups, profile = at(t), bulk.at(t)
                for x in (.07, .5, .92):
                    z = [x, 1-x]
                    f, _ = _gap(x, groups, t)
                    mu = [log(v)+g for v, g in zip(z, groups.log_gamma(z, t), strict=True)]
                    curvature = _activity_slope(z, groups, t)/(x*(1-x))
                    self.assertAlmostEqual(f(x), curvature/2, delta=1e-10)
                    self.assertAlmostEqual(f(x+1e-12), curvature/2, delta=1e-8)
                    for y in (0., 1e-9, .03, .26, .45, .79, 1-1e-9, 1.):
                        other = [y, 1-y]
                        gap = profile(other)[0]/(R*t)+fsum(v*(log(v)-m)
                                                         for v, m in zip(other, mu, strict=True) if v)
                        self.assertAlmostEqual(f(y)*(y-x)**2, gap, delta=1e-11)

    def test_asymmetric_temperature_is_invariant_to_species_order(self):
        params = dict(ORIGINAL, interaction_K={"1": {"5": 160}, "5": {"1": 310}})
        for x in (.21, .77):
            opts = dict(BINARY, parameters=params)
            first = liquid_cloud(x_first=x, **opts)
            second = liquid_cloud(x_first=1-x, **dict(opts, pair=["B", "A"]))
            self.assertAlmostEqual(first["cloud_K"], second["cloud_K"], delta=1e-6)

    def test_no_transition_trace_or_invalid_temperature_window(self):
        # The symmetric model splits at both ends, with an intervening
        # miscible interval. The first isolated crossing still exists.
        counts = dict(A={"CH2": 2}, B={"OH (P)": 2})
        params = dict(model="dortmund", subgroups={"CH2": ["1", 1., 1.], "OH (P)": ["5", 1., 1.]},
                      interaction_K={"1": {"5": [250, -.9, .002]}, "5": {"1": [250, -.9, .002]}})
        options = dict(BINARY, counts=counts, parameters=params, x_first=.5)
        first = liquid_cloud(**dict(options, bracket_K=[150., 350.]))
        t = first["cloud_K"]
        self.assertAlmostEqual(250/t-.9+.002*t, -log(sqrt(2)/(4-sqrt(2))), delta=1e-8)
        with self.assertRaisesRegex(DomainError, "one cooling transition"):
            liquid_cloud(**dict(options, bracket_K=[150., 800.]))
        ideal = dict(ORIGINAL, interaction_K={"1": {"5": 0}, "5": {"1": 0}})
        for changes in (dict(parameters=ideal), dict(pair=["A", "A"]), dict(x_first=0.), dict(x_first=True),
                        dict(bracket_K=[300, 300]), dict(bracket_K=[500, 400]), dict(bracket_K=[400, 450]),
                        dict(bracket_K=[180, 250]), dict(pressure_Pa=0), dict(counts={"A": COUNTS["A"]})):
            with self.subTest(changes=changes), self.assertRaises(DomainError):
                liquid_cloud(**(dict(BINARY, x_first=.5) | changes))


class LayerRanges(unittest.TestCase):
    def test_exact_ideal_gap_in_joules_and_layer_permutation(self):
        counts = {k: {"CH2": 1} for k in "ABC"}
        opts = dict(OPTIONS, counts=counts)
        layers = [dict(A=[.1, .15], B=[.2, .35]), dict(B=[.31, .4], A=[.25, .32])]
        out = run_cli(dict(operation="liquid_layer_test", inputs=dict(opts, layers=layers, balance_species="C")))
        self.assertEqual((out["status"], out["colour"], out["admitted"], out["grants"]),
                         ("excluded", "Estimated", False, []))
        gaps = out["gap_floor_J_mol"]
        self.assertAlmostEqual(gaps["A"], R*300*log(.25/.15), delta=1e-5)
        self.assertAlmostEqual(gaps["C"], R*300*log(.50/.44), delta=1e-5)
        self.assertEqual(gaps["B"], 0.)
        self.assertEqual(liquid_layer_test(layers[::-1], "C", **opts)["gap_floor_J_mol"], gaps)

    def test_real_flash_inside_bands_is_never_excluded(self):
        phases = liquid_flash(FEED, **OPTIONS)["liquids"]
        layers = []
        for phase in phases:
            values = phase["mole_fractions"]
            layers.append({k: [values[k]-.0007, values[k]+.0003] for k in "AB"})
        out = liquid_layer_test(layers, "C", **OPTIONS)
        self.assertEqual(out["status"], "unresolved")
        self.assertFalse(any(out["gap_floor_J_mol"].values()))
        self.assertFalse(out["admitted"])

    def test_overlapping_marginal_ranges_still_require_simultaneous_equality(self):
        phases = liquid_flash(FEED, **OPTIONS)["liquids"]
        p = min(phase["mole_fractions"]["B"] for phase in phases)
        layers = [dict(A=[.01, .03], B=[p-.001, p+.001]), dict(A=[.01, .03], B=[.819, .821])]
        result = liquid_layer_test(layers, "C", **OPTIONS)
        self.assertFalse(any(result["gap_floor_J_mol"].values()))
        self.assertEqual(result["status"], "excluded")

    def test_hessian_interpolation_contains_component_and_tangent_heights(self):
        probes = [[.18, .56, .26], [.31, .29, .40]]
        for counts, params in ((SYMMETRIC, ORIGINAL), (MIX, DORTMUND)):
            at, _ = _solute_models(list("ABC"), counts, params)
            groups = at(300)
            bounds = _ranges(groups, 300, probes)
            for a, b, c, d in ((.03, .04, .8, .9), (.36, .36, .15, .16), (.1, .36, .11, .6)):
                bands = bounds(((a, b), (c, d)))
                for i, j in product(range(9), repeat=2):
                    u, v = a+i*(b-a)/8, c+j*(d-c)/8
                    x = [u, v, 1-u-v]
                    mu = [log(z)+g for z, g in zip(x, groups.log_gamma(x, 300), strict=True)]
                    values = [*mu, *(fsum(p*q for p, q in zip(w, mu, strict=True)) for w in probes)]
                    for value, (low, high) in zip(values, bands, strict=True):
                        self.assertLessEqual(low-1e-11, value)
                        self.assertLessEqual(value, high+1e-11)

    def test_invalid_identity_overlap_trace_and_balance(self):
        left = dict(A=[.1, .2], B=[.2, .3])
        for right in (left, dict(A=[.5, .4], B=[.1, .2]), dict(A=[.42, .7], B=[.2, .3]),
                      dict(A=[.4, .5], C=[.1, .2]), dict(A=[.4, .5], B=[0, .1]),
                      dict(A=[.4, .5], B=[False, .1])):
            with self.assertRaises(DomainError):
                liquid_layer_test([left, right], "C", **OPTIONS)
        with self.assertRaises(DomainError):
            liquid_layer_test([left, dict(A=[.4, .5], B=[.1, .2])], "B", **OPTIONS)

    def test_relative_scales_follow_layer_and_species_in_paper_order(self):
        lines = [str(k)+"\t.01\t.02\t.03\t.04" for k in (1, 3, 4)]
        lines[1] = "3\t.10\t.20\t.05\t.06"
        scales = ties.publication_scales(lines)
        self.assertEqual(scales[3][0], Decimal(".10"))
        row = (Decimal(".15"), list(map(Decimal, (".10", ".12", ".65"))), [])
        layers = ties.layer_ranges(row, scales[2], 2, "B", "A")
        self.assertEqual(layers, [dict(B=[.141, .159], A=[.092, .108]), dict(B=[.637, .663], A=[.1152, .1248])])
        for bad in (lines[::-1], [lines[0], lines[0], lines[2]], [*lines[:2], "4\t0\t0\t0\t0"]):
            with self.assertRaises(DomainError):
                ties.publication_scales(bad)


class CloudComparison(unittest.TestCase):
    def test_closed_threshold_refusal_and_signed_error(self):
        row = (Decimal("300"), Decimal("2.4"))
        out = cloud.metrics([(row, dict(cloud_K=t)) for t in (295, 302.4, 305.001)]+[(row, dict(refusal="out"))])
        self.assertEqual((out["n"], out["covered"], out["refused"], out["within_5_K"], out["in_band"]),
                         (4, 3, 1, 2, 1))
        self.assertAlmostEqual(out["covered_bias_K"], 2.401/3)
        self.assertAlmostEqual(out["covered_mae_K"], 12.401/3)
        self.assertIsNone(cloud.metrics([(row, dict(refusal="out"))])["covered_mae_K"])

    def test_count_degeneracy_and_dimethylbutane_connectivity(self):
        for arm in cloud.ARMS:
            assignments = cloud.assignments(arm)
            self.assertEqual(assignments["2-methylpentane"], assignments["3-methylpentane"])
            self.assertEqual(assignments["2,2-dimethylbutane"], {"CH3": 4, "CH2": 1, "C": 1})
            self.assertEqual(assignments["2,3-dimethylbutane"], {"CH3": 4, "CH": 2})
            for k in cloud.SOLVENTS:
                self.assertEqual(sum(assignments[k].values()), 6)

    def test_shared_curve_hits_closed_intervals_at_a_common_endpoint(self):
        example = [(.1, 2, 4), (.2, 0, 2), (.2, 2, 3), (.3, 2, 4)]
        result = cloud.common_curve(example)
        self.assertEqual((result["ceiling"], result["unique_x"], result["extra_half_width_K"]), (4, 3, 0.))
        separated = cloud.common_curve([(.1, 3, 4), (.2, 0, 1), (.3, 4, 5)])
        self.assertEqual((separated["ceiling"], separated["extra_half_width_K"]), (2, 1.))

    def test_shared_curve_compared_to_exhaustive_peaks_and_duplicate_compositions(self):
        for groups in ([0, 1, 2, 3], [0, 1, 1, 2]):
            for readings in product(range(3), repeat=4):
                rows = [(x, y, y) for x, y in zip(groups, readings, strict=True)]
                result = cloud.common_curve(rows)
                n = len(set(groups))
                best = 0
                error = float("inf")
                for heights in product((0., .5, 1., 1.5, 2.), repeat=n):
                    peak = heights.index(max(heights))
                    if list(heights) != sorted(heights[:peak])+sorted(heights[peak:], reverse=True):
                        continue
                    diff = [abs(y-heights[x]) for x, y, _ in rows]
                    best = max(best, diff.count(0))
                    error = min(error, max(diff))
                self.assertEqual(result["ceiling"], best)
                self.assertEqual(result["extra_half_width_K"], error)


if __name__ == "__main__":
    unittest.main()
