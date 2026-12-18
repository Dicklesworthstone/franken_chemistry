"""Decision invariants independent of the optional electronic-structure environment."""
import json
from pathlib import Path
import runpy
import unittest

HERE = Path(__file__).parent / "isotope"
compare = runpy.run_path(str(HERE / "screen.py"))["compare"]


class IsotopeDecisionTests(unittest.TestCase):
    def setUp(self):
        self.packet = {"candidates": [dict(index=i, graph=dict(canonical=k, molecule_id=k))
                                      for i, k in enumerate(("first", "second"))]}

    def run_pair(self, fixed, responsive, excluded=None):
        runs = []
        for rank in range(2):
            sub, alt = {}, {}
            for i, key in enumerate(("first", "second")):
                gap = fixed[rank][i]
                sub[key] = dict(separation=gap, passes=gap >= 30 and (rank, i) != excluded)
                alt[key] = dict(gap=responsive[rank][i])
            runs.append(dict(rank=rank, substitutions=sub, responsive=alt))
        return compare(self.packet, runs)[1]

    def test_two_start_minimum_wins_even_if_other_site_has_larger_peak(self):
        gaps = [(41, 100), (42, 40)]
        self.assertEqual(self.run_pair(gaps, gaps)["index"], 0)

    def test_no_winner_on_a_reversed_or_tied_numerical_ranking(self):
        gaps = [(41, 100), (42, 40)]
        for check in [[(39, 100), (42, 40)], [(40, 100), (42, 40)]]:
            self.assertIsNone(self.run_pair(gaps, check))

    def test_formate_run_preserves_opposite_rankings_and_both_estimates(self):
        with (HERE / "formate-screen.json").open() as stream:
            result = json.load(stream)
        packet = dict(candidates=[dict(index=c["index"], graph=c) for c in result["candidates"]])
        scores, selected = compare(packet, result["runs"])
        self.assertEqual(scores, result["candidates"])
        self.assertTrue(all(s["eligible"] for s in scores))
        a, b = scores
        self.assertLess(a["minimum_gap_cm"], b["minimum_gap_cm"])
        self.assertGreater(a["minimum_responsive_gap_cm"], b["minimum_responsive_gap_cm"])
        self.assertIsNone(selected)
        self.assertIsNone(result["selected"])
        self.assertTrue(result["imaginary_modes"])
        self.assertFalse(result["admitted"] or result["grants"])
        self.assertEqual(result["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")

    def test_threshold_equality_and_failed_local_assignment(self):
        gaps = [(30, 50), (50, 70)]
        self.assertEqual(self.run_pair(gaps, gaps, excluded=(1, 1))["index"], 0)
        self.assertIsNone(self.run_pair(gaps, [(29.99, 50), (50, 70)], excluded=(1, 1)))

    def test_missing_or_duplicate_starts_do_not_count(self):
        for ranks in [(), (0,), (1,), (0, 0), (1, 0)]:
            with self.assertRaises(ValueError):
                compare(self.packet, [dict(rank=r) for r in ranks])


if __name__ == "__main__":
    unittest.main()
