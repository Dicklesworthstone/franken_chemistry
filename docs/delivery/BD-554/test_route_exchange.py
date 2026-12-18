"""Independent partition, standard state and saturation diagnostics."""

import sys
import unittest
from fractions import Fraction as F
from math import log
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_exchange as e


class TestExchange(unittest.TestCase):
    def setUp(self):
        self.x = {3: F("0.57"), 6: F("0.13")}

    def test_partition_permutation(self):
        r = e.exchange(e.control(), self.x, e.BOX)
        # Final levels are a cyclic permutation shifted by one RT.
        known = float(e.RT) * (1 + 0.5 * (0.13 - 0.57) + log(6 / 5))
        for key in ("excess_J_mol", "integration_J_mol", "partition_J_mol"):
            self.assertAlmostEqual(known, r[key], delta=1e-7)
        full = known + float(e.RT) * log(0.13 / 0.57)
        self.assertAlmostEqual(full, r["full_forward_J_mol"], places=9)
        self.assertAlmostEqual(-full, r["full_reverse_J_mol"], places=9)
        self.assertLess(full, 0)
        self.assertGreater(known, 0)
        self.assertAlmostEqual(r["density_J_mol"], float(e.RT) * log(1.2))
        self.assertEqual(r["autocorrelation_factor"], "3")

    def test_reference_and_endpoint_errors(self):
        for k, v in [
            ("standard", "concentration"),
            ("size_model", "bulk_extrapolation"),
            ("start", "unknown"),
            ("refresh", "0.0001"),
            ("origin", "observed"),
        ]:
            with self.subTest(k=k), self.assertRaises(e.DomainError):
                e.exchange(dict(e.control(), **{k: v}), self.x, e.BOX)
        for k, v in [
            ("K", "281.15"),
            ("tag", "different"),
            ("phase", "solid"),
            ("copies", 2),
            ("mol_L", "1"),
            ("energies", [1, 2]),
        ]:
            m = e.control()
            m["states"][1][k] = v
            with self.subTest(k=k), self.assertRaises(e.DomainError):
                e.exchange(m, self.x, e.BOX)
        with self.assertRaises(e.DomainError):
            e.exchange(e.control(), {3: F("0.4"), 6: F("0.0001")}, e.BOX)

    def test_sampling_failure_and_factorization(self):
        m = e.control()
        m["states"][0]["energies"] = [0, 20, 20]
        m["states"][1]["energies"] = [20, 0, 20]
        with self.assertRaisesRegex(e.DomainError, "overlap"):
            e.exchange(m, self.x, e.BOX)
        r = e.exchange(e.control(), self.x, e.BOX)
        self.assertEqual(len(r["finite_spectator_J_mol"]), 3)
        for energy in r["finite_spectator_J_mol"].values():
            self.assertAlmostEqual(energy, r["integration_J_mol"], delta=1e-7)

    def test_binary_activity_monotonicity(self):
        g = e.score.trial.liquidus.Groups([{"g": 1}, {"g": 1}], {"g": ["a", 1, 1]}, {})
        band, curvature, f = e.activity_band(g, (F(1, 10), F(1, 2)))
        self.assertAlmostEqual(curvature, 4, places=8)
        self.assertEqual(band, [float(e.RT) * log(x) for x in (0.1, 0.5)])
        self.assertAlmostEqual(f(0.25), float(e.RT) * log(0.25))
        g = e.score.trial.liquidus.Groups(
            [{"g": 2}, {"h": 2}], {"g": ["a", 1, 1], "h": ["b", 1, 1]}, {"a": {"b": 900}, "b": {"a": 900}}
        )
        with self.assertRaisesRegex(e.DomainError, "curvature"):
            e.activity_band(g, (F(1, 10), F(9, 10)))

    def test_reference_free_gap_and_threshold(self):
        bands = {"a": [-80, -60], "b": [-50, -30], "c": [-90, -20]}
        result = e.separation(bands)
        self.assertEqual(result["gap_J_mol"], 10)
        self.assertEqual(result["minimum_uniform_allowance_J_mol"], 5)
        shifted = {name: [v + 827 for v in band] for name, band in bands.items()}
        self.assertEqual(e.separation(shifted), result)
        edges = {1: (F(".2"), F(".3")), 2: (F(".33"), F(".45"))}
        functions = {1: lambda x: 2 * x, 2: lambda x: 2 * x}
        lo, hi = e.critical_dx(edges, functions)
        self.assertLessEqual(lo, 0.015)
        self.assertGreaterEqual(hi, 0.015)
        self.assertLess(hi - lo, 1e-12)
        self.assertIsNone(e.critical_dx(edges, functions, F(".01")))
        self.assertEqual(e.critical_dx({1: edges[1], 2: edges[1]}, functions), [0.0, 0.0])

    def test_reversed_species_detects_changed_gap(self):
        # One group shared by both ideal species makes gamma exactly one.
        params = {"subgroups": {"g": ["a", 1, 1]}, "interaction_K": {}}
        row = {
            "solute": e.score.KEYS[0],
            "bath_K": "293.15",
            "dx": "0",
            "solvents": {k: {"x": ["1/4", "1/2"], "activity_J_mol": [-4000, 0]} for k in ("3", "4")},
            "group_common_J_mol": None,
            "first_overlap_dx_within_0_02": [0, 0],
            "separation": {"gap_J_mol": 1},
        }
        from unittest.mock import patch

        with (
            patch.dict(e.score.trial.GROUPS, {k: {"g": 1} for k in (1, 3, 4)}),
            self.assertRaisesRegex(e.DomainError, "pairwise solvent"),
        ):
            e.verify_windows([row], params)

    def test_held_claims(self):
        r = e.compare()
        self.assertEqual(r["control_sha256"], "0f2e6e248edc351e8cc7f49ef1c8170eacbce6d610765ca67a16f0400dd36635")
        self.assertEqual(len(r["corners"]), 4)
        self.assertIsNone(r["archive"])
        self.assertTrue(r["physical_exchange"]["fix"])
        self.assertFalse(r["admitted"])
        self.assertFalse(r["grants"])


if __name__ == "__main__":
    unittest.main()
