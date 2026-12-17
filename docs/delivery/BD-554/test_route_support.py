"""Synthetic series only. The private ThermoML study is unnecessary for these tests."""

import json
import subprocess
import sys
import unittest
from copy import deepcopy
from decimal import Decimal
from fractions import Fraction as F
from itertools import combinations, product
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_support as support
from test_lipid_trial import record
from thermal_estimates import DomainError


def groups():
    result = []
    for i in (1, 2):
        rows = [(Decimal("0.25"), 275), (Decimal("0.50"), 300)]
        g = record([i, 3], support.score.SLE, rows, "VISOBS", 101)
        g["nPureOrMixtureDataNumber"] = i
        g["PhaseID"][1]["RegNum"]["nOrgNum"] = i
        for p in g["NumValues"]:
            p["PropertyValue"][0]["CombinedUncertainty"] = {"nCombExpandUncertValue": 1}
        result.append(g)
    return result


def weighing():
    return {
        "basis": "synthetic", "support": "simultaneous_box", "unit": "g", "loss_g": "0",
        "rows": {
            "M": {"event": "m1", "value": "20", "effects": {"scale": "2", "m": "1"}},
            "T": {"event": "t1", "value": "30", "effects": {"scale": "3"}},
            "C": {"event": "c1", "value": "10", "effects": {"scale": "1"}},
        },
    }


class TestSupport(unittest.TestCase):
    def test_illustration_requires_explicit_synthetic_path(self):
        packet = support.illustration()
        self.assertIsNone(packet["doi"])
        self.assertNotEqual(packet["source_sha256"], support.score.SOURCE)
        for r in packet["regions"]:
            for bed in r["beds"].values():
                self.assertEqual(bed["source_sha256"], packet["source_sha256"])
        with self.assertRaises(DomainError):
            support.verify(packet)
        self.assertEqual(support.verify(packet, allow_synthetic=True), packet)
        packet["regions"][0]["dx"] = "0.2"
        packet["certificate_sha256"] = support.digest({k:v for k,v in packet.items() if k!="certificate_sha256"})
        with self.assertRaises(DomainError):
            support.verify(packet, allow_synthetic=True)

    def test_straddling_and_touching_temperature_intervals_do_not_support(self):
        curve = [(F(n, 10), 280 + n, 1) for n in range(1, 8)]
        info = support.saturation(({}, curve[::-1]), 284, F("0.01"))
        self.assertEqual(info["saturation_x"], ["19/100", "61/100"])
        self.assertEqual(info["anchors"]["below"]["T_K"], "282")
        self.assertEqual(info["anchors"]["above"]["T_K"], "286")
        self.assertEqual(info, support.saturation(({}, curve), 284, F("0.01")))

    def test_invalid_fraction_and_reversal(self):
        for x, t in [(1, 300), (F(1, 2), 270), (F(1, 4), 300), (F("0.99"), 300)]:
            with self.subTest(x=x, t=t), self.assertRaises(DomainError):
                support.saturation(({}, [(F(1, 4), 275, 1), (x, t, 1)]), 284, F("0.01"))
        with self.assertRaises(DomainError):
            support.residual(1, 1, "M", 1)

    def test_phase_and_coordinate_identity(self):
        for fault in ("swapped", "carrier", "extra", "composition", "pressure"):
            data = groups()
            g = data[0]
            if fault in ("swapped", "carrier"):
                g["PhaseID"][1]["RegNum"]["nOrgNum"] = 2 if fault == "swapped" else 3
            elif fault == "extra":
                g["PhaseID"].append({"ePhase": "Gas"})
            elif fault == "composition":
                g["Variable"][0]["VariableID"]["RegNum"]["nOrgNum"] = 3
            else:
                g["Constraint"][0]["nConstraintValue"] = 100
            with self.subTest(fault=fault), self.assertRaises(DomainError):
                support.branches(data)

    def test_single_unsupported_bath_refuses_joint_replay(self):
        data = groups()
        data[1]["NumValues"][1]["PropertyValue"][0]["nPropValue"] = 291
        with patch.object(support.score, "study", return_value=data), self.assertRaisesRegex(DomainError, "293.15"):
            support.replay()

    def test_fully_dissolved_vertex_and_restricted_tie_line(self):
        # At x_max = 1/2 choose n_M:n_T:n_C = 1/4:4/5:1.
        w = support.W
        charge = (w["M"] / 4, w["T"] * 4 / 5, w["C"])
        row = support.region(support.branches(groups()), [charge], "285.15", "0")
        self.assertEqual(row["strict_caps"], ["1/4", "4/5"])
        self.assertEqual(row["closure_vertices"], [
            ["0", "0"], ["1/4", "0"], ["1/4", "3/4"], ["1/5", "4/5"], ["0", "4/5"],
        ])
        self.assertLess(F(row["beds"]["M"]["full_residual_g"][1]), 0)
        self.assertIn("replacement", row["beds"]["M"]["refused_anchor"]["fix"])
        self.assertNotIn("gap_all_T_minus_all_M_g", row)
        self.assertEqual(support.membership(row, 1, 0), "unsupported")
        self.assertEqual(support.membership(row, F(1, 4), F(3, 4)), "boundary_only")
        self.assertEqual(support.membership(row, F(9, 40), F(31, 40)), "positive")
        self.assertEqual(support.membership(row, F(1, 8), 0), "positive")
        self.assertEqual(support.membership(row, 0, 0), "positive")
        with self.assertRaises(DomainError):
            support.membership(row, 1, F(1, 10**50))

    def test_equality_never_counts_as_excess(self):
        row = support.region(support.branches(groups()), [tuple(support.W.values())], "285.15", "0")
        self.assertEqual(row["beds"]["M"]["full_residual_g"][0], "0")
        self.assertEqual(row["beds"]["T"]["full_arm"], "boundary_only")
        self.assertEqual(support.membership(row, 1 - F(1, 10**50), 0), "positive")
        self.assertEqual(len(support.polygon(F(1, 4), F(1, 4))), 4)

    def test_polygon_against_pairwise_half_plane_intersections(self):
        for u, v in product((F(n, 4) for n in range(1, 6)), repeat=2):
            constraints = [(-1, 0, 0), (0, -1, 0), (1, 0, u), (0, 1, v), (1, 1, 1)]
            expected = set()
            for (p, q, r), (s, t, w) in combinations(constraints, 2):
                det = F(p * t - q * s)
                if det:
                    a, b = (r * t - q * w) / det, (p * w - r * s) / det
                    if all(i * a + j * b <= limit for i, j, limit in constraints):
                        expected.add((a, b))
            actual = [(F(x), F(y)) for x, y in support.polygon(u, v)]
            self.assertEqual(set(actual), expected)
            self.assertEqual(len(actual), len(expected))

    def test_named_affine_weighing_and_independent_species_oracle(self):
        corners, _ = support.charges(support.route_inventory.inventory(), weighing())
        self.assertEqual(set(corners), {(17, 27, 9), (19, 27, 9), (21, 33, 11), (23, 33, 11)})
        row = support.region(support.branches(groups()), corners, "285.15", "0.01")
        # Binary liquid mass from mean molecular weight, then subtract from combined charge.
        for bed, wi, k in (("M", 156269, 0), ("T", 150221, 1)):
            oracle = []
            for m in corners:
                for x in (F(24, 100), F(51, 100)):
                    mean = wi * x + 158285 * (1 - x)
                    oracle.append(m[k] + m[2] - m[2] * mean / ((1 - x) * 158285))
            self.assertEqual(row["beds"][bed]["full_residual_g"], [str(min(oracle)), str(max(oracle))])
        self.assertEqual(F(row["strict_caps"][0]), F(17 * 158285 * 49, 9 * 156269 * 51))

    def test_mass_and_solvent_loss_refusals(self):
        bad = weighing()
        bad["rows"]["M"]["event"] = "c1"
        negative = weighing()
        negative["rows"]["T"]["effects"]["scale"] = "30"
        for panel in (bad, negative, dict(weighing(), loss_g="0.001"), dict(weighing(), support="marginal")):
            with self.assertRaises(DomainError):
                support.charges(support.route_inventory.inventory(), panel)

    def test_replay_identity_and_rehashed_tampering(self):
        with (
            patch.object(support.score, "study", return_value=groups()),
            patch.object(support.score, "SOURCE", "synthetic"),
        ):
            packet = support.replay()
            self.assertEqual(support.verify(json.loads(json.dumps(packet))), packet)
            self.assertEqual(len(packet["regions"]), 6)
            self.assertTrue(packet["charge"]["weighing"]["refusal"])
            self.assertTrue(packet["physical_use"]["refusal"])
            self.assertFalse(packet["admitted"])
            self.assertEqual(packet["colour"], "Estimated")
            self.assertEqual(packet["grants"], [])
            for row in packet["regions"]:
                self.assertEqual(len(row["closure_vertices"]), 3)
                self.assertTrue(row["gap_all_T_minus_all_M_g"])
                for info in row["beds"].values():
                    self.assertEqual(info["source_sha256"], "synthetic")
                    self.assertEqual(info["full_arm"], "positive")
                    self.assertEqual(set(info["anchors"]), {"below", "above"})
            for fault in ("source", "anchor", "phase", "bath", "charge", "polygon"):
                altered = deepcopy(packet)
                row = altered["regions"][0]
                m = row["beds"]["M"]
                if fault == "source":
                    altered["source_sha256"] = "other"
                elif fault == "anchor":
                    m["anchors"]["below"]["x"] = "1/3"
                elif fault == "phase":
                    m["phase_ids"] = row["beds"]["T"]["phase_ids"]
                elif fault == "bath":
                    row["bath_K"] = "280"
                elif fault == "charge":
                    altered["inventory"]["total_carrier_g"] = "11"
                else:
                    row["strict_caps"][1] = "2"
                altered.pop("certificate_sha256")
                altered["certificate_sha256"] = support.digest(altered)
                with self.subTest(fault=fault), self.assertRaises(DomainError):
                    support.verify(altered)
            self.assertTrue(support.verify(support.replay(weighing()), weighing())["physical_use"]["refusal"])

    def test_weighing_snapshot(self):
        with patch.object(support.score, "study", return_value=groups()):
            panel = weighing()
            issued = support.replay(panel)
            panel["rows"]["M"]["effects"]["scale"] = "5"
            self.assertEqual(issued["charge"]["rows"]["M"]["effects"]["scale"], "2")
            self.assertEqual(support.verify(issued, weighing()), issued)
            with self.assertRaises(DomainError):
                support.verify(issued, panel)

    def test_qualification_checks_requested_charge_branch_and_bath(self):
        panel = weighing()
        panel["rows"]["M"].update(value="3", effects={})
        with patch.object(support.score, "study", return_value=groups()):
            packet = support.replay(panel)
            row = packet["regions"][0]
            phases = {s: info["phase_ids"] for s, info in row["beds"].items()}
            args = packet, row["bath_K"], row["dx"]
            self.assertEqual(support.qualify(*args, F(1, 8), 0, phases, panel), row)
            for a in (F(row["strict_caps"][0]), 1):
                with self.assertRaises(DomainError) as refused:
                    support.qualify(*args, a, 0, phases, panel)
                self.assertIn("replacement", refused.exception.detail["fix"])
            with self.assertRaisesRegex(DomainError, "phase"):
                support.qualify(*args, 0, 0, dict(phases, M=phases["T"]), panel)
            with self.assertRaisesRegex(DomainError, "unsupported bath"):
                support.qualify(packet, "290", row["dx"], 0, 0, phases, panel)
            with self.assertRaisesRegex(DomainError, "certificate differs"):
                support.qualify(*args, 0, 0, phases, weighing())

    def test_cli_refusals(self):
        for args in ([], ["--weighing"]):
            p = subprocess.run([sys.executable, "-IB", "-Werror", support.__file__, *args],
                               cwd=Path(__file__).parent, capture_output=True, input=b"null", timeout=15, check=False)
            self.assertEqual(p.returncode, 2, p.stderr)
            info = json.loads(p.stdout)
            self.assertEqual(info["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            self.assertTrue(info["fix"])


if __name__ == "__main__":
    unittest.main()
