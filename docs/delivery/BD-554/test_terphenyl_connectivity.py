#!/usr/bin/env python3
"""Unit tests for docs/delivery/BD-554/terphenyl_connectivity.py (fc-bd-001-ib43d)."""

from __future__ import annotations

from fractions import Fraction as F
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
        # mol/kg to mole fraction at fixed molality, in the direction benzene -> dioxane.
        ms, mr = (tc.SOLVENT_SPECS[k]["mass"] for k in ("1,4-dioxane", "benzene"))
        ratio = ms/mr * (1000 + 0.01*mr)/(1000 + 0.01*ms)
        self.assertAlmostEqual(unit["ideal"]["dG_tr_molality_kJ_mol"], tc.R*298.15/1000 * math.log(ratio), places=6)
        shielded = tc.transfer_properties("1,4-dioxane", "benzene", 0.01, 298.15, dort, orig, scale_q=0.95)
        # Equal-group-count comparators MUST be strictly identical (0 contrast) across isomers at matched molality
        for arm in ("ideal", "original_unifac", "dortmund_unifac"):
            self.assertEqual(unit[arm], shielded[arm])
        # 3D SASA-scaled Dortmund MUST distinguish scale_q=0.95 from scale_q=1.0
        self.assertNotEqual(
            unit["dortmund_sasa_3d"]["dH_tr_kJ_mol"],
            shielded["dortmund_sasa_3d"]["dH_tr_kJ_mol"],
        )


class TestMatchedTransfer(unittest.TestCase):
    def setUp(self):
        self.target = dict(solvent="1,4-dioxane", reference_solvent="benzene",
                           temperature_K=298.15, molality_mol_kg=0.01)
        self.panel = tc.example_panel()
        self.rows = self.panel["measurements"]

    def test_subtract_reference_before_scoring_every_pair(self):
        self.rows.reverse()
        transfers = tc._transfers(self.panel, self.target)
        self.assertEqual(transfers["o-terphenyl"], (F(3, 5), F(1, 500)))
        predictions = dict(o_minus_m=F(1, 2), o_minus_p=F(3, 5), m_minus_p=F(1, 10))
        result = tc._contrasts(transfers, predictions)
        self.assertEqual([r["observed"] for r in result["contrasts"]], ["1/2", "3/5", "1/10"])
        self.assertTrue(all(r["expanded_half_width"] == "1/250" for r in result["contrasts"]))
        self.assertEqual((result["correct_signs"], result["mae"], result["equal_count_mae"]), (3, "0", "2/5"))
        self.assertTrue(result["meets_numeric_rule"])

    def test_resolved_wrong_direction_blocks_two_hits_and_smaller_mean_error(self):
        self.rows[0]["value"], self.rows[2]["value"], self.rows[4]["value"] = 12, "-2.975", "4.05"
        transfers = tc._transfers(self.panel, self.target)
        predictions = dict(o_minus_m=F("1.94"), o_minus_p=F("1.95"), m_minus_p=F(".01"))
        result = tc._contrasts(transfers, predictions)
        self.assertEqual(result["correct_signs"], 2)
        self.assertLess(F(result["mae"]), F(result["equal_count_mae"]))
        self.assertTrue(result["opposite_outside_zero"])
        self.assertFalse(result["meets_numeric_rule"])
        # A band reaching zero no longer establishes opposite direction.
        self.rows[2]["expanded_uncertainty"] = "0.022"
        result = tc._contrasts(tc._transfers(self.panel, self.target), predictions)
        self.assertFalse(result["opposite_outside_zero"])
        self.assertTrue(result["meets_numeric_rule"])

    def test_direct_free_energy_uses_no_second_benzene_subtraction(self):
        panel = dict(observable="dG_tr_molality_kJ_mol", measurements=self.rows[::4])
        for row in panel["measurements"]:
            row["initial_form"] = "direct_liquid_transfer"
        transfers = tc._transfers(panel, self.target)
        # The difference is 6.6. Check the inclusive 0.50 cutoff and strict null improvement.
        def score(predicted):
            return tc._contrasts(transfers, {"o_minus_p": F(predicted)})
        self.assertTrue(score("6.1")["meets_numeric_rule"])
        self.assertFalse(score("6.099999")["meets_numeric_rule"])
        self.assertFalse(score("13.2")["meets_numeric_rule"])
        self.assertEqual(score("6.6")["contrasts"][0]["expanded_half_width"], "1/500")
        panel["measurements"][0]["value"] = 4
        self.assertEqual(tc._contrasts(tc._transfers(panel, self.target), {"o_minus_p": F(0)})["correct_signs"], 0)

    def test_equal_null_error_never_wins_and_wide_bands_cannot_erase_it(self):
        def decide(prediction, half_width):
            transfers = {"o-terphenyl": (F(1), F(half_width)), "p-terphenyl": (F(0), F(half_width))}
            return tc._contrasts(transfers, {"o_minus_p": F(prediction)})["meets_numeric_rule"]

        self.assertFalse(decide(2, "0.5"))  # The band includes both predictions, but the errors tie.
        self.assertTrue(decide("1.6", "0.3"))
        self.assertFalse(decide("1.6", "0.299999"))

    def test_the_exposed_study_cannot_be_rescored_under_a_different_citation(self):
        for citation in ("https://doi.org/10.1016%2FJ.JCT.2009.06.001", "Sugiura & Ogawa (2009)",
                         "j.jct.2009.06.001.json"):
            with self.subTest(citation=citation), self.assertRaises(tc.DomainError):
                tc._check_prior_exposure(citation)

    def test_missing_forms_do_not_become_matched_by_repetition(self):
        for label in ("UNKNOWN", "n/a", "not  reported", "?", "ｕｎｋｎｏｗｎ", "solid\u200b", "Direct_Liquid_Transfer"):
            rows = [dict(row, initial_form=label) for row in self.rows]
            with self.subTest(label=label), self.assertRaises(tc.DomainError):
                tc._transfers(dict(self.panel, measurements=rows), self.target)
        # Do not use the placeholder comparison to collapse real form names.
        rows = [dict(self.rows[0], initial_form="Solid A"), *self.rows[1:]]
        with self.assertRaisesRegex(tc.DomainError, "unmatched"):
            tc._transfers(dict(self.panel, measurements=rows), self.target)

    def test_changing_the_example_source_cannot_create_external_evidence(self):
        tc._check_provenance(self.panel)
        supplied = dict(self.panel, source="external", primary_reference="record C", custody_reference="vault A")
        tc._check_provenance(supplied)
        for field in ("primary_reference", "custody_reference"):
            with self.assertRaisesRegex(tc.DomainError, "synthetic"):
                tc._check_provenance(supplied | {field: self.panel[field]})
        for field in ("primary_reference", "rights_reference", "custody_reference", "uncertainty_basis"):
            with self.subTest(field=field), self.assertRaises(tc.DomainError):
                tc._check_provenance(supplied | {field: "N/A"})

    def test_wrapped_exposed_doi_is_still_the_same_study(self):
        for separator in (" ", "%20", "\n", "%0D%0A"):
            with self.assertRaises(tc.DomainError):
                tc._check_prior_exposure("doi:10.1016/j.jct.2009.06."+separator+"001")
        tc._check_prior_exposure("unrelated laboratory comparison 2009")

    def test_mismatched_basis_and_incomplete_pairs_refuse(self):
        for key, value in (("temperature_K", "298.150000000000000001"), ("molality_mol_kg", "0.001"),
                           ("pressure_Pa", 100000), ("initial_form", "solid B"), ("solvent", "heptane"),
                           ("expanded_uncertainty", "0"), ("replicates", True), ("value", "NaN")):
            with self.subTest(field=key), self.assertRaises(tc.DomainError):
                rows = [{**self.rows[0], key: value}, *self.rows[1:]]
                tc._transfers(dict(self.panel, measurements=rows), self.target)
        for rows in (self.rows[:2], self.rows[:-1], [self.rows[0], *self.rows[:-1]]):
            with self.assertRaises(tc.DomainError):
                tc._transfers(dict(self.panel, measurements=rows), self.target)


if __name__ == "__main__":
    unittest.main(verbosity=2)
