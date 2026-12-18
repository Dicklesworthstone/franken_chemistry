"""Checksum-free manufactured controls for activity order, branch and offset tests."""

import sys
import unittest
from fractions import Fraction as F
from itertools import combinations, permutations
from math import log
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_order as o


def classic():
    subgroups = {"ACOH": ["8", 1, 1], "ACCH": ["4", 1, 1], "ACCH2": ["4", 1, 1]}
    interaction = {"8": {"4": 70}, "4": {"8": -20}}
    counts = [{"ACOH": 1, "ACCH": 1}, {"ACCH2": 1}]
    params = {"subgroups": subgroups, "interaction_K": interaction}
    g, _ = o.activity.group_models(["a", "b"], dict(zip("ab", counts, strict=True)), params)
    reverse = o.activity.Groups(counts[::-1], **params)
    return g, reverse, o.activity._group_totals(counts, subgroups), [list(map(F, v)) for v in g.a]


class Order(unittest.TestCase):
    def test_order_against_exhaustive_subsets(self):
        times = [(1, 1), (1, 2), (3, 3), (4, 5), (6, 6)]
        for order in permutations(range(5)):
            bands = [(F(v), F(v) + F(1, 2)) for v in order]
            panel = o.consistency([3, 4, 4, 3, 4], times, bands)
            subsets = ([k for k in range(5) if mask >> k & 1] for mask in range(32))
            width = max(
                len(subset)
                for subset in subsets
                if all(times[i][1] >= times[j][0] or order[i] < order[j] for i, j in combinations(subset, 2))
            )
            self.assertEqual(panel["minimum_misses"], 5 - width)
            self.assertEqual(len(panel["antichain"]), width)

    def test_ties_and_bad_covers(self):
        times = [(0, 1), (1, 2), (3, 4)]
        bands = [(4, 4), (1, 1), (3, 4)]
        self.assertEqual(o.consistency([3, 3, 3], times, bands)["minimum_misses"], 0)
        with self.assertRaisesRegex(o.DomainError, "invalid chain"):
            o.certify(times, bands, [[0, 1], [2]])
        with self.assertRaisesRegex(o.DomainError, "missing or repeated"):
            o.certify(times, bands, [[0, 1], [1]])
        with self.assertRaisesRegex(o.DomainError, "nonminimal"):
            o.certify(times, [(6, 6), *bands[1:]], [[0], [1], [2]])

    def test_solvent_bias_with_both_signs(self):
        # The first contrast requires b4-b3 > 2 and the second requires b4-b3 < 1.
        times = [(i, i) for i in range(4)]
        for shift in (-7, 0, 7):
            bands = [(F(v), F(v)) for v in (2, shift, 5 + shift, 6)]
            witness = o.bias_cycle([3, 4, 4, 3], times, bands)
            self.assertEqual(witness["sum_floor"], 1)
            self.assertEqual(witness["additional_log_radius_floor"], 0.25)
            self.assertEqual(witness["earlier_later_indices"], [[0, 1], [2, 3]])
        self.assertIsNone(o.bias_cycle([3, 4], times[:2], [(5, 5), (3, 3)]))

    def test_energy_is_not_dimensionless(self):
        cold = (270, {3: [10, 11], 4: [5, 6]})
        hot = (300, {3: [9, 12], 4: [10, 11]})
        (result,) = o.fixed_energy([cold, hot])
        self.assertEqual(result["gap_J_mol"], 2)
        self.assertEqual(result["at_min_K"], "270")
        self.assertEqual(result["at_max_K"], "300")
        self.assertFalse(o.fixed_energy([cold, (310, {3: [10, 14], 4: [10, 11]})]))

    def test_group_names_and_interval_endpoints(self):
        binary = classic()
        for x in (F(".995"), F(".17")):
            lo, hi = o.enclosure(binary, x, F(300), F(".3"), F(".01"))
            for j in range(51):
                v = min(1, float(x) - 0.01 + j * 0.0004)
                t = 300.3 - j * 0.012
                ref = log(v) + binary[0].log_gamma([v, 1 - v], t)[0]
                self.assertLessEqual(float(lo) - 1e-12, ref)
                self.assertLessEqual(ref, float(hi) + 1e-12)
        self.assertGreaterEqual(o.enclosure(binary, F(".995"), F(300), F(0), F(".01"))[1], 0)
        with self.assertRaises(o.DomainError):
            o.activity.group_models(
                ["a", "b"],
                {"a": {"ACOH": 1}, "b": {"ACCH": 1}},
                {"subgroups": {"ACOH": ["4", 1, 1], "ACCH": ["4", 1, 1]}, "interaction_K": {}},
            )

    def test_band_edges_and_unsupported_brackets(self):
        binary = classic()
        data = [(j, x, F(t), F(1), j) for j in (3, 4) for t, x in [(280, F(".3")), (290, F(".7"))]]
        sweep, failures = o.sweep(data, {3: binary, 4: binary}, F(".01"))
        self.assertFalse(failures)
        self.assertEqual(sweep["boundary"]["compared"], 0)
        self.assertEqual(sweep["midpoint"]["compared"], 1)
        self.assertEqual(sweep["midpoint"]["conflicts"], 0)
        self.assertEqual(sweep["boundary"]["unavailable_windows"], {"no_two_sided_support": 8})

    def test_incomplete_archive(self):
        with self.assertRaisesRegex(o.DomainError, "coverage"):
            o.records([])


if __name__ == "__main__":
    unittest.main()
