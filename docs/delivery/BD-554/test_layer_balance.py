"""Independent ternary feed constraints on uncertain equilibrium layers."""
from copy import deepcopy
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from thermal_estimates import DomainError
from thermal_flash import liquid_flash
from thermal_layers import liquid_layer_test
from test_thermal_activity import run_cli
from test_thermal_flash import FEED, OPTIONS


def boxes(error=0):
    return [dict(A=[.02-error, .02+error], B=[.14, .17]),
            dict(A=[.02-error, .02+error], B=[.825, .847])]


def solve(**changes):
    data = dict(OPTIONS, layers=boxes(), balance_species="C")
    data.update(changes)
    return liquid_layer_test(**data)


class LayerBalance(unittest.TestCase):
    def test_known_flash_and_reversed_order(self):
        layers = []
        flash = liquid_flash(FEED, **OPTIONS)["liquids"]
        for phase in flash:
            v = phase["mole_fractions"]
            layers.append({k: [v[k]-.0007, v[k]+.0003] for k in "AB"})
        unchanged = deepcopy(layers)
        forward = solve(layers=layers, mole_fractions=FEED)
        reverse = solve(layers=layers[::-1], mole_fractions=FEED)
        self.assertEqual(layers, unchanged)
        for phase, report in zip(flash, (forward, reverse), strict=True):
            self.assertEqual(report["status"], "unresolved")
            self.assertIsNone(report["exclusion"])
            balance = report["material_balance"]
            lo, hi = balance["first_layer_mole_share_interval"]
            self.assertTrue(lo < phase["mole_share"] < hi)
            self.assertLess(hi-lo, .003)
            self.assertEqual(balance["minimum_feed_shift_interval"], [0, 0])
        self.assertNotIn("material_balance", solve(layers=layers))

    def test_equilibrium_and_lever_constraints_pass_separately_but_fail_together(self):
        layers = boxes(.0001)
        feed = dict(A=.02, B=.50, C=.48)
        self.assertEqual(solve(layers=layers)["status"], "unresolved")
        self.assertEqual(solve(layers=layers, mole_fractions=feed)["status"], "unresolved")
        given = dict(OPTIONS, layers=layers, balance_species="C", mole_fractions=feed, first_layer_mole_share=.5)
        out = run_cli(dict(operation="liquid_layer_test", inputs=given))
        self.assertEqual(out["material_balance"]["first_layer_mole_share_interval"], [.5, .5])
        self.assertEqual((out["status"], out["exclusion"]), ("excluded", "joint"))
        self.assertEqual(out["gap_floor_J_mol"], dict.fromkeys("ABC", 0))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        # The supported symmetric pair can instead make the 49% B feed.
        feed.update(B=.49, C=.49)
        self.assertIsNone(liquid_layer_test(**given)["exclusion"])

    def test_normalizing_mass_corners_preserves_shared_denominator(self):
        # The midpoint feed (.5,.3,.2) meets each marginal interval
        # [.2,.5]. It would need nA/nC=2.5, but the ratio cannot exceed
        # two. Reducing A and increasing C by 1/30 first reaches 2.
        layers = [dict(A=[.45, .45], B=[.35, .35]), dict(A=[.55, .55], B=[.25, .25])]
        settings = dict(layers=layers, first_layer_mole_share=.5)
        marginal = solve(**settings, mole_fractions=dict.fromkeys("ABC", [.2, .5]))
        self.assertIsNotNone(marginal["material_balance"]["first_layer_mole_share_interval"])
        for mass, grams in ((1, [1, 2]), ([.5, 1], 1)):
            result = solve(**settings, grams=dict.fromkeys("ABC", grams),
                           molar_mass_g_mol=dict.fromkeys("ABC", mass))
            balance = result["material_balance"]
            for k in "ABC":
                self.assertAlmostEqual(balance["feed_mole_fraction_intervals"][k][0], .2)
                self.assertAlmostEqual(balance["feed_mole_fraction_intervals"][k][1], .5)
            self.assertIsNone(balance["first_layer_mole_share_interval"])
            for end in balance["minimum_feed_shift_interval"]:
                self.assertAlmostEqual(end, 1/30)
            self.assertEqual(result["status"], "excluded")

    def test_first_share_is_not_swapped_during_subdivision(self):
        layers = boxes(.001)
        feed = dict(A=.02, B=.3, C=.68)
        for ordered, share in ((layers, [.77, .79]), (layers[::-1], [.21, .23])):
            result = solve(layers=ordered, mole_fractions=feed, first_layer_mole_share=share)
            self.assertIsNone(result["exclusion"])
            lo, hi = result["material_balance"]["first_layer_mole_share_interval"]
            self.assertTrue(share[0] <= lo <= hi <= share[1])
            incompatible = solve(layers=ordered, mole_fractions=feed, first_layer_mole_share=.5)
            self.assertEqual(incompatible["exclusion"], "material_balance")

    def test_potential_rejection_and_distinct_double_failure(self):
        layers = [dict(A=[.1, .15], B=[.2, .35]), dict(A=[.25, .32], B=[.31, .4])]
        common = dict(layers=layers, counts={k: {"CH2": 1} for k in "ABC"})
        one = solve(**common, mole_fractions=dict(A=.2, B=.3, C=.5))
        both = solve(**common, mole_fractions=dict(A=.7, B=.2, C=.1))
        self.assertEqual((one["exclusion"], both["exclusion"]), ("chemical_potentials", "both"))
        self.assertEqual(one["gap_floor_J_mol"], both["gap_floor_J_mol"])

    def test_missing_or_inconsistent_analyses_are_typed_refusals(self):
        weights = dict.fromkeys("ABC", 1)
        for changes in (dict(mole_fractions=dict(A=.2, B=.1)), dict(first_layer_mole_share=.9),
                        dict(mole_fractions=dict(A=True, B=0, C=0)), dict(mole_fractions=weights),
                        dict(mole_fractions=dict(A=[.05, .1], B=.4, C=[.1, .4])),
                        dict(mole_fractions=FEED, grams=weights, molar_mass_g_mol=weights),
                        dict(mole_fractions=FEED, first_layer_mole_share=[.51, .50]),
                        dict(grams=weights), dict(molar_mass_g_mol=weights),
                        dict(grams=dict.fromkeys("ABC", [0, 1]), molar_mass_g_mol=weights),
                        dict(grams=weights, molar_mass_g_mol=dict(weights, B=0))):
            with self.subTest(inputs=changes), self.assertRaises(DomainError) as error:
                solve(**changes)
            self.assertTrue(error.exception.detail["fix"])


if __name__ == "__main__":
    unittest.main()
