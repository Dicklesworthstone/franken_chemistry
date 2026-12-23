#!/usr/bin/env python3
"""Unit, property, metamorphic, planted-defect, catalogue-compliance, and E2E tests for FW-78.09 / FW-78.11.

Run with: python3 -IB -Werror docs/delivery/FW-78/test_comparison_checker.py -v
"""
from __future__ import annotations

import copy
from fractions import Fraction
import json
from pathlib import Path
import random
import re
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE), str(ROOT / "docs/delivery/records")]
import comparison_checker as cc  # noqa: E402
import verify_index as vi  # noqa: E402


def _synthetic_honest_design(
    merkle_root: str = "a" * 64,
    *,
    reversed_intervals: bool = False,
    support_bound: str = "144",
    evidence_basis: str = "synthetic_prospective_witnessed",
    n_groups: int = 9,
) -> dict:
    """Synthetic registered common-rule family with a frozen joint roster and proved analytical support bound."""
    roster, roster_digest = cc.make_synthetic_roster(n_groups)
    # Add an extra registered replicate specimen in dg-lab-1 and dg-lab-2 for within-group splitting tests.
    roster["specimens"]["spec-1b"] = {
        "dependence_group_id": "dg-lab-1",
        "source_cluster_id": "src-lab-1",
        "role": "evaluation_specimen",
        "aliases": ["spec-1b-alias"],
        "allowed_revisions": ["rev-1"],
    }
    roster["specimens"]["spec-2b"] = {
        "dependence_group_id": "dg-lab-2",
        "source_cluster_id": "src-lab-2",
        "role": "evaluation_specimen",
        "aliases": ["spec-2b-alias"],
        "allowed_revisions": ["rev-1"],
    }
    roster["events"]["evt-1b"] = {
        "specimen_id": "spec-1b",
        "dependence_group_id": "dg-lab-1",
        "source_cluster_id": "src-lab-1",
        "role": "evaluation_specimen",
    }
    roster["events"]["evt-2b"] = {
        "specimen_id": "spec-2b",
        "dependence_group_id": "dg-lab-2",
        "source_cluster_id": "src-lab-2",
        "role": "evaluation_specimen",
    }
    roster_digest = cc.compute_roster_digest(roster)

    narrow = {"kind": "Interval", "level": "0.90", "lo": "298", "hi": "302", "unit": "K"}
    wide = {"kind": "Interval", "level": "0.90", "lo": "290", "hi": "310", "unit": "K"}
    model_pred, ref_pred = (wide, narrow) if reversed_intervals else (narrow, wide)

    return {
        "comparison_id": "synth-family/tm::model_vs_null1",
        "method_key": "melting_onset_temperature_dsc",
        "unit": "K",
        "pressure_band": "101325_Pa",
        "protocol_id": "synth-dsc-10k-min-v1",
        "target_class": "IndependentEndpoint",
        "model_scoring_rule": "IntervalWinklerScore",
        "reference_scoring_rule": "IntervalWinklerScore",
        "loss_level": "9/10",
        "model_prediction": model_pred,
        "reference_prediction": ref_pred,
        "support_bound": support_bound,
        "alpha": "1/20",
        "bet_fraction": "3/4",
        "ebh_family_size": 1,
        "sealed_at": "2026-12-22T10:32:33Z",
        "evidence_basis": evidence_basis,
        "is_synthetic": True,
        "seal_witness": cc.make_synthetic_seal_witness(),
        "merkle_log_root": merkle_root,
        "authorization": {
            "scope": "synthetic_demonstration_only",
            "registration_id": "fw78-11-test-reg-01",
        },
        "roster": roster,
        "roster_digest": roster_digest,
        "required_conditioning_fields": ["recipe_mass_basis", "scan_rate_k_min"],
    }


def _obs(
    group: str,
    specimen: str,
    value: str = "300",
    *,
    method_key: str = "melting_onset_temperature_dsc",
    unit: str = "K",
    pressure_band: str = "101325_Pa",
    protocol_id: str = "synth-dsc-10k-min-v1",
    acquisition_ts: str = "2026-12-25T12:00:00Z",
    first_access_ts: str = "2026-12-26T12:00:00Z",
    receipt_ts: str = "2026-12-26T12:05:00Z",
    blinded_archive_witness: object = None,
    conditioning_fields_present: list[str] | None = None,
    source_file: str = "batch_a.csv",
    source_cluster_id: str | None = None,
    source_alias: str | None = None,
    event_id: str | None = None,
    revision: str | None = None,
) -> dict:
    rec: dict = {
        "dependence_group_id": group,
        "specimen_id": specimen,
        "value": value,
        "method_key": method_key,
        "unit": unit,
        "pressure_band": pressure_band,
        "protocol_id": protocol_id,
        "acquisition_ts": acquisition_ts,
        "first_access_ts": first_access_ts,
        "receipt_ts": receipt_ts,
        "conditioning_fields_present": (
            ["recipe_mass_basis", "scan_rate_k_min"]
            if conditioning_fields_present is None
            else conditioning_fields_present
        ),
        "source_file": source_file,
    }
    if blinded_archive_witness is not None:
        rec["blinded_archive_witness"] = blinded_archive_witness
    if source_cluster_id is not None:
        rec["source_cluster_id"] = source_cluster_id
    if source_alias is not None:
        rec["source_alias"] = source_alias
    if event_id is not None:
        rec["event_id"] = event_id
    if revision is not None:
        rec["revision"] = revision
    return rec


class TestFW7811ComparisonChecker(unittest.TestCase):
    def test_unit_exact_knots_support_bounds_orientations_and_zero_span(self) -> None:
        # [298, 302] vs [290, 310] K at 90% central Winkler:
        # Exact d(y) = W_ref(y) - W_model(y) at {290, 298, 300, 302, 310} K is {-144, 16, 16, 16, -144}.
        narrow = {"kind": "Interval", "level": "0.90", "lo": "298", "hi": "302", "unit": "K"}
        wide = {"kind": "Interval", "level": "0.90", "lo": "290", "hi": "310", "unit": "K"}
        expected_at = {
            Fraction(290): Fraction(-144),
            Fraction(298): Fraction(16),
            Fraction(300): Fraction(16),
            Fraction(302): Fraction(16),
            Fraction(310): Fraction(-144),
            Fraction(200): Fraction(-144),  # left tail constant
            Fraction(500): Fraction(-144),  # right tail constant
        }
        for y, want in expected_at.items():
            got = cc.score_prediction_registered(wide, "IntervalWinklerScore", y) - cc.score_prediction_registered(
                narrow, "IntervalWinklerScore", y
            )
            self.assertEqual(got, want, f"d({y}) mismatch")

        # Original synthetic bound 25 MUST be rejected BEFORE any observation arrives!
        d_25 = _synthetic_honest_design(support_bound="25")
        r_25 = cc.evaluate_registered_comparison(d_25, [], expected_merkle_root=d_25["merkle_log_root"])
        self.assertFalse(r_25["design_valid"])
        self.assertFalse(r_25["eligible_for_sequential"])
        self.assertEqual(r_25["support_bound_proof"]["knots"], ["290", "298", "302", "310"])
        self.assertEqual(r_25["support_bound_proof"]["knot_diffs"], {"290": "-144", "298": "16", "302": "16", "310": "-144"})
        self.assertEqual(r_25["support_bound_proof"]["min_diff"], "-144")
        self.assertEqual(r_25["support_bound_proof"]["max_diff"], "16")
        self.assertEqual(r_25["support_bound_proof"]["proved_min_support_bound"], "144")
        self.assertIn("FCHEM-CLM-BOUND-UNPROVEN", [r["code"] for r in r_25["refusals"]])

        # Just outside boundary (143.99) -> rejected; exact equality (144) -> accepted before any outcome!
        d_just_below = _synthetic_honest_design(support_bound="14399/100")
        r_below = cc.evaluate_registered_comparison(d_just_below, [], expected_merkle_root=d_just_below["merkle_log_root"])
        self.assertFalse(r_below["design_valid"])
        self.assertIn("FCHEM-CLM-BOUND-UNPROVEN", [r["code"] for r in r_below["refusals"]])

        d_exact = _synthetic_honest_design(support_bound="144")
        r_exact = cc.evaluate_registered_comparison(d_exact, [], expected_merkle_root=d_exact["merkle_log_root"])
        self.assertTrue(r_exact["design_valid"])
        self.assertTrue(r_exact["no_data_yet"])
        self.assertEqual(r_exact["support_bound_proof"]["margin"], "0")

        # Reversed orientation ([290, 310] vs [298, 302]): knot diffs are {144, -16, -16, 144}; bound 144 passes, 143 fails!
        d_rev = _synthetic_honest_design(reversed_intervals=True, support_bound="144")
        r_rev = cc.evaluate_registered_comparison(d_rev, [], expected_merkle_root=d_rev["merkle_log_root"])
        self.assertTrue(r_rev["design_valid"])
        self.assertEqual(r_rev["support_bound_proof"]["knot_diffs"], {"290": "144", "298": "-16", "302": "-16", "310": "144"})
        self.assertEqual(r_rev["support_bound_proof"]["min_diff"], "-16")
        self.assertEqual(r_rev["support_bound_proof"]["max_diff"], "144")
        d_rev_bad = _synthetic_honest_design(reversed_intervals=True, support_bound="143")
        r_rev_bad = cc.evaluate_registered_comparison(d_rev_bad, [], expected_merkle_root=d_rev_bad["merkle_log_root"])
        self.assertFalse(r_rev_bad["design_valid"])

        # Proved restricted observation_support [298, 302] allows bound 16, but refuses y=310 outside [298, 302] (never trims!).
        d_restr = _synthetic_honest_design(support_bound="16")
        d_restr["observation_support"] = {"min": "298", "max": "302", "proof": "synthetic://calorimeter-range-298-302K"}
        r_restr_ok = cc.evaluate_registered_comparison(d_restr, [_obs("dg-lab-1", "spec-1", "300")], expected_merkle_root=d_restr["merkle_log_root"])
        self.assertTrue(r_restr_ok["eligible_for_sequential"])
        self.assertEqual(r_restr_ok["support_bound_proof"]["proved_min_support_bound"], "16")
        r_restr_out = cc.evaluate_registered_comparison(d_restr, [_obs("dg-lab-1", "spec-1", "310")], expected_merkle_root=d_restr["merkle_log_root"])
        self.assertFalse(r_restr_out["eligible_for_sequential"])
        self.assertIn("FCHEM-CLM-BOUND-UNPROVEN", [r["code"] for r in r_restr_out["refusals"]])

        # Unproved restricted support (missing proof string) is rejected!
        d_unproved_supp = copy.deepcopy(d_restr)
        d_unproved_supp["observation_support"]["proof"] = ""
        r_unproved_supp = cc.evaluate_registered_comparison(d_unproved_supp, [], expected_merkle_root=d_unproved_supp["merkle_log_root"])
        self.assertFalse(r_unproved_supp["design_valid"])

        # Zero-span support bound (0) and degenerate zero-width prediction interval [300, 300].
        d_zero = _synthetic_honest_design(support_bound="0")
        r_zero = cc.evaluate_registered_comparison(d_zero, [_obs("dg-lab-1", "spec-1")], expected_merkle_root=d_zero["merkle_log_root"])
        self.assertFalse(r_zero["design_valid"])
        self.assertEqual(r_zero["e_value_fixed_bet"], "1")
        self.assertIn("FCHEM-CLM-BOUND-UNPROVEN", [r["code"] for r in r_zero["refusals"]])

        d_point = _synthetic_honest_design(support_bound="180")
        d_point["model_prediction"] = {"kind": "Interval", "level": "0.90", "lo": "300", "hi": "300", "unit": "K"}
        r_point = cc.evaluate_registered_comparison(d_point, [], expected_merkle_root=d_point["merkle_log_root"])
        self.assertTrue(r_point["design_valid"])
        self.assertEqual(r_point["support_bound_proof"]["proved_min_support_bound"], "180")

    def test_unit_chronology_witnesses_empty_register_aliases_and_descriptive_survival(self) -> None:
        design = _synthetic_honest_design()

        # 1. Reject 30 December acquisition with access & receipt on 26 December (impossible chronology!).
        bad_chrono = _obs(
            "dg-lab-1",
            "spec-1",
            "300",
            acquisition_ts="2026-12-30T12:00:00Z",
            first_access_ts="2026-12-26T12:00:00Z",
            receipt_ts="2026-12-26T12:05:00Z",
        )
        r_chrono = cc.evaluate_registered_comparison(design, [bad_chrono], expected_merkle_root=design["merkle_log_root"])
        self.assertFalse(r_chrono["eligible_for_sequential"])
        self.assertEqual(r_chrono["e_value_fixed_bet"], "1")
        self.assertIn("FCHEM-CLM-SEAL-AFTER-ACQUISITION", [r["code"] for r in r_chrono["refusals"]])
        self.assertEqual(len(r_chrono["descriptive_scores"]), 1)

        # 2. Reject empty group register & absent authorization.
        d_empty_grp = _synthetic_honest_design()
        d_empty_grp["roster"]["groups"] = {}
        d_empty_grp["roster_digest"] = cc.compute_roster_digest(d_empty_grp["roster"])
        r_empty = cc.evaluate_registered_comparison(d_empty_grp, [], expected_merkle_root=d_empty_grp["merkle_log_root"])
        self.assertFalse(r_empty["design_valid"])
        self.assertIn("FCHEM-GYM-PSEUDOREPLICATION", [r["code"] for r in r_empty["refusals"]])

        d_no_auth = _synthetic_honest_design()
        d_no_auth["authorization"] = {}
        r_no_auth = cc.evaluate_registered_comparison(d_no_auth, [], expected_merkle_root=d_no_auth["merkle_log_root"])
        self.assertFalse(r_no_auth["design_valid"])
        self.assertIn("FCHEM-GYM-DESIGN-INELIGIBLE", [r["code"] for r in r_no_auth["refusals"]])

        # 3. Separate unlinked allowed_specimens + registered_dependence_groups lists without joint roster -> REFUSED!
        d_legacy = _synthetic_honest_design()
        del d_legacy["roster"]
        del d_legacy["roster_digest"]
        d_legacy["allowed_specimens"] = ["spec-1"]
        d_legacy["registered_dependence_groups"] = ["dg-lab-1"]
        r_legacy = cc.evaluate_registered_comparison(d_legacy, [_obs("dg-lab-1", "spec-1")], expected_merkle_root=d_legacy["merkle_log_root"])
        self.assertFalse(r_legacy["design_valid"])
        self.assertFalse(r_legacy["eligible_for_sequential"])
        self.assertIn("FCHEM-GYM-DESIGN-INELIGIBLE", [r["code"] for r in r_legacy["refusals"]])

        # 4. Registered alias resolves cleanly to canonical specimen & group; wrong group via alias is caught!
        obs_alias_ok = _obs("dg-lab-1", "spec-alias-1", "300", source_alias="lab-src-alias-1", event_id="evt-1", revision="rev-1")
        r_alias_ok = cc.evaluate_registered_comparison(design, [obs_alias_ok], expected_merkle_root=design["merkle_log_root"])
        self.assertTrue(r_alias_ok["eligible_for_sequential"])
        self.assertEqual(r_alias_ok["distinct_dependence_groups"], 1)

        obs_alias_swap = _obs("dg-lab-2", "spec-alias-1", "300")
        r_alias_swap = cc.evaluate_registered_comparison(design, [obs_alias_swap], expected_merkle_root=design["merkle_log_root"])
        self.assertFalse(r_alias_swap["eligible_for_sequential"])
        self.assertIn("FCHEM-GYM-CLUSTER-REUSE", [r["code"] for r in r_alias_swap["refusals"]])

        # 5. Both witnessed synthetic chronology modes work when properly witnessed, and reject bare boolean True!
        # Mode A: synthetic_prospective_witnessed (acquisition > sealed_at)
        r_prosp = cc.evaluate_registered_comparison(design, [_obs("dg-lab-1", "spec-1", "300")], expected_merkle_root=design["merkle_log_root"])
        self.assertTrue(r_prosp["eligible_for_sequential"])
        self.assertTrue(r_prosp["synthetic_demonstration"])

        # Mode B: synthetic_blinded_archive_qualified (historical acquisition <= sealed_at + structured witness)
        d_ba = _synthetic_honest_design(evidence_basis="synthetic_blinded_archive_qualified")
        obs_ba_ok = _obs(
            "dg-lab-1",
            "spec-1",
            "300",
            acquisition_ts="2023-05-01T00:00:00Z",
            first_access_ts="2026-12-26T12:00:00Z",
            receipt_ts="2026-12-26T12:05:00Z",
            blinded_archive_witness=cc.make_synthetic_blinded_archive_witness(),
        )
        r_ba_ok = cc.evaluate_registered_comparison(d_ba, [obs_ba_ok], expected_merkle_root=d_ba["merkle_log_root"])
        self.assertTrue(r_ba_ok["eligible_for_sequential"])
        self.assertTrue(r_ba_ok["synthetic_demonstration"])

        # Forged boolean `blinded_archive_witness=True` MUST be refused!
        obs_ba_forged = _obs(
            "dg-lab-1",
            "spec-1",
            "300",
            acquisition_ts="2023-05-01T00:00:00Z",
            first_access_ts="2026-12-26T12:00:00Z",
            receipt_ts="2026-12-26T12:05:00Z",
            blinded_archive_witness=True,
        )
        r_ba_forged = cc.evaluate_registered_comparison(d_ba, [obs_ba_forged], expected_merkle_root=d_ba["merkle_log_root"])
        self.assertFalse(r_ba_forged["eligible_for_sequential"])
        self.assertIn("FCHEM-CLM-NO-TIME-WITNESS", [r["code"] for r in r_ba_forged["refusals"]])
        self.assertEqual(len(r_ba_forged["descriptive_scores"]), 1)

    def test_property_nine_copy_cross_group_swap_gives_no_gain_and_honest_control_progresses(self) -> None:
        # Exact FW-78.11 property test: reversed intervals ([290,310] vs [298,302]), support=144, y=310 K -> d=+144.
        design = _synthetic_honest_design(reversed_intervals=True, support_bound="144", n_groups=9)

        # 1. Same specimen repeated 9 times in its OWN frozen group dg-lab-1:
        #    Must yield 1 effective group, fixed = 7/4, zero_first = 1!
        same_group_9 = [_obs("dg-lab-1", "spec-1", "310", source_file=f"copy_{i}.csv") for i in range(1, 10)]
        r_same = cc.evaluate_registered_comparison(design, same_group_9, expected_merkle_root=design["merkle_log_root"])
        self.assertTrue(r_same["eligible_for_sequential"])
        self.assertEqual(r_same["raw_observation_count"], 9)
        self.assertEqual(r_same["distinct_dependence_groups"], 1)
        self.assertEqual(r_same["collapsed_within_group_rows"], 8)
        self.assertEqual(r_same["e_value_fixed_bet"], "7/4")
        self.assertEqual(r_same["e_value_predictable"], "1")

        # 2. Same specimen spec-1 labelled with 9 different dg-lab-1..9 labels:
        #    Contradiction prevents any update -> NO gain over one copy (refused FCHEM-GYM-CLUSTER-REUSE, e=1)!
        swapped_9 = [_obs(f"dg-lab-{i}", "spec-1", "310", source_file=f"swap_{i}.csv") for i in range(1, 10)]
        r_swap = cc.evaluate_registered_comparison(design, swapped_9, expected_merkle_root=design["merkle_log_root"])
        self.assertFalse(r_swap["eligible_for_sequential"])
        self.assertEqual(r_swap["raw_observation_count"], 9)
        self.assertEqual(r_swap["distinct_dependence_groups"], 0)
        self.assertEqual(r_swap["e_value_fixed_bet"], "1")
        self.assertEqual(r_swap["e_value_predictable"], "1")
        self.assertLessEqual(Fraction(r_swap["e_value_fixed_bet"]), Fraction(r_same["e_value_fixed_bet"]))
        self.assertLessEqual(Fraction(r_swap["e_value_predictable"]), Fraction(r_same["e_value_predictable"]))
        self.assertIn("FCHEM-GYM-CLUSTER-REUSE", [r["code"] for r in r_swap["refusals"]])

        # 3. Positive control: 9 independently registered synthetic specimens in 9 frozen groups:
        #    fixed = (7/4)^9, zero_first = (7/4)^8 (explicitly labelled Python diagnostics, NOT pinned PairwiseRace!).
        honest_9 = [_obs(f"dg-lab-{i}", f"spec-{i}", "310") for i in range(1, 10)]
        r_honest = cc.evaluate_registered_comparison(design, honest_9, expected_merkle_root=design["merkle_log_root"])
        self.assertTrue(r_honest["eligible_for_sequential"])
        self.assertEqual(r_honest["distinct_dependence_groups"], 9)
        self.assertEqual(Fraction(r_honest["e_value_fixed_bet"]), Fraction(7, 4) ** 9)
        self.assertEqual(Fraction(r_honest["e_value_predictable"]), Fraction(7, 4) ** 8)
        diag = r_honest["diagnostic_estimators"]
        self.assertFalse(diag["fixed_bet_diagnostic"]["is_pinned_rust_pairwise_race"])
        self.assertFalse(diag["zero_first_diagnostic"]["is_pinned_rust_pairwise_race"])
        self.assertEqual(diag["pinned_rust_reference"]["max_e"], cc._fraction_str(Fraction(3, 2) ** 8))
        self.assertIsNone(diag["pinned_rust_reference"]["value"])

        # 4. Metamorphic invariance: permute rows, split files, alter transport labels & aliases within clusters.
        base_2 = [_obs("dg-lab-1", "spec-1", "310"), _obs("dg-lab-2", "spec-2", "310")]
        r_base = cc.evaluate_registered_comparison(design, base_2, expected_merkle_root=design["merkle_log_root"])
        inflated = [
            _obs("dg-lab-1", "spec-1", "310", source_file="file_copy_1.csv", receipt_ts="2026-12-26T12:05:00Z"),
            _obs("dg-lab-1", "spec-alias-1", "310", source_file="file_copy_2.csv", receipt_ts="2026-12-28T09:00:00Z"),
            _obs("dg-lab-1", "spec-1b", "310", source_file="split_day3.csv", receipt_ts="2026-12-29T10:00:00Z"),
            _obs("dg-lab-2", "spec-2", "310", source_file="other_name.csv", receipt_ts="2026-12-27T11:00:00Z"),
            _obs("dg-lab-2", "spec-2b-alias", "310", source_file="split_day4.csv", receipt_ts="2026-12-30T11:00:00Z"),
        ]
        rng = random.Random(7811)
        for _ in range(10):
            shuffled = list(inflated)
            rng.shuffle(shuffled)
            got = cc.evaluate_registered_comparison(design, shuffled, expected_merkle_root=design["merkle_log_root"])
            self.assertEqual(got["distinct_dependence_groups"], r_base["distinct_dependence_groups"])
            self.assertEqual(got["e_value_fixed_bet"], r_base["e_value_fixed_bet"])
            self.assertEqual(got["e_value_predictable"], r_base["e_value_predictable"])
            self.assertGreater(got["collapsed_within_group_rows"], 0)

    def test_gate_arms_planted_defects_wis_grids_aliases_and_conflicting_repeats(self) -> None:
        base_d = _synthetic_honest_design(support_bound="144")

        # 1. Unequal QuantileGrid levels despite matching WeightedIntervalScore enum -> REFUSED!
        d_wis_bad = copy.deepcopy(base_d)
        d_wis_bad["model_scoring_rule"] = "WeightedIntervalScore"
        d_wis_bad["reference_scoring_rule"] = "WeightedIntervalScore"
        d_wis_bad.pop("loss_level", None)
        d_wis_bad["model_prediction"] = {
            "kind": "QuantileGrid",
            "levels": ["0.05", "0.25", "0.5", "0.75", "0.95"],
            "values": ["295", "298", "300", "302", "305"],
            "unit": "K",
        }
        d_wis_bad["reference_prediction"] = {
            "kind": "QuantileGrid",
            "levels": ["0.1", "0.5", "0.9"],
            "values": ["290", "300", "310"],
            "unit": "K",
        }
        r_wis_bad = cc.evaluate_registered_comparison(d_wis_bad, [_obs("dg-lab-1", "spec-1", "300")], expected_merkle_root=d_wis_bad["merkle_log_root"])
        self.assertFalse(r_wis_bad["design_valid"])
        self.assertIn("FCHEM-GYM-SCORE-REPRESENTATION", [r["code"] for r in r_wis_bad["refusals"]])

        # Matching QuantileGrid levels + proved analytical bound -> ACCEPTED!
        d_wis_ok = copy.deepcopy(d_wis_bad)
        d_wis_ok["reference_prediction"] = {
            "kind": "QuantileGrid",
            "levels": ["0.05", "0.25", "0.5", "0.75", "0.95"],
            "values": ["290", "295", "300", "305", "310"],
            "unit": "K",
        }
        r_wis_ok = cc.evaluate_registered_comparison(d_wis_ok, [_obs("dg-lab-1", "spec-1", "300")], expected_merkle_root=d_wis_ok["merkle_log_root"])
        self.assertTrue(r_wis_ok["eligible_for_sequential"])
        self.assertEqual(r_wis_ok["support_bound_proof"]["rule"], "WeightedIntervalScore")

        # 2. New unregistered source_alias -> REFUSED!
        r_new_alias = cc.evaluate_registered_comparison(
            base_d, [_obs("dg-lab-1", "spec-1", "300", source_alias="brand-new-unregistered-lab")],
            expected_merkle_root=base_d["merkle_log_root"],
        )
        self.assertFalse(r_new_alias["eligible_for_sequential"])
        self.assertIn("FCHEM-ID-SOURCE-AMBIGUOUS", [r["code"] for r in r_new_alias["refusals"]])

        # 3. Omitted specimen mapping -> REFUSED!
        d_omit = copy.deepcopy(base_d)
        del d_omit["roster"]["specimens"]["spec-1"]
        del d_omit["roster"]["events"]["evt-1"]
        d_omit["roster_digest"] = cc.compute_roster_digest(d_omit["roster"])
        r_omit = cc.evaluate_registered_comparison(d_omit, [_obs("dg-lab-1", "spec-1", "300")], expected_merkle_root=d_omit["merkle_log_root"])
        self.assertFalse(r_omit["eligible_for_sequential"])
        self.assertIn("FCHEM-ID-REFERENCE-SCOPE", [r["code"] for r in r_omit["refusals"]])

        # 4. Conflicting repeated results for the same specimen/event -> REFUSED before update!
        r_conflict = cc.evaluate_registered_comparison(
            base_d,
            [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1"), _obs("dg-lab-1", "spec-1", "305", event_id="evt-1")],
            expected_merkle_root=base_d["merkle_log_root"],
        )
        self.assertFalse(r_conflict["eligible_for_sequential"])
        self.assertEqual(r_conflict["e_value_fixed_bet"], "1")
        self.assertIn("FCHEM-ID-HISTORY-MISMATCH", [r["code"] for r in r_conflict["refusals"]])

        # 5. Tampered roster digest -> REFUSED FCHEM-GYM-SEALED-LINEAGE!
        d_tamper = copy.deepcopy(base_d)
        d_tamper["roster_digest"] = "b3:" + ("0" * 64)
        r_tamper = cc.evaluate_registered_comparison(d_tamper, [_obs("dg-lab-1", "spec-1", "300")], expected_merkle_root=d_tamper["merkle_log_root"])
        self.assertFalse(r_tamper["design_valid"])
        self.assertIn("FCHEM-GYM-SEALED-LINEAGE", [r["code"] for r in r_tamper["refusals"]])

        # 6. Original planted target/missingness/representation/lineage arms stay refused with §29.6 codes!
        for bad_obs, want_code in [
            (_obs("dg-lab-1", "spec-1", method_key="melting_peak_dsc"), "FCHEM-GYM-SCORING-TARGET"),
            (_obs("dg-lab-1", "spec-1", pressure_band="70000_Pa"), "FCHEM-GYM-SCORING-TARGET"),
            (_obs("dg-lab-1", "spec-1", unit="C"), "FCHEM-GYM-SCORING-TARGET"),
            (_obs("dg-lab-1", "spec-1", conditioning_fields_present=["recipe_mass_basis"]), "FCHEM-GYM-CENSORED-SCOPE"),
            (_obs("dg-fake", "spec-1"), "FCHEM-GYM-PSEUDOREPLICATION"),
        ]:
            res = cc.evaluate_registered_comparison(base_d, [bad_obs], expected_merkle_root=base_d["merkle_log_root"])
            self.assertFalse(res["eligible_for_sequential"])
            self.assertIn(want_code, [r["code"] for r in res["refusals"]])

    def test_catalogue_compliance_zero_uncatalogued_codes_in_code_and_register(self) -> None:
        cat = cc.load_refusal_catalogue()
        self.assertGreaterEqual(len(cat["canonical"]), 200)

        # Every FCHEM-* string literal anywhere in comparison_checker.py MUST exist in §29.6!
        src = (HERE / "comparison_checker.py").read_text(encoding="utf-8")
        tokens_in_src = sorted(set(re.findall(r"FCHEM-[A-Z0-9-]+", src)))
        self.assertTrue(tokens_in_src)
        uncat = [t for t in tokens_in_src if cc.resolve_catalogue_code(t) is None]
        self.assertEqual(uncat, [], f"Uncatalogued FCHEM codes in comparison_checker.py: {uncat}")

        # Every refusal in build_comparison_register() has catalogued code + reason + remedy + key + urgency.
        reg = cc.build_comparison_register()
        rc = reg["reconciliation"]
        self.assertEqual(rc["inventory_quantities"], 25)
        self.assertEqual(rc["triples"], 12)
        self.assertEqual(rc["direct_triples"], 10)
        self.assertEqual(rc["conditional_triples"], 2)
        self.assertEqual(rc["baseline_only_pairs"], 3)
        self.assertEqual(rc["no_forecast_quantities"], 10)
        self.assertEqual(rc["sealed_bodies"], 42)
        self.assertEqual(rc["offered_model_comparisons"], 24)
        self.assertEqual(rc["common_registered_loss_pairs"], 12)
        self.assertEqual(rc["mismatched_registered_loss_pairs"], 12)
        self.assertEqual(rc["sequential_eligible_pairs_in_sealed_42"], 0)
        self.assertEqual(rc["data_received_count"], 0)

        for comp in reg["comparisons"]:
            self.assertTrue(comp["refusals"])
            self.assertTrue(comp["eligibility_details"])
            for r in comp["refusals"]:
                self.assertIsNotNone(cc.resolve_catalogue_code(r["code"]))
                self.assertTrue(r["reason"])
                self.assertTrue(r["remedy"])
                self.assertEqual(r["comparison_key"], comp["comparison_id"])
                self.assertTrue(r["urgency"])
            for d in comp["eligibility_details"]:
                self.assertNotRegex(d["detail_kind"], r"FCHEM-")

    def test_end_to_end_immutability_cli_and_section_56_log(self) -> None:
        immut = [
            HERE / "SEAL.toml",
            HERE / "inventory.toml",
            HERE / "log/heads.tsv",
            HERE / "log/leaves.tsv",
            ROOT / "data/chemreg/leads/requests.toml",
        ]
        before = {p.name: vi.b3_file(p) for p in immut}

        with tempfile.TemporaryDirectory() as td:
            spec_out = Path(td) / "comparison_spec.toml"
            log_out = Path(td) / "fw78_11_log.jsonl"
            p_gen = subprocess.run(
                [sys.executable, "-IB", str(HERE / "comparison_checker.py"), "generate", "--out", str(spec_out)],
                capture_output=True, text=True, check=False, timeout=60,
            )
            self.assertEqual(p_gen.returncode, 0, p_gen.stdout + p_gen.stderr)

            p_chk = subprocess.run(
                [
                    sys.executable, "-IB", str(HERE / "comparison_checker.py"), "check",
                    "--spec", str(spec_out), "--log", str(log_out), "--include-synthetic", "--json",
                ],
                capture_output=True, text=True, check=False, timeout=60,
            )
            self.assertEqual(p_chk.returncode, 0, p_chk.stdout + p_chk.stderr)
            try:
                got = json.loads(p_chk.stdout)
            except json.JSONDecodeError as exc:
                self.fail(f"invalid JSON from comparison_checker.py check: {exc}\n{p_chk.stdout}")
            self.assertTrue(got["ok"])
            self.assertEqual(got["register"]["reconciliation"]["sealed_bodies"], 42)
            self.assertEqual(got["register"]["reconciliation"]["offered_model_comparisons"], 24)
            self.assertEqual(got["register"]["reconciliation"]["sequential_eligible_pairs_in_sealed_42"], 0)

            xtask = ROOT / "target/local/debug/xtask"
            if xtask.is_file():
                chk = subprocess.run([str(xtask), "check-log", str(log_out)], capture_output=True, text=True, check=False, timeout=60)
                self.assertEqual(chk.returncode, 0, chk.stdout + chk.stderr)
                self.assertIn("PASS check-log", chk.stdout)

        after = {p.name: vi.b3_file(p) for p in immut}
        self.assertEqual(before, after)


if __name__ == "__main__":
    unittest.main(verbosity=2)
