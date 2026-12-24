#!/usr/bin/env python3
"""Unit tests for docs/delivery/BD-554/terphenyl_connectivity.py (fc-bd-001-ib43d)."""

from __future__ import annotations

import math
from pathlib import Path
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import terphenyl_connectivity as tc


class TestTerphenylConnectivity(unittest.TestCase):
    def test_exact_stoichiometry_and_bond_lengths(self) -> None:
        for iso in tc.ISOMERS:
            coords = tc.build_terphenyl_coords(iso, 55.0, 125.0)
            self.assertEqual(len(coords), 32)
            c_count = sum(1 for el, _, _ in coords if el == "C")
            h_count = sum(1 for el, _, _ in coords if el == "H")
            self.assertEqual((c_count, h_count), (18, 14))
            # Ring 0 has 6 C + 4 H = 10 atoms; each outer ring has 6 C + 5 H = 11 atoms.
            self.assertEqual(sum(1 for _, r, _ in coords if r == 0), 10)
            self.assertEqual(sum(1 for _, r, _ in coords if r == 1), 11)
            self.assertEqual(sum(1 for _, r, _ in coords if r == 2), 11)

    def test_steric_ordering_and_sasa_shielding(self) -> None:
        geom = tc.geometry_profile(probe_radii_A=(1.4,))
        s_o = geom["o-terphenyl"]["sasa_A2"]["1.4"]
        s_m = geom["m-terphenyl"]["sasa_A2"]["1.4"]
        s_p = geom["p-terphenyl"]["sasa_A2"]["1.4"]
        self.assertLess(s_o, s_m)
        self.assertLess(s_m, s_p)
        # Ortho steric crowding must reduce solvent-accessible surface area by > 3% vs para
        self.assertLess(geom["o-terphenyl"]["sasa_ratio_vs_para"]["1.4"], 0.97)
        self.assertEqual(geom["p-terphenyl"]["sasa_ratio_vs_para"]["1.4"], 1.0)

    def test_scale_q_unity_matches_unscaled_dortmund_and_equal_group_null_is_zero(self) -> None:
        # Synthetic minimal locked-shape table verifying exact mathematical identity at scale_q=1.0
        # without requiring network or quarantine/ files.
        dort = {
            "model": "dortmund",
            "subgroups": {
                "ACH": ["3", 0.5313, 0.4000],
                "AC": ["3", 0.3652, 0.1200],
                "CY-CH2": ["42", 0.7136, 0.8630],
                "CY-CH2O": ["43", 0.9183, 1.1000],
            },
            "interaction_K": {
                "3": {"42": [100.0, -0.1, 0.0], "43": [-50.0, 0.05, 0.0]},
                "42": {"3": [-20.0, 0.02, 0.0], "43": [40.0, 0.0, 0.0]},
                "43": {"3": [80.0, -0.04, 0.0], "42": [30.0, 0.0, 0.0]},
            },
        }
        orig = {
            "subgroups": {
                "ACH": ["3", 0.5313, 0.4000],
                "AC": ["3", 0.3652, 0.1200],
                "CH2": ["1", 0.6744, 0.5400],
                "CH2O": ["13", 0.9183, 0.7800],
            },
            "interaction_K": {
                "1": {"3": [61.13], "13": [251.5]},
                "3": {"1": [-11.12], "13": [32.14]},
                "13": {"1": [83.36], "3": [52.13]},
            },
        }
        # Fix Original UNIFAC dict to scalar floats as liquid_properties expects
        orig["interaction_K"] = {
            "1": {"3": 61.13, "13": 251.5},
            "3": {"1": -11.12, "13": 32.14},
            "13": {"1": 83.36, "3": 52.13},
        }
        unit = tc.transfer_properties("1,4-dioxane", "benzene", 0.01, 298.15, dort, orig, scale_q=1.0)
        for prop in ("dH_tr_kJ_mol", "dG_tr_molefrac_kJ_mol", "dG_tr_molality_kJ_mol"):
            self.assertAlmostEqual(
                unit["dortmund_sasa_3d"][prop],
                unit["dortmund_unifac"][prop],
                places=6,
                msg=f"scale_q=1.0 diverged on {prop}",
            )
        shielded = tc.transfer_properties("1,4-dioxane", "benzene", 0.01, 298.15, dort, orig, scale_q=0.95)
        # Equal-group-count comparators MUST be strictly identical (0 contrast) across isomers at matched molality
        for arm in ("ideal", "original_unifac", "dortmund_unifac"):
            self.assertEqual(unit[arm], shielded[arm])
        # 3D SASA-scaled Dortmund MUST distinguish scale_q=0.95 from scale_q=1.0
        self.assertNotEqual(
            unit["dortmund_sasa_3d"]["dH_tr_kJ_mol"],
            shielded["dortmund_sasa_3d"]["dH_tr_kJ_mol"],
        )


if __name__ == "__main__":
    unittest.main(verbosity=2)
