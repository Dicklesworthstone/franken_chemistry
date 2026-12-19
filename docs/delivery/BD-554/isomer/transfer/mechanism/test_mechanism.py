"""Synthetic identities by default. Include protected source replay with --work and --supplement."""

import argparse
import json
import sys
import unittest
from itertools import combinations
from math import log
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import audit
import excess
import phase
import records

import assay
import branches
import closure
import investigate
import stress

WORK = SUPPLEMENT = None


def example():
    return phase.Phase(phase.Solid(150.0, 370.0, 28000.0))


class Binary(unittest.TestCase):
    def test_join_and_gibbs_duhem(self):
        model = {"A": example(), "B": example()}
        for kind in ("joined", "rk"):
            pred, activity = branches.kernel(model, "AB", 344, 0.47, kind)
            self.assertEqual(pred(0.47)[1], "AB")
            for x in (0.1, 0.3, 0.6, 0.9):
                eps = 1e-6
                l, r = activity(x - eps), activity(x + eps)
                self.assertAlmostEqual((x * (r[0] - l[0]) + (1 - x) * (r[1] - l[1])) / (2 * eps), 0)
                self.assertEqual(pred(x)[1], "A" if x > 0.47 else "B")
                self.assertGreater(r[0], l[0])
                self.assertLess(r[1], l[1])
            for a, b in zip(activity(0.47 - 1e-10), activity(0.47 + 1e-10), strict=True):
                self.assertAlmostEqual(a, b)
            with self.assertRaises(audit.DomainError):
                pred(float("nan"))

    def test_ideal_limit_and_swap(self):
        a = {"A": example(), "B": phase.Phase(phase.Solid(160.0, 380.0, 22000.0))}
        te, x = phase.eutectic(list(a.values()))
        for kind in ("joined", "rk"):
            f, act = branches.kernel(a, "AB", te, x[0], kind)
            rev, _ = branches.kernel(a, "BA", te, 1 - x[0], kind)
            self.assertAlmostEqual(act(0.3)[0], log(0.3))
            self.assertAlmostEqual(f(0.31)[0], rev(0.69)[0])
            self.assertAlmostEqual(f(0.31)[0], phase.liquidus(list(a.values()), [0.31, 0.69])[0])

    def test_refuse_unstable(self):
        with self.assertRaises(audit.DomainError):
            branches.kernel({"A": example(), "B": example()}, "AB", 369.9, 0.02, "joined")

    def test_reversal_uses_own_fraction_and_both_uncertainties(self):
        rows = {("AL", 0.70, 354.0, "L"): 1.0, ("LT", 0.31, 344.0, "L"): 2.0}
        self.assertAlmostEqual(branches.reversals(rows, 0.001)["AL/LT"]["extra_K"], 3.5)
        self.assertFalse(branches.reversals(rows, 0.005))
        self.assertFalse(branches.reversals({("AL", 0.7, 333.0, "A"): 1.0, ("LT", 0.31, 344.0, "L"): 1.0}, 0))


class Ternary(unittest.TestCase):
    def test_mass_box(self):
        for w in ([40.0, 60.0], [30.0, 30.0, 40.0], [25.0] * 4):
            points = set(map(tuple, closure.vertices(w, 1)))
            self.assertEqual(len(points), {2: 2, 3: 6, 4: 6}[len(w)])
            for p in points:
                self.assertAlmostEqual(sum(p), 100)
                self.assertLessEqual(max(abs(x - y) for x, y in zip(w, p, strict=True)), 1)
        with self.assertRaises(audit.DomainError):
            list(closure.vertices([0.1, 99.9], 1))

    def test_ratio_threshold(self):
        obs = {"ANT": audit.reference("ANT", 70, [25.0, 50.0, 25.0]), "NT": audit.reference("NT", 80, [79.0, 21.0])}
        item = closure.reversal("ANT", "NT", "T", obs)
        d = item["mass_radius_pp"]
        self.assertAlmostEqual(
            closure.limits("ANT", obs["ANT"], "T", d)[0], closure.limits("NT", obs["NT"], "T", d)[1]
        )
        self.assertEqual(item["half_gap_K"], 5.0)

    def test_known_enthalpy_and_bounds(self):
        key = "ANT"
        phases = {
            k: phase.Phase(phase.Solid(records.molar_mass(k), tm, 28000.0))
            for k, tm in zip(key, (370.0, 375.0, 380.0), strict=True)
        }
        terms = {(0, 1): (0.1, 0.07), (0, 2): (-0.2, 0.05), (1, 2): (0.25, -0.08)}
        omega = {"AN": -1000.0, "AT": 1400.0, "NT": 900.0}
        obs = excess.solve(list(phases.values()), terms)
        t, x = obs["C"] + 273.15, obs["x"]
        b, anchor = {}, {}
        for i, j in combinations(range(3), 2):
            p, tb = key[i] + key[j], 351.0
            a, v = terms[i, j]
            for _ in range(15):
                ab = a + omega[p] / phase.R * (1 / tb - 1 / t), v
                b[p] = excess.solve([phases[k] for k in p], {(0, 1): ab})
                tb = b[p]["C"] + 273.15
            anchor[i, j] = ab
        fit = closure.inverse(phases, b, key, obs)
        for p, slope in omega.items():
            self.assertAlmostEqual(slope, fit["omega_J_mol"][p], places=4)
            lo, hi = fit["omega_box_J_mol"][p]
            self.assertLess(lo, slope)
            self.assertGreater(hi, slope)
        delta = sum(x[i] * x[j] * omega[key[i] + key[j]] for i, j in terms)
        mass = sum(z * records.molar_mass(k) for z, k in zip(x, key, strict=True))
        self.assertAlmostEqual(fit["implied_J_g"], (28000 + delta) / mass)
        nt = stress.nt_box(
            key, phases, anchor, b["NT"]["C"] + 273.15, stress.Box(t, t), [stress.Box(z, z) for z in x]
        )
        self.assertAlmostEqual(nt.lo, omega["NT"], places=4)
        self.assertEqual(nt.lo, nt.hi)
        with self.assertRaises(audit.DomainError):
            closure.inverse(phases, b, key, dict(obs, C=b["NT"]["C"]))

    def test_uncertain_denominator(self):
        with self.assertRaises(audit.DomainError):
            stress.Box(-1, 1).inv()
        with self.assertRaises(audit.DomainError):
            closure.fusion(phase.Phase(example().pure, ((340.0, 800.0),)), 340.0)


class Panel(unittest.TestCase):
    def setUp(self):
        self.panel = assay.blank()
        self.row = {
            "clear_K": 352.0,
            "onset_K": 340.0,
            "u_K": 0.2,
            "x": [0.2291, 0.7709],
            "u_x": 0.0001,
            "solids": "D",
            "assay": "diffraction",
            "heat_J_g": None,
            "u_heat_J_g": None,
        }
        self.panel["runs"]["DG-1"] = self.row
        self.table = {"DG": {"path": {"C": 78.85, "last": "G"}}}

    def test_wrong_phase_temperature_hit(self):
        out = assay.score(self.panel, self.table)
        r = out["runs"]["DG-1"]["comparisons"]["path"]
        self.assertTrue(r["within_3K"])
        self.assertFalse(r["phase_match"])
        self.assertEqual(out["runs"]["DG-2"]["status"], "missing")
        self.assertFalse(out["admitted"] or out["grants"] or out["custody_checked"])

    def test_ambiguity_and_off_target(self):
        self.row["assay"] = "unresolved"
        item = assay.score(self.panel, self.table)["runs"]["DG-1"]
        self.assertEqual(item["status"], "unresolved_phase")
        self.assertIsNone(item["comparisons"]["path"]["phase_match"])
        for row in (
            dict(self.row, x=[0.25, 0.75]),
            dict(self.row, u_K=True),
            dict(self.row, clear_K=float("nan")),
            dict(self.row, invariant_K=350.0),
        ):
            self.panel["runs"]["DG-1"] = row
            result = assay.score(self.panel, self.table)
            self.assertIn("refusal", result["runs"]["DG-1"])

    def test_malformed_panel(self):
        with self.assertRaises(audit.DomainError):
            assay.score({"protocol": assay.PANEL, "runs": {}}, self.table)
        with self.assertRaises(audit.DomainError):
            json.loads('{"a":1,"a":2}', object_pairs_hook=assay.unique)

    def test_heat_separate_from_phase(self):
        row = {
            "invariant_K": 350.0,
            "onset_K": 349.0,
            "u_K": 0.2,
            "x": [0.6, 0.3, 0.1],
            "u_x": 0.001,
            "solids": "LNT",
            "assay": "microscopy",
            "heat_J_g": 123.0,
            "u_heat_J_g": 3.0,
        }
        arms = {"path": {"C": 76.85, "x": [0.6, 0.3, 0.1], "ideal_fusion_J_g": 170.0}}
        out = assay.compare("LNT", row, arms)["comparisons"]["path"]
        self.assertTrue(out["within_3K"] and out["within_005"] and out["phase_match"])
        self.assertFalse(out["within_heat_uncertainty"])


class Sources(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        if WORK is None:
            raise unittest.SkipTest("requires pinned source files")
        cls.data = investigate.run(WORK, SUPPLEMENT)

    def test_recovered_result(self):
        locked = self.data["locked_extension"]
        self.assertEqual((locked["available"], locked["unscored"]), (10, ["ALT"]))
        self.assertEqual((locked["temperature_hits"], locked["composition_hits"], locked["joint_hits"]), (9, 5, 5))
        aln = locked["scores"]["ALN"]["path"]
        self.assertTrue(aln["temperature_hit"])
        self.assertFalse(aln["composition_hit"])
        self.assertFalse(self.data["independent_custody"] or self.data["admitted"] or self.data["grants"])

    def test_denominators_and_refusals(self):
        b = self.data["binary"]
        self.assertEqual(set(b["topology"]), {"archive/AP", "archive/LP", "abstract/DN"})
        self.assertEqual(set(b["refused"]["abstract_rk"]), {"OS", "ST"})
        table = b["summary"]["abstract_hybrid"]
        self.assertEqual([table[k]["hits"] for k in ("path", "transfer", "abstract_hybrid")], [379, 439, 451])
        self.assertEqual(table["abstract_hybrid"]["crystals"], 512)
        self.assertEqual({r["rows"] for r in table.values()}, {513})
        self.assertGreater(b["screens"]["je100749m"]["0.001"]["AB/AL"]["extra_K"], 4.0)

    def test_shared_interaction(self):
        grid = self.data["source_grid"]
        self.assertEqual(len(grid), 12)
        self.assertEqual(sum("refusal" in row["inverse"] for row in grid.values()), 1)
        for row in grid.values():
            self.assertEqual((row["ANT"]["side"], row["LNT"]["side"]), ("below", "above"))
            self.assertEqual(row["ANT"]["threshold_J_mol"], row["LNT"]["threshold_J_mol"])
            for k in ("ANT", "LNT"):
                self.assertGreater(row[k]["margin_J_mol"], 0)
                if "fits" in row["inverse"]:
                    self.assertFalse(row["inverse"]["fits"][k]["within_quoted_heat"])

    def test_all_slots_synthetic(self):
        table = assay.forecasts(WORK)
        self.assertEqual(table["DG"]["transfer"]["last"], "G")
        self.assertEqual(table["DG"]["conditioned_abstract"]["last"], "D")
        self.assertEqual(table["AN"]["conditioned_2015"]["last"], "N")
        self.assertEqual(table["AN"]["conditioned_2020"]["last"], "A")
        panel = assay.blank()
        for slot, case in assay.SLOTS.items():
            p, z = table[case]["path"], assay.TARGETS[case]
            row = {
                "onset_K": 320.0,
                "u_K": 0.2,
                "u_x": 0.0002,
                "assay": "diffraction",
                "solids": p.get("last", case),
                "heat_J_g": None,
                "u_heat_J_g": None,
            }
            if z is None:
                row.update(invariant_K=p["C"] + 273.15, x=p["x"])
            else:
                row.update(clear_K=p["C"] + 273.15, x=[z, 1 - z])
            panel["runs"][slot] = row
        out = assay.score(panel, table)
        self.assertEqual((out["planned"], len(out["contrasts"])), (33, 9))
        self.assertTrue(all(r["status"] == "observed" for r in out["runs"].values()))
        self.assertFalse(out["admitted"] or out["grants"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(add_help=False)
    parser.add_argument("--work", type=Path)
    parser.add_argument("--supplement", type=Path)
    args, sys.argv = parser.parse_known_args(sys.argv)
    WORK, SUPPLEMENT = args.work, args.supplement
    if (WORK is None) != (SUPPLEMENT is None):
        parser.error("pass --work and --supplement together")
    unittest.main()
