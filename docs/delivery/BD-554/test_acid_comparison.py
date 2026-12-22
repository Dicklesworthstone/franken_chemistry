"""Synthetic controls by default. Add --archive from a workspace with the pinned sources."""

import argparse
import sys
import unittest
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import acid_calorimetry as dsc
import acid_comparison as study
from thermal_estimates import DomainError

ARCHIVE = False


class Controls(unittest.TestCase):
    def test_repeated_molecule_omission_drops_its_whole_group(self):
        a, b = dsc.acid(10), dsc.acid(12)
        temperatures = [(a, F(310)), (b, F(330)), (a, F(311))]
        results = study.panel(temperatures, {a: F(315), b: F(330)}, {a: F(310), b: F(334)}, 3)
        self.assertEqual(results["structures"], 2)
        self.assertEqual(results["lost_hits"], 1)
        self.assertEqual(results["gained_hits"], 2)
        self.assertEqual(results["omit_one_structure_mae_reduction_K"], [-4, 4])
        with self.assertRaises(DomainError):
            study.panel(temperatures[:2], {}, {}, 3)
        for rows in ([], [(a, F(310)), (a, F(311))]):
            with self.assertRaises(DomainError):
                study.panel(rows, {a: F(315)}, {a: F(310)}, len(rows))

    def test_cannot_use_unlinked_ranges_or_move_a_midpoint(self):
        key = dsc.acid(22)
        points = {10: F(340), 11: F(340), 12: F(345)}
        interval = (F(338), F(342))
        for replacement in ({13: interval}, {12: interval}, {10: tuple(reversed(interval))}):
            with self.assertRaises(DomainError):
                study.compare_reports(key, F(344), points, replacement)
        result = study.compare_reports(key, F(344), points, {10: interval})
        self.assertEqual(
            [r["verdict"] for r in result["observations"]], ["unresolved", "none_within", "all_within"]
        )
        self.assertEqual(result["minimum_worst_error_K"], "3.5")

    def test_supplement_cannot_win_by_decreasing_hits_on_another_panel(self):
        def compare(mae, hits):
            return {
                "frozen": {"mae_K": 2, "within_3K": 10},
                "supplemented": {"mae_K": mae, "within_3K": hits},
            }

        panels = {"bradley": compare(1.8, 10), "webbook": compare(1.9, 11), "papers": compare(2, 10)}
        self.assertTrue(all(study.screen(panels).values()))
        for key, mae in (("bradley", 1.81), ("webbook", 2), ("papers", 2.01)):
            self.assertFalse(all(study.screen(panels | {key: compare(mae, 12)}).values()))
            self.assertFalse(all(study.screen(panels | {key: compare(1, 9)}).values()))

    def test_ties_in_source_criteria_are_inclusive_and_c22_is_required(self):
        ks = [dsc.acid(i) for i in (16, 18, 20, 22)]
        labels = dict.fromkeys(ks, F(340))
        estimate = dict(zip(ks, [F(340), F(341), F(343), F(344)], strict=True))
        r = dsc.compare(labels, estimate, estimate)
        self.assertTrue(r["screen_passed"])
        self.assertEqual(r["supplemented"]["mae_K"], 2)
        self.assertEqual(r["supplemented"]["within_3K"], 3)
        self.assertFalse(dsc.compare(labels, estimate, estimate | {ks[0]: F(341)})["screen_passed"])
        with self.assertRaises(DomainError):
            dsc.compare(dict.fromkeys([dsc.acid(n) for n in (14, 16, 18, 20)], F(340)), estimate, estimate)

    def test_decisions_precede_display_rounding_on_both_screens(self):
        keys = [dsc.acid(i) for i in (16, 18, 20, 22)]
        labels = dict.fromkeys(keys, F(340))
        for step in (-1, 0, 1):
            eps = F(step, 10**18)
            outcome = dsc.compare(labels, dict.fromkeys(keys, F(342)), dict.fromkeys(keys, F(342) + eps))
            self.assertEqual(outcome["supplemented"]["mae_K"], 2.0)
            self.assertEqual(outcome["criteria"]["mae_at_most_2K"], step <= 0)
            self.assertEqual(outcome["criteria"]["mae_no_worse"], step <= 0)
            self.assertEqual(outcome["screen_passed"], step <= 0)

            def stats(before, after):
                return study.panel(
                    list(labels.items()),
                    dict.fromkeys(keys, 340 + before),
                    dict.fromkeys(keys, 340 + after),
                    4,
                )

            b = stats(F("1.63"), F("1.467") + eps)
            other = stats(F(1), F(1) + eps)
            screen = study.screen({"bradley": b, "webbook": other, "papers": other})
            self.assertEqual(screen["bradley_reduction_at_least_10pct"], step <= 0)
            self.assertEqual(screen["webbook_improved"], step < 0)
            self.assertEqual(screen["papers_no_worse"], step <= 0)


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.comparison = study.run()
        cls.endpoints = dsc.run()

    def test_preserve_the_frozen_failures_and_the_failed_pair_rule(self):
        r = self.comparison
        self.assertTrue(r["screen_passed"])
        self.assertEqual((r["target_count"], r["source_rows"], r["additional_structures"]), (20, 66, 9))
        self.assertEqual(set(r["original_misses"]), {"acid-C6", "acid-C22"})
        for row in r["original_misses"].values():
            self.assertGreater(abs(row["frozen_minus_bradley_K"]), abs(row["supplemented_minus_bradley_K"]))
            self.assertGreater(abs(row["supplemented_minus_bradley_K"]), 3)
        self.assertFalse(r["paired_gaps"]["full_screen_passed"])
        self.assertEqual([r["paired_gaps"][k]["predicted"] for k in ("base", "supplemented")], [18, 14])
        self.assertTrue(r["eligible_pairs"]["full_screen_passed"])
        self.assertEqual(r["eligible_pairs"]["common"]["rows"], 20)
        self.assertEqual(r["individual_points"]["row_verdicts"], {"all_within": 56, "none_within": 10})
        self.assertEqual(r["c22"]["point_cover_K"], ["351.15", "352.15"])
        self.assertIsNone(r["c22"]["with_ranges_cover_K"])
        self.assertEqual(F(r["c22"]["with_ranges_minimum_worst_error_K"]), F(7, 2))

    def test_both_peaks_and_the_failed_onset_remain_disjoint(self):
        r = self.endpoints
        for dataset, hits in ((r["knothe_peak"], 9), (r["robson"]["Peak"], 6), (r["robson"]["Onset"], 1)):
            self.assertEqual(dataset["supplemented"]["within_3K"], hits)
            self.assertIs(dataset["screen_passed"], hits > 1)
        self.assertAlmostEqual(r["C22_peak_minus_onset_same_grade_K"], 5.87)
        self.assertAlmostEqual(r["C22_peak_difference_between_sources_K"], 0.18)
        self.assertEqual((r["C22_confirmed_at_least_99pct"], r["matched_C22_lot_pairs"]), (0, 0))

    def test_ordinal_temperature_type_and_blend_controls_are_mandatory(self):
        k = dsc.pages(dsc.KNOTHE, 8)
        r = dsc.pages(dsc.ROBSON, 157)
        for source, page, old, reader in (
            (k, 6, "peak melting", dsc.knothe),
            (k, 8, "Chain Acid", dsc.knothe),
            (k, 8, "22:0", dsc.knothe),
            (r, 75, "2989", dsc.robson),
            (r, 157, "Onset", dsc.robson),
            (r, 157, "Stearic", dsc.robson),
            (r, 157, "eutectic mix", dsc.robson),
        ):
            altered = source | {page: source[page].replace(old, "other")}
            with self.subTest(record=old), self.assertRaises(DomainError):
                reader(altered)


def load_tests(loader, _standard, _pattern):
    suite = loader.loadTestsFromTestCase(Controls)
    if ARCHIVE:
        suite.addTests(loader.loadTestsFromTestCase(Archive))
    return suite


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", action="store_true")
    args, rest = parser.parse_known_args()
    ARCHIVE = args.archive
    unittest.main(argv=[sys.argv[0], *rest])
