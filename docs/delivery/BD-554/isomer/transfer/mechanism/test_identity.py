"""Synthetic DG tests, optional replay with --work, optional RDKit checks with --structures."""

import argparse
import copy
import sys
import unittest
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import identity as dg

WORK, CHECK_STRUCTURES = None, False


def check_original(test, model, target, doc, arm, points):
    if arm.name in ("path", "transfer"):

        def direct(x):
            t, indices = dg.phase.liquidus([model[arm.name][k] for k in "DG"], [x, 1 - x])
            return t, "".join("DG"[i] for i in indices)
    else:
        if arm.name == "abstract":
            t, x = dg.diagnose.abstract(doc)["DG"]
        else:
            t = target.diagrams["DG"].eutectic
            x = dg.diagnose.compositions(doc)["DG"][0]
        direct, _ = dg.branches.kernel(model["transfer"], "DG", t, x, "joined")
    for z in points:
        exact, label = direct(z)
        estimated, solid = arm.point(z)
        test.assertAlmostEqual(estimated, exact, places=8)
        test.assertEqual(solid, label)


class Synthetic(unittest.TestCase):
    def test_mass_conversion(self):
        self.assertAlmostEqual(dg.component_fraction(0.2, "G"), 0.2)
        self.assertGreater(dg.component_fraction(0.2, "H"), 0.2)
        w = dg.weighing(0.2)
        for side, sign in (("minimum", -1), ("maximum", 1)):
            ratio = w[side + "_relative_assay"]
            self.assertAlmostEqual(dg.component_fraction(0.2, "G", ratio / 2, 0.5), 0.2 + sign * dg.DX)
        for bad in (True, 0, -1, float("inf"), float("nan")):
            with self.assertRaises(dg.audit.DomainError):
                dg.component_fraction(0.2, "G", bad)

    def test_anchor_refusal(self):
        p = dg.phase.Phase(dg.phase.Solid(146.0, 400.0, 30000.0, 75.0))
        for limits in [(0.4, 0.3), (-0.2, 0.3), (0.3, 1)]:
            with self.assertRaises(dg.audit.DomainError):
                dg.envelope({"D": p, "G": p}, [322.0, 332.0], limits)
        # The low-concentration anchor gives no convexity margin.
        with self.assertRaises(dg.audit.DomainError):
            dg.envelope({"D": p, "G": p}, [391.0, 395.0], [0.02, 0.04])

    def test_inapplicable_closed_form(self):
        no_cp = dg.phase.Phase(dg.phase.Solid(146.0, 400.0, 30000.0))
        arm = dg.Arm("path", {"D": no_cp, "G": no_cp}, 0.5, dg.ideal)
        with self.assertRaises(dg.audit.DomainError):
            arm.point(0.5)

    def test_straddle_includes_internal_minimum(self):
        p = dg.phase.Phase(dg.phase.Solid(146.0, 400.0, 30000.0, 75.0))
        arm = dg.Arm("path", {"D": p, "G": p}, 0.5, dg.ideal)
        w = arm.window(0.5)
        self.assertEqual(w["last"], ["D", "DG", "G"])
        self.assertAlmostEqual(arm.point(0.5)[0], w["K"][0])
        self.assertLess(*w["K"])
        self.assertEqual(dg.Envelope("conditioned", (arm,)).window(0.501)["last"], ["unresolved"])

    def test_gap_sign(self):
        self.assertEqual(dg.gap((4, 9), (8, 12)), -1)
        self.assertEqual(dg.gap((10, 11), (6, 7)), 3)

    def test_three_patterns_and_disallowed_reversals(self):
        ranges = {"path": [0.17, 0.17], "conditioned": [0.20, 0.21], "transfer": [0.27, 0.30]}
        result = dg.phase_pair(ranges)
        self.assertEqual(result["companion_first"], {"path": "DD", "conditioned": "GD", "transfer": "GG"})
        self.assertAlmostEqual(result["companion_xD"], 0.185)
        for replacement in ([0.22, 0.23], [0.205, 0.205]):
            with self.assertRaises(dg.audit.DomainError):
                dg.phase_pair({**ranges, "path": replacement})


class External(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        q = WORK / "quarantine"
        cls.papers = {k: dg.records.read(q, k) for k in dg.records.PINS}
        cls.doc = dg.branches.pinned_json(
            q / (dg.records.TARGET + ".json"), dg.records.PINS[dg.records.TARGET]
        )
        cls.target = cls.papers[dg.records.TARGET]
        cls.models, _ = dg.study.for_paper(cls.papers, dg.records.TARGET, dg.records.transitions(q))
        cls.data = dg.run(WORK, CHECK_STRUCTURES)

    def test_roles_disagreement_and_exposure(self):
        self.assertFalse(
            self.data["admitted"]
            or self.data["grants"]
            or self.data["independent_custody"]
            or self.data["specimen_verified"]
        )
        self.assertEqual(self.data["colour"], "Estimated")
        self.assertTrue(self.data["exposed"] and self.data["source_conflict"])
        self.assertEqual(sum(self.data["rows"].values()), 96)
        self.assertEqual(self.data["missing_in_original"], 30)
        pairs = self.data["comparisons"]
        self.assertEqual({k for k, d in pairs.items() if not d["archive_in_gap"]}, {"AP", "LP"})
        self.assertTrue(all(d["abstract_in_gap"] for d in pairs.values()))
        self.assertAlmostEqual(pairs["AP"]["complement_minus_abstract_x"], 0)
        self.assertAlmostEqual(pairs["LP"]["complement_minus_abstract_x"], -0.011)
        self.assertAlmostEqual(pairs["PS"]["archive_minus_abstract_K"], -2.9)
        self.assertAlmostEqual(pairs["DG"]["archive_minus_abstract_K"], 1.21)
        self.assertEqual(self.data["pure_G_H_gap_K"], 0)

    def test_assay_does_not_imply_liquid_composition(self):
        w = self.data["weighing"]
        self.assertFalse(w["inside_panel_band"])
        self.assertAlmostEqual(w["if_H_instead"], 0.2616262278)
        self.assertLess(w["hypothetical_active_D"][0], dg.assay.TARGETS["DG"] - dg.DX)
        self.assertGreater(w["hypothetical_active_D"][1], dg.assay.TARGETS["DG"] + dg.DX)

    def test_old_bisection_including_extrema(self):
        xs = [0.19, dg.assay.TARGETS["DG"], 0.257]
        arms = dg.design(self.models, self.target, self.doc)
        for arm in arms:
            points = [x + d for x, d in product(xs, (-0.001, 0, 0.001))]
            points.extend([0.002, 0.998, arm.switch])
            check_original(self, self.models, self.target, self.doc, arm, points)

    def test_anchor_stress_interior_and_binary_refusal(self):
        base, x = dg.diagnose.abstract(self.doc)["DG"]
        other = self.target.diagrams["DG"].eutectic
        dt, dx = dg.expanded(self.doc)
        arm = dg.sensitive(self.models, self.target, self.doc)[2]
        for a, b in product(range(5), repeat=2):
            t = base - dt + (other - base + 2 * dt) * a / 4
            z = x - dx + 2 * dx * b / 4
            original, _ = dg.branches.kernel(self.models["transfer"], "DG", t, z, "joined")
            for center, offset in product((0.19, dg.assay.TARGETS["DG"], 0.257), (-0.001, 0, 0.001)):
                temp, solid = original(center + offset)
                interval = arm.window(center)
                self.assertEqual(interval["last"], [solid])
                self.assertGreaterEqual(temp, interval["K"][0] - 1e-9)
                self.assertLessEqual(temp, interval["K"][1] + 1e-9)
        self.assertIsNone(arm.window(x)["K"])
        damaged = copy.deepcopy(self.doc)
        for group in damaged["PureOrMixtureData"]:
            if group["nPureOrMixtureDataNumber"] == 22:
                group["Property"][0]["PropPhaseID"]["ePropPhase"] = "Liquid"
        with self.assertRaises(dg.audit.DomainError):
            dg.expanded(damaged)

    def test_all_predeclared_counts(self):
        for data, counts in [
            (self.data["nominal"], (7, 112, 147)),
            (self.data["stress"]["grid"], (11, 0, 16)),
        ]:
            self.assertEqual(data["probes"], 997)
            self.assertEqual(tuple(data[k] for k in ("switch_ambiguous", "thermal", "with_phase")), counts)
        self.assertAlmostEqual(self.data["nominal"]["best_thermal"]["xD"], 0.257)
        self.assertFalse(self.data["stress"]["nominal_winner"]["thermal"])
        self.assertTrue(self.data["stress"]["original"]["with_phase"])

    def test_all_leave_one_out_switches(self):
        proposal = self.data["conditional_pair"]
        self.assertEqual(proposal["eligible"], 37)
        self.assertAlmostEqual(proposal["companion_xD"], 0.19)
        self.assertAlmostEqual(proposal["worst_clearance"], 0.014146706)
        self.assertLess(proposal["worst_clearance"], 0.017)
        self.assertEqual(self.data["omissions"]["BG"]["cause"], "no other partner")
        for omitted in (set(), {"DL"}, {"DN"}, {"DO"}, {"DT"}):
            fit = dg.recalibrate(self.papers, self.models, "D", omitted)
            p = dg.sensitive(fit, self.target, self.doc)
            for case, label in proposal["companion_first"].items():
                arm = next(c for c in p if c.name == case)
                for j, x in enumerate((proposal["companion_xD"], proposal["original_xD"])):
                    self.assertEqual(arm.window(x)["last"], [label[j]])

    def test_fixed_probes_under_donor_and_pure_changes(self):
        rows = self.data["challenge"]
        self.assertEqual(len(rows), 70)
        self.assertEqual(
            {(r["pure"], r["drop_D"], r["drop_BG_row"]) for r in rows},
            set(product(["external", "local"], [None, "DL", "DN", "DO", "DT"], [None, *range(1, 7)])),
        )
        for r in rows:
            self.assertTrue(r["retained"])
            self.assertLess(r["switches"][0], 0.189)
            self.assertGreater(r["switches"][1], dg.assay.TARGETS["DG"] + dg.DX)
            self.assertEqual(r["primary_separates"], r["pure"] == "external")
        # Check that the local path actually used the target paper's pure data.
        fitted, _ = dg.study.for_paper(
            self.papers, dg.records.TARGET, dg.records.transitions(WORK / "quarantine"), local=True
        )
        t, ranks = dg.phase.liquidus([fitted["path"][k] for k in "DG"], [0.19, 0.81])
        self.assertEqual(ranks, (0,))
        local = next(r for r in rows if r["pure"] == "local" and not r["drop_D"] and not r["drop_BG_row"])
        te, mol = dg.phase.eutectic([fitted["path"][k] for k in "DG"])
        self.assertGreater(t, te)
        self.assertNotAlmostEqual(rows[0]["switches"][0], local["switches"][0])
        self.assertAlmostEqual(mol[0], local["switches"][0])


class StructureChecks(unittest.TestCase):
    def test_wrong_connectivity_same_formula(self):
        q = WORK / "quarantine"
        docs = {k: dg.branches.pinned_json(q / (k + ".json"), dg.records.PINS[k]) for k in dg.SOURCES}
        data = dg.structures(docs)
        self.assertEqual(data["assignments"], 20)
        self.assertEqual({k: v for k, v in data["unspecified_centers"].items() if v}, {"S": 2, "H": 1})
        entries = docs[dg.records.TARGET]["Compound"]
        d, g = entries[1:3]
        self.assertEqual(d["sFormulaMolec"], g["sFormulaMolec"])
        g["sStandardInChI"] = d["sStandardInChI"]
        with self.assertRaises(dg.audit.DomainError):
            dg.structures(docs)


def load_tests(loader, _standard, _pattern):
    suite = loader.loadTestsFromTestCase(Synthetic)
    if WORK:
        suite.addTests(loader.loadTestsFromTestCase(External))
    if CHECK_STRUCTURES:
        suite.addTests(loader.loadTestsFromTestCase(StructureChecks))
    return suite


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--work", type=Path)
    cli.add_argument("--structures", action="store_true")
    args, rest = cli.parse_known_args()
    WORK, CHECK_STRUCTURES = args.work, args.structures
    if CHECK_STRUCTURES and not WORK:
        cli.error("supply --work for the structure replay")
    unittest.main(argv=[sys.argv[0], *rest])
