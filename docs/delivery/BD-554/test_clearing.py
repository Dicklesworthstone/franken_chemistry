"""Synthetic controls for the two masked studies. No external observations needed."""

import sys
import unittest
from hashlib import sha256
from math import exp, fsum, log, prod
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_score as score
import clearing_transfer as transfer
import clearing_trial as trial
import melt_window as mw
from test_lipid_trial import record
from thermal_estimates import DomainError


def solids():
    return {i: mw.Solid(trial.MASS[i], t, h) for i, t, h in [(1, 316, 13400), (2, 321, 17500), (3, 280, 33000)]}


class TestMask(unittest.TestCase):
    def test_coordinates_have_no_crystal_observation_or_order(self):
        a = record([1, 3], score.SLE, [(0.4, 100), (0.6, 200)], "VISOBS", 101, reverse=True)
        b = record([1, 3], score.SLE, [(0.4, 300)], "VISOBS", 101)
        expected = [[1, 3, 0.4], [1, 3, 0.4], [1, 3, 0.6]]
        self.assertEqual(score.grid([a, b]), expected)
        masked = score.masked([a, b])
        self.assertEqual(score.grid(masked), expected)
        for group in masked:
            self.assertNotIn("PhaseID", group)
            for p in group["NumValues"]:
                self.assertNotIn("PropertyValue", p)
        self.assertIn("PropertyValue", a["NumValues"][0])

    def test_wrong_method_pressure_leaks_and_revised_locks_refuse(self):
        for pressure, method in [(101, "DSC"), (100, "VISOBS")]:
            with self.assertRaises(DomainError):
                score.grid([record([1, 3], score.SLE, [(0.4, 100)], method, pressure)])
        with self.assertRaises(DomainError):
            trial.predict({"grid": [], "parameters": {}, "observed": []}, solids())
        item = {"mixture": [1, 3]}
        lock = sha256(trial.encode(item)).hexdigest()
        self.assertEqual(score.locked(item, lock), item)
        with self.assertRaises(DomainError):
            score.locked({"mixture": [2, 3]}, lock)
        with self.assertRaises(DomainError):
            trial.pure([])

    def test_transfer_minima_precede_mixture_coordinates(self):
        groups = []
        for i in range(1, 5):
            groups.extend(
                [
                    record([i], "Normal melting temperature, K", [(0, 400)], "DTA:corrimp", 101),
                    record([i], transfer.model.HEAT, [(0, 20)], "DSC", 101),
                ]
            )
        extra = record([1, 3], score.SLE, [(0.27, 380)], "DTA", 101)
        cards = transfer.pure(groups)
        self.assertEqual(cards, transfer.pure([extra, *groups]))
        expected = 1 / (1 / 400 + mw.R * log(2) / 20000)
        forecast = transfer.minima(cards)
        self.assertFalse(forecast["admitted"])
        for row in forecast["minima"]:
            self.assertAlmostEqual(row["ideal"]["K"], expected)
            self.assertEqual(row["ideal"]["x"], 0.5)
        points = transfer.curves([cards, transfer.coordinates([extra])])["points"]
        self.assertEqual(points[0]["ideal_last"], 3)
        self.assertAlmostEqual(points[0]["ideal"], 1 / (1 / 400 - mw.R * log(0.73) / 20000))
        with self.assertRaises(DomainError):
            transfer.minima([{**c, "x": 0.1} for c in cards])


class TestPhysicalChecks(unittest.TestCase):
    def test_commands_match_issued_routes_and_changed_feed_refuses(self):
        mg = dict(zip(trial.SLOTS, [51412, 1588, 35642, 11358], strict=True))
        records = trial.issued(mg)
        for mix, name in enumerate(("separate", "mix")):
            doc = (trial.HERE / f"clearing_{name}.toml").read_bytes()
            self.assertEqual(doc, trial.recipe(mg, mix).encode())
            masses, groups, _ = mw.mass_feed(records[mix])
            self.assertEqual({k: v * 1000 for k, v in masses.items()}, mg)
            self.assertEqual(len(groups), 2 - mix)
        self.assertEqual(records[0]["formulation_id"], records[1]["formulation_id"])
        self.assertNotEqual(records[0]["input"], records[1]["input"])
        with self.assertRaises(DomainError):
            trial.issued({**mg, "A_menthol": 51411})

    def test_offline_hash_reuse_never_reuses_a_report_or_a_changed_command(self):
        mg = dict(zip(trial.SLOTS, [51412, 1588, 35642, 11358], strict=True))
        trial._archived_hash.cache_clear()
        with patch.object(trial.subprocess, "run", wraps=trial.subprocess.run) as run:
            reports = trial.issued(mg)
            reports[0].clear()
            self.assertTrue(trial.issued(mg)[0]["candidate_design_id"])
            self.assertEqual(run.call_count, 2)
            with patch.object(Path, "read_bytes", return_value=b"[]"), self.assertRaisesRegex(DomainError, "reports"):
                trial.issued(mg)
            with self.assertRaisesRegex(DomainError, "command differs"):
                trial.issued({**mg, "A_menthol": 51411})
            self.assertEqual(run.call_count, 3)

    def test_design_independent_mass_and_lever_rule(self):
        cards = solids()
        choice = trial.design([[1, 3, 0.9], [2, 3, 0.8]], cards)
        self.assertEqual(choice["tested"], 61)
        mass = choice["mg"]
        self.assertEqual(sum(mass.values()), 100000)
        heat = 0
        for i, name, solvent in [(1, "A_menthol", "A_carrier"), (2, "B_thymol", "B_carrier")]:
            p = cards[i]
            x = exp(p.fusion_J_mol / mw.R * (1 / p.tm_K - 1 / max(trial.TEMPS)))
            n = mass[name] / p.g_mol - mass[solvent] / cards[3].g_mol * x / (1 - x)
            heat += p.fusion_J_mol * n / 100000
        self.assertAlmostEqual(heat, choice["warm_J_g"])
        self.assertAlmostEqual(fsum(choice["pooled_x"]), 1)
        self.assertNotIn("mix A:B", trial.recipe(mass, False))
        self.assertIn("mix A:B", trial.recipe(mass, True))
        with self.assertRaises(DomainError):
            trial.design([[1, 3, 0.999], [2, 3, 0.999]], cards)

    def test_uncertain_points_do_not_set_brackets(self):
        curve = [(0.4, 291, 0.3), (0.45, 293.2, 0.3), (0.5, 295, 0.3)]
        self.assertEqual(score.bracket(curve, 293.15, 0.01), (0.39, 0.51))
        with self.assertRaises(DomainError):
            score.bracket(curve, 290, 0)
        with self.assertRaises(DomainError):
            score.bracket([(0.7, 291, 0.1), (0.4, 295, 0.1)], 293, 0)

    def test_saturation_uses_reversed_endpoints_and_all_carrier(self):
        branches = {(i, 3): [(0.3, 291, 0.1), (0.5, 296, 0.1)] for i in (1, 2)}
        mg = dict(zip(trial.SLOTS, [40000, 10000, 35000, 15000], strict=True))
        low, high = score.solid_inventory(branches, mg, 293, 0)["total_solid_g"]
        scale = (10 * trial.MASS[1] + 15 * trial.MASS[2]) / trial.MASS[3]
        self.assertAlmostEqual(low, 75 - scale)
        self.assertAlmostEqual(high, 75 - 3 / 7 * scale)

    def test_invisible_ternary_term_has_claimed_partial_derivative(self):
        cards = solids()
        choice = trial.design([[1, 3, 0.9], [2, 3, 0.8]], cards)
        result = score.ternary_threshold(choice["mg"], cards)
        i = result["crystal"] - 1
        k = result["k_J_mol"]
        x = choice["pooled_x"]

        def extensive(n):
            return k * prod(n) / fsum(n) ** 2

        for j in range(3):
            face = x.copy()
            face[j] = 0
            self.assertEqual(extensive(face), 0)
        plus, minus = x.copy(), x.copy()
        plus[i] += 1e-6
        minus[i] -= 1e-6
        numerical = (extensive(plus) - extensive(minus)) / 2e-6
        self.assertAlmostEqual(numerical, result["margin_J_mol"], places=5)


if __name__ == "__main__":
    unittest.main()
