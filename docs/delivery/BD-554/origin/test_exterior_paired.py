"""Verify paired sensitivity with all local corners and a separately integrated grid."""

import sys
import unittest
from itertools import product
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_gas as gas
import exterior_omit as omit
import exterior_paired as paired
import gas_support as base
import score
from study import DomainError
from test_exterior_grid import direct_nodes, direct_shifts, direct_values


class Ordering(unittest.TestCase):
    def test_guard_and_rank_ties(self):
        g = paired.GUARD
        for low, high in ((-1, 0), (0, 0), (-g, g), (-3, -g), (g, 3)):
            self.assertEqual(paired.direction(low, high), "unresolved")
        self.assertEqual(paired.direction(-2, -2 * g), "negative")
        self.assertEqual(paired.direction(2 * g, 1), "positive")
        for low, high in ((0, -1), (True, 2), (-1, np.inf), (np.nan, 0)):
            self.assertRaises(DomainError, paired.direction, low, high)
        first = {"low": -2, "high": -1}
        rival = {"low": 0.1, "high": 1}
        self.assertFalse(paired.separated([first, rival], first))
        self.assertTrue(paired.separated([first, {**rival, "high": 0.9}], first))
        self.assertFalse(paired.separated([{"low": -3, "high": 1}, first], first))

    def test_reject_unsafe_corner_assumptions(self):
        field = np.zeros((9, 8))
        for method in gas.METHODS:
            self.assertGreater(paired.margin(field, field, 100, 1, method), 0)
            self.assertRaises(DomainError, paired.margin, field, field - 1, 100, 1, method)
            self.assertRaises(DomainError, paired.margin, field, field, 0, 1, method)
            self.assertRaises(DomainError, paired.margin, field, field[:, 1:], 100, 1, method)
            for j in (0, 7, -1, 1.0, True):
                self.assertRaises(DomainError, paired.margin, field, field, 100, j, method)
            large = field.copy()
            large[2, 1] = -1e5
            with self.assertRaisesRegex(DomainError, "monotonicity"):
                paired.margin(large, field, 100, 1, method)

    def test_zero_and_cancellation_of_unchanged_inputs(self):
        x = np.array([[2.44, 2.69, 2.85, 4.36, 4.95, 5.33, 6.54]])
        f = -np.ones((9, 1, x.size))
        zero = np.zeros((9, 8))
        distant = zero.copy()
        distant[:, 3:] = 0.01
        for method in gas.METHODS:
            got = paired.changes(x, f, 100, zero, distant, 1, method)
            np.testing.assert_array_equal(got, np.zeros((3, 9)))
            field = zero.copy()
            field[:, 1] = 0.2
            got = paired.changes(x, f, 100, field, distant, 1, method)
            np.testing.assert_array_equal(got[0], got[1])
            np.testing.assert_array_equal(got[2], got[1])
            self.assertTrue((got < 0).all())


class PairedArchive(unittest.TestCase):
    def test_switches_use_one_feasible_grid_for_all_rivals(self):
        import exterior_rank as ranking

        cfg, data, _ = score.hydrogen_excitation()
        knots = np.asarray(cfg["r_A"])
        weights = np.asarray(cfg["orientations"])[:, 3]
        x, dr = direct_nodes(knots, gas.R[0], gas.R[-1], 2, 21)
        stored = score.load_diagnostic(ranking.ARCHIVE)
        paired_data = score.load_diagnostic(paired.ARCHIVE)
        source = score.load_diagnostic(gas.ARCHIVE)
        full, errors = np.asarray(source["D_K"]), np.asarray(source["noise_K"])
        derived = ranking.evaluate()
        count = 0
        for (t, fields), row, prior, current in zip(
            gas.references(cfg, data), stored["rows"], paired_data["rows"], derived["rows"], strict=True
        ):
            self.assertEqual(t, row["T_K"])
            for name, (_, corrected) in base.MODELS.items():
                for method in gas.METHODS:
                    record = row[name][method]
                    original = prior[name][method]
                    self.assertEqual(record["leader_A"], original["largest_signed_at_A"])
                    lead = stored["omitted_A"].index(record["leader_A"])
                    gaps = []
                    for j, trial in enumerate(record["trials"]):
                        self.assertEqual(trial["target_A"], gas.R[j + 1])
                        edge = trial["endpoint"]
                        self.assertIn(edge, ("high", "low"))
                        offsets = np.asarray(trial["offset_thresholds"])
                        self.assertTrue(np.all(abs(offsets) <= 1))
                        self.assertEqual(np.count_nonzero(offsets), 3)
                        grid = full + offsets * errors
                        shifts = []
                        for missing in (None, *range(1, 7)):
                            keep = np.ones(8, dtype=bool)
                            if missing is not None:
                                keep[missing] = False
                            delta = direct_values(x, gas.R[keep], grid[:, keep], method == "scaled")
                            shifts.append(
                                direct_shifts(
                                    x, dr, knots, fields[corrected], weights, t, delta=delta
                                ).sum()
                            )
                        moves = np.array(shifts[1:]) - shifts[0]
                        np.testing.assert_allclose(moves, trial["changes"], rtol=0, atol=1e-11)
                        self.assertAlmostEqual(moves[j], original["omitted"][j][edge], delta=1e-11)
                        rival = max((i for i in range(6) if i != lead), key=lambda i: abs(moves[i]))
                        self.assertEqual(trial["rival_A"], gas.R[rival + 1])
                        gaps.append(abs(moves[rival]) - abs(moves[lead]))
                        self.assertAlmostEqual(trial["gap"], gaps[-1], delta=1e-11)
                        count += 1
                    self.assertEqual(record["largest_gap_at_A"], gas.R[1 + int(np.argmax(gaps))])
                    self.assertEqual(record["verdict"] == "reversed", max(gaps) > 2 * paired.GUARD)
                    self.assertEqual(record["verdict"] == "separated", original["separated"])
                    self.assertEqual(record["verdict"], current[name][method]["verdict"])
        self.assertEqual(count, 144)
        self.assertEqual(stored["tests"], derived["tests"])
        self.assertIs(stored["passed"], all(stored["tests"].values()))
        self.assertFalse(stored["admitted"] or stored["grants"] or stored["writes_to_chemdb"])

    def test_remove_columns_and_try_every_local_corner_for_each_pose(self):
        cfg, data, _ = score.hydrogen_excitation()
        knots = np.asarray(cfg["r_A"])
        weights = np.asarray(cfg["orientations"])[:, 3]
        actual = paired.evaluate()
        stored = score.load_diagnostic(paired.ARCHIVE)
        previous = score.load_diagnostic(omit.ARCHIVE)
        source = score.load_diagnostic(gas.ARCHIVE)
        full = np.asarray(source["D_K"])
        noise = np.asarray(source["noise_K"])
        checked = 0
        seen = {}
        for (t, fields), row, replay, prior in zip(
            gas.references(cfg, data), stored["rows"], actual["rows"], previous["rows"], strict=True
        ):
            self.assertEqual(row["T_K"], t)
            for name, (_, corrected) in base.MODELS.items():
                for method in gas.METHODS:
                    r = row[name][method]
                    self.assertEqual(len(r["omitted"]), 6)
                    for j, test in enumerate(r["omitted"], 1):
                        self.assertEqual(test["omit_A"], gas.R[j])
                        kept = np.arange(8) != j
                        x, dr = direct_nodes(knots, gas.R[j - 1], gas.R[j + 1], 2, 21)
                        results = []
                        for choices in product((-1, 1), repeat=3):
                            varied = full.copy()
                            varied[:, j - 1 : j + 2] += noise[:, j - 1 : j + 2] * choices

                            # Direct difference of Boltzmann factors on both grids.
                            shifts = []
                            for radii, values in ((gas.R, varied), (gas.R[kept], varied[:, kept])):
                                d = direct_values(x, radii, values, method == "scaled")
                                shifts.append(
                                    direct_shifts(x, dr, knots, fields[corrected], weights, t, delta=d)
                                )

                            change = shifts[1] - shifts[0]
                            results.append(change.sum(axis=1))
                        lo, hi = np.min(results, axis=0), np.max(results, axis=0)
                        np.testing.assert_allclose(test["pose_low"], lo, rtol=0, atol=1e-12)
                        np.testing.assert_allclose(test["pose_high"], hi, rtol=0, atol=1e-12)
                        # Corner order is (left, omitted, right). Extremizers must be (-,+,-) and (+,-,+).
                        np.testing.assert_allclose(results[2], lo, atol=1e-12, rtol=0)
                        np.testing.assert_allclose(results[5], hi, atol=1e-12, rtol=0)
                        low, high = float(lo.sum()), float(hi.sum())
                        self.assertAlmostEqual(test["low"], low, delta=1e-11)
                        self.assertAlmostEqual(test["high"], high, delta=1e-11)
                        self.assertEqual(test["sign"], paired.direction(low, high))
                        old = prior[name][method]["omitted"][j - 1]
                        self.assertLessEqual(old["low"], low + 1e-11)
                        self.assertGreaterEqual(old["high"], high - 1e-11)
                        self.assertAlmostEqual(old["signed"], test["signed"], delta=1e-11)
                        new = replay[name][method]["omitted"][j - 1]
                        for key in ("low", "signed", "high", "derivative_margin"):
                            self.assertAlmostEqual(new[key], test[key], delta=1e-11)
                        self.assertGreater(test["derivative_margin"], 0)
                        self.assertLess(test["max_quadrature_difference"], paired.GUARD / 10)
                        seen[t, name, method, test["omit_A"]] = test["sign"]
                        checked += 1
                    best = max(r["omitted"], key=lambda v: abs(v["signed"]))
                    self.assertEqual(r["largest_signed_at_A"], best["omit_A"])
                    nearest = (
                        0 if best["low"] <= 0 <= best["high"] else min(abs(best["low"]), abs(best["high"]))
                    )
                    self.assertEqual(
                        r["separated"],
                        all(
                            abs(v[key]) + 2 * paired.GUARD < nearest
                            for v in r["omitted"]
                            if v != best
                            for key in ("low", "high")
                        ),
                    )
        self.assertEqual(checked, 144)
        self.assertEqual(stored["tests"], actual["tests"])
        self.assertEqual(
            stored["passed"],
            seen[100, "native", "scaled", 3.96] == "negative"
            and seen[400, "native", "scaled", 2.7] == "positive",
        )
        self.assertTrue(stored["registered_after_scoring"] and stored["post_reveal"])
        self.assertFalse(stored["admitted"] or stored["grants"] or stored["writes_to_chemdb"])


if __name__ == "__main__":
    unittest.main()
