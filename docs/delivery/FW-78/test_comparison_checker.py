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

    def test_witness_identity_and_digest_must_be_visible_and_complete(self) -> None:
        for archive in (False, True):
            if archive:
                design = _synthetic_honest_design(evidence_basis="synthetic_blinded_archive_qualified")
                observation = _obs(
                    "dg-lab-1", "spec-1", "300",
                    acquisition_ts="2023-05-01T00:00:00Z",
                    first_access_ts="2026-12-26T12:00:00Z",
                    receipt_ts="2026-12-26T12:05:00Z",
                    blinded_archive_witness=cc.make_synthetic_blinded_archive_witness(),
                )
                witness = observation["blinded_archive_witness"]
            else:
                design = _synthetic_honest_design()
                observation = _obs("dg-lab-1", "spec-1", "300")
                witness = design["seal_witness"]

            witness["custodian_id"] = "Léa γ"
            honest = cc.evaluate_registered_comparison(design, [observation], expected_merkle_root=design["merkle_log_root"])
            self.assertTrue(honest["eligible_for_sequential"])
            self.assertEqual(honest["e_value_fixed_bet"], "13/12")
            for key, value in (
                ("witness_kind", "\u3164"),
                ("custodian_id", "\u200b"),
                ("custodian_id", "Léa γ\u034f"),
                ("evidence_ref", "\x07"),
                ("evidence_ref", witness["evidence_ref"] + "\n"),
                ("commitment_digest", witness["commitment_digest"] + "\n"),
            ):
                with self.subTest(archive=archive, field=key, value=value):
                    trial, row = copy.deepcopy((design, observation))
                    claim = row["blinded_archive_witness"] if archive else trial["seal_witness"]
                    claim[key] = value
                    result = cc.evaluate_registered_comparison(trial, [row], expected_merkle_root=trial["merkle_log_root"])
                    self.assertFalse(result["eligible_for_sequential"])
                    self.assertIn("FCHEM-CLM-NO-TIME-WITNESS", {r["code"] for r in result["refusals"]})
                    self.assertEqual(result["group_updates"], [])
                    self.assertEqual((result["e_value_fixed_bet"], result["e_value_predictable"]), ("1", "1"))
                    self.assertEqual(len(result["descriptive_scores"]), 1)

    def test_demo_markers_cannot_be_relabelled_as_real_updates(self) -> None:
        for archive in (False, True):
            basis = "blinded_archive_qualified" if archive else "prospective_witnessed"
            design = _synthetic_honest_design(evidence_basis=basis)
            design["is_synthetic"] = False
            design["authorization"]["scope"] = "comparison"
            design["seal_witness"].update(
                witness_kind="external_tsa_anchor",
                evidence_ref="fixture:seal",
                custodian_id="fixture keeper",
                synthetic=False,
            )
            if archive:
                witness = cc.make_synthetic_blinded_archive_witness()
                witness.update(witness_kind="blinded_archive_escrow", evidence_ref="fixture:release", synthetic=False)
                row = _obs(
                    "dg-lab-1", "spec-1",
                    acquisition_ts="2023-05-01T00:00:00Z",
                    first_access_ts="2026-12-26T12:00:00Z",
                    receipt_ts="2026-12-26T12:05:00Z",
                    blinded_archive_witness=witness,
                )
            else:
                row = _obs("dg-lab-1", "spec-1")

            def check(d, obs):
                return cc.evaluate_registered_comparison(d, [obs], expected_merkle_root=d["merkle_log_root"])

            control = check(design, row)
            self.assertTrue(control["eligible_for_sequential"])
            self.assertFalse(control["synthetic_demonstration"])
            self.assertEqual(control["e_value_fixed_bet"], "13/12")
            for source, key, value in (
                ("authorization", "scope", "synthetic_demonstration_only"),
                ("design", "is_synthetic", True),
                ("witness", "witness_kind", "synthetic_blinded_archive_escrow" if archive else "synthetic_time_anchor"),
                ("witness", "evidence_ref", "synthetic://fw78-11/control"),
                ("witness", "evidence_ref", "SynTHetic://fw78-11/control"),
                ("witness", "synthetic", True),
            ):
                with self.subTest(archive=archive, source=source, key=key, value=value):
                    trial, obs = copy.deepcopy((design, row))
                    claim = obs["blinded_archive_witness"] if archive else trial["seal_witness"]
                    target = {"authorization": trial["authorization"], "design": trial, "witness": claim}[source]
                    target[key] = value
                    result = check(trial, obs)
                    self.assertFalse(result["eligible_for_sequential"])
                    self.assertIn("FCHEM-CLM-SYNTHETIC-PROVENANCE", {r["code"] for r in result["refusals"]})
                    self.assertTrue(result["synthetic_demonstration"])
                    self.assertIn("Synthetic demonstration only", result["authority_ceiling"])
                    self.assertEqual(result["group_updates"], [])
                    self.assertEqual((result["e_value_fixed_bet"], result["e_value_predictable"]), ("1", "1"))
                    self.assertEqual(len(result["descriptive_scores"]), 1)

            for value in (0, 1, "false", None):
                self.assertFalse(check(dict(design, is_synthetic=value), row)["design_valid"])
            for key in ("scope", "registration_id"):
                trial = copy.deepcopy(design)
                trial["authorization"][key] = "\u3164"
                self.assertFalse(check(trial, row)["design_valid"])

    def test_negative_absolute_observations_never_earn_updates(self) -> None:
        def evaluate(unit, value):
            design = _synthetic_honest_design(reversed_intervals=True)
            design["unit"] = design["model_prediction"]["unit"] = design["reference_prediction"]["unit"] = unit
            rows = [_obs(f"dg-lab-{i}", f"spec-{i}", value, unit=unit) for i in range(1, 10)]
            return cc.evaluate_registered_comparison(design, rows)

        for unit in (
            "K", "kg/m^3", "g/cm^3", "mol/m^3", "W/(m*K)", "W/(m  K)", "W/(m\u00a0K)",
            "J/(kg*K)", "J/(kg K)", "s", "\u212a", "W/(m*\u212a)", "J/(kg \u212a)",
        ):
            with self.subTest(unit=unit):
                rejected = evaluate(unit, "-105")
                self.assertFalse(rejected["eligible_for_sequential"])
                self.assertEqual(rejected["group_updates"], [])
                self.assertEqual(rejected["e_value_fixed_bet"], "1")
                self.assertEqual(rejected["e_value_predictable"], "1")
                self.assertEqual(rejected["raw_observation_count"], 9)
                self.assertEqual(len(rejected["descriptive_scores"]), 9)
                self.assertIn("FCHEM-GYM-SCORING-TARGET", {r["code"] for r in rejected["refusals"]})
        self.assertFalse(evaluate("kg/m^3", "-1/100000000000000000000000")["eligible_for_sequential"])
        for unit in (
            "K\x07", "K\x9f", "K\u200b", "K\u202e", "K\ufeff", "J/(kg\tK)",
            "K\u034f", "K\u115f", "K\u1160", "K\u17b4", "K\u17b5", "K\u180b", "K\u180f",
            "K\u2800", "K\u3164", "K\ufe0f", "K\uffa0", "K\U000e0100", "K\U000e01ef",
            "kg/m\u034f^3",
        ):
            with self.subTest(unit=unit):
                rejected = evaluate(unit, "-105")
                self.assertFalse(rejected["design_valid"])
                self.assertFalse(rejected["eligible_for_sequential"])
                self.assertEqual(rejected["group_updates"], [])
                self.assertEqual(rejected["e_value_fixed_bet"], "1")
                self.assertEqual(rejected["e_value_predictable"], "1")
                self.assertIn("FCHEM-GYM-SCORING-TARGET", {r["code"] for r in rejected["refusals"]})
        for unit, value in (("kg/m^3", "-0.0"), ("K", "310"), ("K", "0"), ("Pa", "-105"),
                            ("J/kg", "-105"), ("°C", "-105"), ("µm", "0"), ("J/(kg K)", "0"), ("W/(m\u00a0K)", "0")):
            with self.subTest(unit=unit, value=value):
                control = evaluate(unit, value)
                self.assertEqual(control["distinct_dependence_groups"], 9)
                self.assertEqual(Fraction(control["e_value_fixed_bet"]), Fraction(7, 4) ** 9)

    def test_registration_types_and_null_support_cannot_credit_nine_groups(self) -> None:
        design = _synthetic_honest_design(support_bound="16")
        rows = [_obs(f"dg-lab-{i}", f"spec-{i}", "300") for i in range(1, 10)]

        def check_refused(candidate, expected, observations=rows):
            result = cc.evaluate_registered_comparison(candidate, observations)
            self.assertFalse(result["eligible_for_sequential"])
            self.assertEqual(result["raw_observation_count"], 9)
            self.assertEqual(result["distinct_dependence_groups"], 0)
            self.assertEqual(result["group_updates"], [])
            self.assertEqual(result["e_value_fixed_bet"], "1")
            self.assertEqual(result["e_value_predictable"], "1")
            self.assertIn(expected, {r["code"] for r in result["refusals"]})

        # A point or interval support allows 16 instead of 144 only with a visible single-line proof reference.
        check_refused(design, "FCHEM-CLM-BOUND-UNPROVEN")
        for lo, hi in (("300", "300"), ("298", "302")):
            with self.subTest(bounds=(lo, hi), proof="<missing>"):
                check_refused(dict(design, observation_support={"min": lo, "max": hi}), "FCHEM-CLM-BOUND-UNPROVEN")
            for value in (
                None,
                False,
                123,
                [],
                {},
                "",
                " ",
                "\u200b",
                "\u3164",
                "synthetic://singleton\u200b",
                " synthetic://singleton",
                "synthetic://singleton ",
                "synthetic://singleton\n",
                "line 1\nline 2",
            ):
                with self.subTest(bounds=(lo, hi), proof=value):
                    support = {"min": lo, "max": hi, "proof": value}
                    check_refused(dict(design, observation_support=support), "FCHEM-CLM-BOUND-UNPROVEN")
        for lo, hi, proof in (
            ("298", "302", "DSC range 298-302 K (Léa γ)"),
            ("300", "300", "synthetic://singleton"),
        ):
            with self.subTest(bounds=(lo, hi), proof=proof):
                design["observation_support"] = {"min": lo, "max": hi, "proof": proof}
                control = cc.evaluate_registered_comparison(design, rows)
                self.assertTrue(control["design_valid"])
                self.assertTrue(control["eligible_for_sequential"])
                self.assertEqual(control["distinct_dependence_groups"], 9)
                self.assertEqual(Fraction(control["e_value_fixed_bet"]), Fraction(7, 4) ** 9)
                self.assertEqual(Fraction(control["e_value_predictable"]), Fraction(7, 4) ** 8)

        for key in ("scope", "registration_id"):
            for value in (None, False, {}, []):
                with self.subTest(key=key, value=value):
                    auth = {**design["authorization"], key: value}
                    check_refused(dict(design, authorization=auth), "FCHEM-GYM-DESIGN-INELIGIBLE")
        for target in (None, "Unclassified", "IndirectUnderModel ", []):
            with self.subTest(target=target):
                check_refused(dict(design, target_class=target), "FCHEM-GYM-SCORING-TARGET")
        check_refused({k: v for k, v in design.items() if k != "target_class"}, "FCHEM-GYM-SCORING-TARGET")
        check_refused(dict(design, target_class="IndirectUnderModel"), "FCHEM-DATA-CIRCULAR-TARGET")
        for key in ("comparison_id", "method_key", "protocol_id", "pressure_band"):
            with self.subTest(key=key):
                check_refused({**design, key: None}, "FCHEM-GYM-DESIGN-INELIGIBLE", [{**r, key: None} for r in rows])
        for size in (False, True, None, 0, -1, "1", 1.5):
            with self.subTest(size=size):
                check_refused(dict(design, ebh_family_size=size), "FCHEM-GYM-DESIGN-INELIGIBLE")
        check_refused(dict(design, model_prediction=[]), "FCHEM-GYM-DESIGN-INELIGIBLE")
        check_refused(dict(design, reference_prediction=False), "FCHEM-GYM-NULL-MISSING")
        for fields in (None, "ab", [["scan_rate_k_min"]], {"scan_rate_k_min": False, "recipe_mass_basis": False}):
            with self.subTest(fields=fields):
                check_refused(dict(design, required_conditioning_fields=fields), "FCHEM-GYM-DESIGN-INELIGIBLE")
                check_refused(design, "FCHEM-GYM-CENSORED-SCOPE", [dict(r, conditioning_fields_present=fields) for r in rows])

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

    def test_paired_loss_fields_must_belong_to_the_registered_rule(self) -> None:
        rows = [_obs("dg-lab-1", "spec-1", "300")]
        interval = _synthetic_honest_design(n_groups=2)
        weights = {"median": "1/2", "pairs": ["1/20"], "denominator": "3/2"}
        levels = ["0.05", "0.5", "0.95"]
        grid = {"kind": "QuantileGrid", "levels": levels, "unit": "K", "weights": weights}
        wis = dict(
            interval, loss_level=None, loss_levels=levels, loss_weights=weights, support_bound="3",
            model_scoring_rule="WeightedIntervalScore", reference_scoring_rule="WeightedIntervalScore",
            model_prediction={**grid, "values": ["295", "300", "305"]},
            reference_prediction={**grid, "values": ["290", "300", "310"]},
        )
        interval.update(loss_levels=None, loss_weights=None)
        interval["model_prediction"]["weights"] = None
        for good in (interval, wis):
            control = cc.evaluate_registered_comparison(good, rows)
            self.assertTrue(control["eligible_for_sequential"])
            self.assertEqual(control["e_value_fixed_bet"], "13/12")

        # With two parts median to one part interval score, a 10-unit width
        # contributes 10/3 at the median. Omitted normalization sums the weights.
        custom = {"median": "2", "pairs": ["1"]}
        paired = dict(
            wis, support_bound="30", loss_weights={**custom, "denominator": "3"},
            model_prediction={**wis["model_prediction"], "weights": custom},
            reference_prediction={**wis["reference_prediction"], "weights": custom},
        )
        control = cc.evaluate_registered_comparison(paired, rows)
        self.assertTrue(control["eligible_for_sequential"])
        self.assertEqual(control["e_value_fixed_bet"], "13/12")
        described = control["descriptive_scores"][0]
        self.assertEqual(described["model_registered_score"], "10/3")
        self.assertEqual(described["reference_registered_score"], "20/3")

        for case, design, arm in (
            ("interval levels", dict(interval, loss_levels=levels), None),
            ("interval weights", dict(interval, loss_weights=weights), None),
            ("grid coverage", dict(wis, loss_level="9/10"), None),
            ("weighted model", interval, "model"),
            ("weighted reference", interval, "reference"),
        ):
            with self.subTest(case=case):
                bad = copy.deepcopy(design)
                if arm:
                    bad[f"{arm}_prediction"]["weights"] = weights
                result = cc.evaluate_registered_comparison(bad, rows)
                self.assertFalse(result["design_valid"])
                self.assertFalse(result["eligible_for_sequential"])
                self.assertIn("FCHEM-GYM-SCORE-REPRESENTATION", {r["code"] for r in result["refusals"]})
                self.assertEqual(result["group_updates"], [])
                self.assertEqual((result["e_value_fixed_bet"], result["e_value_predictable"]), ("1", "1"))
                described = result["descriptive_scores"][0]
                for side in ("model", "reference"):
                    self.assertEqual(f"{side}_registered_score" in described, side != arm)

    def test_malformed_score_inputs_refuse_without_losing_valid_descriptions(self) -> None:
        rows = [_obs("dg-lab-1", "spec-1", "300")]

        def refused(design, code="FCHEM-GYM-SCORE-REPRESENTATION", *, has_scores=True):
            result = cc.evaluate_registered_comparison(design, rows)
            self.assertFalse(result["design_valid"])
            self.assertFalse(result["eligible_for_sequential"])
            self.assertIn(code, {r["code"] for r in result["refusals"]})
            self.assertEqual(result["raw_observation_count"], 1)
            self.assertEqual(result["distinct_dependence_groups"], 0)
            self.assertEqual(result["group_updates"], [])
            self.assertEqual((result["e_value_fixed_bet"], result["e_value_predictable"]), ("1", "1"))
            if not has_scores:
                self.assertEqual(result["descriptive_scores"], [])
                return {}
            self.assertEqual(len(result["descriptive_scores"]), 1)
            return result["descriptive_scores"][0]

        base = _synthetic_honest_design(n_groups=2)
        control = cc.evaluate_registered_comparison(base, rows)
        self.assertEqual(control["e_value_fixed_bet"], "13/12")
        for arm, sibling in (("model", "reference"), ("reference", "model")):
            for key in ("lo", "hi", "level"):
                with self.subTest(arm=arm, missing=key):
                    design = copy.deepcopy(base)
                    design[f"{arm}_prediction"].pop(key)
                    desc = refused(design)
                    self.assertNotIn(f"{arm}_registered_score", desc)
                    score = f"{sibling}_registered_score"
                    self.assertEqual(desc[score], control["descriptive_scores"][0][score])

        grid = {"kind": "QuantileGrid", "levels": ["0.05", "0.5", "0.95"], "unit": "K"}
        base.pop("loss_level")
        base.update(
            model_scoring_rule="WeightedIntervalScore",
            reference_scoring_rule="WeightedIntervalScore",
            model_prediction={**grid, "values": ["295", "300", "305"]},
            reference_prediction={**grid, "values": ["290", "300", "310"]},
            support_bound="3",
            loss_levels=grid["levels"],
            loss_weights={"median": "1/2", "pairs": ["1/20"], "denominator": "3/2"},
        )
        control = cc.evaluate_registered_comparison(base, rows)
        self.assertEqual(control["e_value_fixed_bet"], "13/12")
        for field, values in (
            ("loss_levels", (7, "0.5", {"0.05": 0, "0.5": 0, "0.95": 0}, ["0.05", "bad", "0.95"])),
            ("loss_weights", ([], {}, {"median": "0", "pairs": ["1/20"]}, {"median": "1/2", "pairs": []},
                              {**base["loss_weights"], "denominator": "0"})),
        ):
            for value in values:
                with self.subTest(field=field, value=value):
                    self.assertEqual(refused({**base, field: value}), control["descriptive_scores"][0])
        for invalid in ({"loss_levels": ["0.05", "NaN", "0.95"]},
                        {"loss_weights": {**base["loss_weights"], "pairs": ["inf"]}}):
            desc = refused({**base, **invalid}, "FCHEM-NUM-NONFINITE")
            self.assertEqual(desc, control["descriptive_scores"][0])

        # A typo would otherwise normalize by 1/2 + 1/20, yielding
        # 10/11 instead of 1/3 for the model at the same observation.
        typo = {"median": "1/2", "pairs": ["1/20"], "denom": "3/2"}
        for key in ("loss_weights", "model_prediction", "reference_prediction", "all"):
            with self.subTest(unknown_weight_key=key):
                bad = copy.deepcopy(base)
                if key in ("all", "loss_weights"):
                    bad["loss_weights"] = typo if key == "all" else {**base[key], "scale": "1"}
                for arm in ("model_prediction", "reference_prediction"):
                    if key in ("all", arm):
                        bad[arm]["weights"] = typo
                bad["support_bound"] = "9"
                desc = refused(bad, has_scores=key != "all")
                for arm in ("model", "reference"):
                    field = f"{arm}_registered_score"
                    if key in ("all", f"{arm}_prediction"):
                        self.assertNotIn(field, desc)
                    else:
                        self.assertEqual(desc[field], control["descriptive_scores"][0][field])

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

    def test_duplicate_event_identity_and_lawful_repeated_measurements(self) -> None:
        # Reversed [290, 310] vs [298, 302] K, support_bound=144, bet=3/4:
        # d(303.5) = +14, d(298) = -16, d(310) = +144.
        d = _synthetic_honest_design(reversed_intervals=True, support_bound="144", n_groups=2)

        # 1. Conflicting repeat hidden by omitting event_id on one row -> REFUSED (in both orders!).
        conflict_pair = [
            _obs("dg-lab-1", "spec-1", "298", event_id="evt-1"),
            _obs("dg-lab-1", "spec-1", "310"),
        ]
        for rows in (conflict_pair, list(reversed(conflict_pair))):
            r_conf = cc.evaluate_registered_comparison(d, rows, expected_merkle_root=d["merkle_log_root"])
            self.assertFalse(r_conf["eligible_for_sequential"])
            self.assertEqual(r_conf["e_value_fixed_bet"], "1")
            codes = {r["code"] for r in r_conf["refusals"]}
            self.assertIn("FCHEM-ID-SOURCE-AMBIGUOUS", codes)
            self.assertIn("FCHEM-ID-HISTORY-MISMATCH", codes)

        # 2. Same-value duplicate omitting event_id must NOT double-weight spec-1 to flip loss (-1) into win (+4)!
        honest_two = [
            _obs("dg-lab-1", "spec-1", "303.5", event_id="evt-1"),
            _obs("dg-lab-1", "spec-1b", "298", event_id="evt-1b"),
        ]
        r_honest_two = cc.evaluate_registered_comparison(d, honest_two, expected_merkle_root=d["merkle_log_root"])
        self.assertTrue(r_honest_two["eligible_for_sequential"])
        self.assertEqual(r_honest_two["group_updates"][0]["group_mean_diff"], "-1")
        self.assertEqual(r_honest_two["e_value_fixed_bet"], "191/192")

        r_mixed_dup = cc.evaluate_registered_comparison(
            d,
            honest_two + [_obs("dg-lab-1", "spec-1", "303.5")],
            expected_merkle_root=d["merkle_log_root"],
        )
        self.assertFalse(r_mixed_dup["eligible_for_sequential"])
        self.assertEqual(r_mixed_dup["e_value_fixed_bet"], "1")
        self.assertIn("FCHEM-ID-SOURCE-AMBIGUOUS", [r["code"] for r in r_mixed_dup["refusals"]])

        # 3. Omitting roster.events must NOT permit fabricated event_ids to bypass dedup or conflict checks!
        d_no_ev = copy.deepcopy(d)
        del d_no_ev["roster"]["events"]
        d_no_ev["roster_digest"] = cc.compute_roster_digest(d_no_ev["roster"])
        spam_obs = [_obs("dg-lab-1", "spec-1", "303.5", event_id=f"rep-{k}") for k in range(1, 6)] + [
            _obs("dg-lab-1", "spec-1b", "298", event_id="rep-b")
        ]
        r_spam = cc.evaluate_registered_comparison(d_no_ev, spam_obs, expected_merkle_root=d_no_ev["merkle_log_root"])
        self.assertFalse(r_spam["eligible_for_sequential"])
        self.assertEqual(r_spam["e_value_fixed_bet"], "1")
        self.assertIn("FCHEM-ID-SOURCE-AMBIGUOUS", [r["code"] for r in r_spam["refusals"]])

        # Honest control without roster.events: untagged readings + alias reprint still deduplicate cleanly!
        r_no_ev_ok = cc.evaluate_registered_comparison(
            d_no_ev,
            [
                _obs("dg-lab-1", "spec-1", "303.5", source_file="f1.csv"),
                _obs("dg-lab-1", "spec-alias-1", "303.5", source_file="f2.csv"),
                _obs("dg-lab-1", "spec-1b", "298", source_file="f3.csv"),
            ],
            expected_merkle_root=d_no_ev["merkle_log_root"],
        )
        self.assertTrue(r_no_ev_ok["eligible_for_sequential"])
        self.assertEqual(r_no_ev_ok["distinct_dependence_groups"], 1)
        self.assertEqual(r_no_ev_ok["group_updates"][0]["unique_readings_in_group"], 2)
        self.assertEqual(r_no_ev_ok["group_updates"][0]["group_mean_diff"], "-1")
        self.assertEqual(r_no_ev_ok["e_value_fixed_bet"], "191/192")

        # 4. Lawful repeated measurements: two pre-registered replicate events on ONE specimen in ONE group.
        d_rep = copy.deepcopy(d)
        d_rep["roster"]["events"]["evt-1-rep2"] = {
            "specimen_id": "spec-1",
            "dependence_group_id": "dg-lab-1",
            "source_cluster_id": "src-lab-1",
            "role": "evaluation_specimen",
        }
        d_rep["roster_digest"] = cc.compute_roster_digest(d_rep["roster"])
        lawful_reps = [
            _obs("dg-lab-1", "spec-1", "303.5", event_id="evt-1", source_file="run1.csv"),
            _obs("dg-lab-1", "spec-alias-1", "303.5", event_id="evt-1", source_file="run1_reprint.csv"),
            _obs("dg-lab-1", "spec-1", "298", event_id="evt-1-rep2", source_file="run2.csv"),
        ]
        r_lawful = cc.evaluate_registered_comparison(d_rep, lawful_reps, expected_merkle_root=d_rep["merkle_log_root"])
        self.assertTrue(r_lawful["eligible_for_sequential"])
        self.assertEqual(r_lawful["distinct_dependence_groups"], 1)
        self.assertEqual(r_lawful["group_updates"][0]["raw_rows_in_group"], 3)
        self.assertEqual(r_lawful["group_updates"][0]["unique_readings_in_group"], 2)
        self.assertEqual(r_lawful["group_updates"][0]["group_mean_diff"], "-1")
        self.assertEqual(r_lawful["e_value_fixed_bet"], "191/192")
        self.assertEqual(r_lawful["e_value_predictable"], "1")

        # Omitting event_id on a multi-event specimen is ambiguous -> REFUSED!
        r_omit_multi = cc.evaluate_registered_comparison(
            d_rep,
            [_obs("dg-lab-1", "spec-1", "303.5")],
            expected_merkle_root=d_rep["merkle_log_root"],
        )
        self.assertFalse(r_omit_multi["eligible_for_sequential"])
        self.assertIn("FCHEM-ID-SOURCE-AMBIGUOUS", [r["code"] for r in r_omit_multi["refusals"]])

        # Conflicting repeat on the same registered event via registered alias -> REFUSED!
        r_alias_conf = cc.evaluate_registered_comparison(
            d_rep,
            [
                _obs("dg-lab-1", "spec-1", "303.5", event_id="evt-1"),
                _obs("dg-lab-1", "spec-alias-1", "298", event_id="evt-1"),
            ],
            expected_merkle_root=d_rep["merkle_log_root"],
        )
        self.assertFalse(r_alias_conf["eligible_for_sequential"])
        self.assertIn("FCHEM-ID-HISTORY-MISMATCH", [r["code"] for r in r_alias_conf["refusals"]])

        # Padded specimen_id / event_id in observations or frozen roster -> REFUSED!
        for bad_obs in (
            _obs("dg-lab-1", "spec-1 ", "303.5", event_id="evt-1"),
            _obs("dg-lab-1", "spec-1", "303.5", event_id="evt-1 "),
        ):
            r_pad = cc.evaluate_registered_comparison(d, [bad_obs], expected_merkle_root=d["merkle_log_root"])
            self.assertFalse(r_pad["eligible_for_sequential"])
            self.assertIn("FCHEM-ID-SOURCE-AMBIGUOUS", [r["code"] for r in r_pad["refusals"]])

        d_pad_roster = copy.deepcopy(d)
        d_pad_roster["roster"]["specimens"][" spec-1 "] = copy.deepcopy(d_pad_roster["roster"]["specimens"]["spec-1"])
        d_pad_roster["roster_digest"] = cc.compute_roster_digest(d_pad_roster["roster"])
        r_pad_roster = cc.evaluate_registered_comparison(d_pad_roster, [], expected_merkle_root=d_pad_roster["merkle_log_root"])
        self.assertFalse(r_pad_roster["design_valid"])
        self.assertIn("FCHEM-ID-SOURCE-AMBIGUOUS", [r["code"] for r in r_pad_roster["refusals"]])

    def test_invisible_roster_ids_cannot_clone_groups_or_inflate_events(self) -> None:
        # Reversed [290, 310] vs [298, 302] K, support_bound=144, bet=3/4:
        # d(303.5) = +14, d(298) = -16, d(310) = +144.
        d = _synthetic_honest_design(reversed_intervals=True, support_bound="144", n_groups=2)

        # 1. Honest single-group control vs cloned zero-width group with recomputed seals.
        honest_one = [_obs("dg-lab-1", "spec-1", "310", event_id="evt-1")]
        r_one = cc.evaluate_registered_comparison(d, honest_one, expected_merkle_root=d["merkle_log_root"])
        self.assertTrue(r_one["design_valid"])
        self.assertTrue(r_one["eligible_for_sequential"])
        self.assertEqual(r_one["distinct_dependence_groups"], 1)
        self.assertEqual((r_one["e_value_fixed_bet"], r_one["e_value_predictable"]), ("7/4", "1"))

        d_clone = copy.deepcopy(d)
        d_clone["roster"]["groups"]["dg-lab-1\u200b"] = {
            "source_cluster_id": "src-lab-1\u200b",
            "release_order_rank": 3,
            "weight": "1",
            "expected_events": ["evt-1\u200b"],
        }
        d_clone["roster"]["specimens"]["spec-1\u200b"] = {
            "dependence_group_id": "dg-lab-1\u200b",
            "source_cluster_id": "src-lab-1\u200b",
            "role": "evaluation_specimen",
            "aliases": [],
            "allowed_revisions": ["rev-1"],
        }
        d_clone["roster"]["events"]["evt-1\u200b"] = {
            "specimen_id": "spec-1\u200b",
            "dependence_group_id": "dg-lab-1\u200b",
            "source_cluster_id": "src-lab-1\u200b",
            "role": "evaluation_specimen",
        }
        d_clone["roster_digest"] = cc.compute_roster_digest(d_clone["roster"])
        d_clone["seal_witness"]["commitment_digest"] = cc.compute_design_digest(d_clone)
        r_clone = cc.evaluate_registered_comparison(
            d_clone,
            honest_one + [_obs("dg-lab-1\u200b", "spec-1\u200b", "310", event_id="evt-1\u200b")],
            expected_merkle_root=d_clone["merkle_log_root"],
        )
        clone_codes = {r["code"] for r in r_clone["refusals"]}
        self.assertFalse(r_clone["design_valid"])
        self.assertFalse(r_clone["eligible_for_sequential"])
        self.assertEqual(r_clone["distinct_dependence_groups"], 0)
        self.assertEqual(r_clone["group_updates"], [])
        self.assertEqual((r_clone["e_value_fixed_bet"], r_clone["e_value_predictable"]), ("1", "1"))
        self.assertIn("FCHEM-ID-SOURCE-AMBIGUOUS", clone_codes)
        self.assertNotIn("FCHEM-GYM-SEALED-LINEAGE", clone_codes)

        # 2. Honest two-reading loss control vs zero-width duplicate-event inflation with recomputed seals.
        honest_two = [
            _obs("dg-lab-1", "spec-1", "303.5", event_id="evt-1"),
            _obs("dg-lab-1", "spec-1b", "298", event_id="evt-1b"),
        ]
        r_two = cc.evaluate_registered_comparison(d, honest_two, expected_merkle_root=d["merkle_log_root"])
        self.assertTrue(r_two["design_valid"])
        self.assertTrue(r_two["eligible_for_sequential"])
        self.assertEqual(r_two["distinct_dependence_groups"], 1)
        self.assertEqual(r_two["group_updates"][0]["unique_readings_in_group"], 2)
        self.assertEqual(r_two["group_updates"][0]["group_mean_diff"], "-1")
        self.assertEqual((r_two["e_value_fixed_bet"], r_two["e_value_predictable"]), ("191/192", "1"))

        d_ev = copy.deepcopy(d)
        d_ev["roster"]["events"]["evt-1\u200b"] = {
            "specimen_id": "spec-1",
            "dependence_group_id": "dg-lab-1",
            "source_cluster_id": "src-lab-1",
            "role": "evaluation_specimen",
        }
        d_ev["roster_digest"] = cc.compute_roster_digest(d_ev["roster"])
        d_ev["seal_witness"]["commitment_digest"] = cc.compute_design_digest(d_ev)
        r_ev = cc.evaluate_registered_comparison(
            d_ev,
            honest_two + [_obs("dg-lab-1", "spec-1", "303.5", event_id="evt-1\u200b")],
            expected_merkle_root=d_ev["merkle_log_root"],
        )
        ev_codes = {r["code"] for r in r_ev["refusals"]}
        self.assertFalse(r_ev["design_valid"])
        self.assertFalse(r_ev["eligible_for_sequential"])
        self.assertEqual(r_ev["distinct_dependence_groups"], 0)
        self.assertEqual(r_ev["group_updates"], [])
        self.assertEqual((r_ev["e_value_fixed_bet"], r_ev["e_value_predictable"]), ("1", "1"))
        self.assertIn("FCHEM-ID-SOURCE-AMBIGUOUS", ev_codes)
        self.assertNotIn("FCHEM-GYM-SEALED-LINEAGE", ev_codes)

    def test_frozen_references_do_not_normalize_or_coerce(self) -> None:
        d = _synthetic_honest_design(n_groups=2, reversed_intervals=True, support_bound="144")
        row = _obs("dg-lab-1", "spec-1", "310", event_id="evt-1", revision="rev-1")
        d["roster"]["source_aliases"] = {"batch-a": "src-lab-1"}
        row["source_alias"] = "batch-a"

        def evaluate(design, obs, pad_digest=False):
            design["roster_digest"] = cc.compute_roster_digest(design["roster"]) + (" " if pad_digest else "")
            design["seal_witness"]["commitment_digest"] = cc.compute_design_digest(design)
            return cc.evaluate_registered_comparison(design, [obs], expected_merkle_root=design["merkle_log_root"])

        def denied(res):
            self.assertFalse(res["eligible_for_sequential"])
            self.assertEqual(res["group_updates"], [])
            self.assertEqual((res["e_value_fixed_bet"], res["e_value_predictable"]), ("1", "1"))

        self.assertEqual(evaluate(d, row)["e_value_fixed_bet"], "7/4")
        denied(evaluate(copy.deepcopy(d), row, pad_digest=True))
        for name in ("comparison_id", "method_key", "protocol_id", "pressure_band"):
            with self.subTest(field=name):
                bad = copy.deepcopy(d)
                bad[name] += " "
                denied(evaluate(bad, {**row, name: bad[name]}))
        for key, value in (("revision", "rev-1 "), ("revision", 1), ("source_alias", " batch-a"),
                           ("source_cluster_id", "src-lab-1 "), ("dependence_group_id", " dg-lab-1"),
                           ("specimen_id", "spec-1 "), ("event_id", "evt-1\u034f")):
            with self.subTest(observation=key, value=value):
                denied(evaluate(d, {**row, key: value}))
        for section, identity, key, value in (
            ("specimens", "spec-1", "aliases", ["sample\u200b"]),
            ("specimens", "spec-1", "allowed_revisions", ["rev-1", 1]),
            ("groups", "dg-lab-1", "release_order_rank", True),
            ("groups", "dg-lab-1", "release_order_rank", "1"),
            ("groups", "dg-lab-1", "expected_events", "evt-1"),
            ("events", "evt-1", "source_cluster_id", "src-lab-1 "),
            ("events", "evt-1", "role", "evaluation_specimen "),
        ):
            with self.subTest(section=section, key=key, value=value):
                bad = copy.deepcopy(d)
                bad["roster"][section][identity][key] = value
                denied(evaluate(bad, row))

    def test_all_expected_events_requires_valid_group_event_lists(self) -> None:
        def make_design(
            dg1_expected: list[str] | None,
            dg2_expected: list[str] | None,
        ) -> dict:
            d = _synthetic_honest_design(reversed_intervals=True, support_bound="144", n_groups=2)
            d["roster"]["group_completion_rule"] = "all_expected_events"
            for gid, expected in (("dg-lab-1", dg1_expected), ("dg-lab-2", dg2_expected)):
                if expected is None:
                    d["roster"]["groups"][gid].pop("expected_events", None)
                else:
                    d["roster"]["groups"][gid]["expected_events"] = list(expected)
            d["roster_digest"] = cc.compute_roster_digest(d["roster"])
            d["seal_witness"]["commitment_digest"] = cc.compute_design_digest(d)
            return d

        obs_dg1 = [_obs("dg-lab-1", "spec-1", "303.5", event_id="evt-1")]
        obs_dg1_both = obs_dg1 + [_obs("dg-lab-1", "spec-1b", "298", event_id="evt-1b")]

        # Honest controls: a valid declared subset of roster.events passes alone or with valid optional extras.
        d_subset = make_design(["evt-1"], ["evt-2"])
        r_sub = cc.evaluate_registered_comparison(d_subset, obs_dg1, expected_merkle_root=d_subset["merkle_log_root"])
        self.assertTrue(r_sub["design_valid"])
        self.assertTrue(r_sub["eligible_for_sequential"])
        self.assertEqual(r_sub["distinct_dependence_groups"], 1)
        self.assertEqual(r_sub["group_updates"][0]["unique_readings_in_group"], 1)
        self.assertEqual((r_sub["e_value_fixed_bet"], r_sub["e_value_predictable"]), ("103/96", "1"))

        r_sub_extra = cc.evaluate_registered_comparison(
            d_subset, obs_dg1_both, expected_merkle_root=d_subset["merkle_log_root"]
        )
        self.assertTrue(r_sub_extra["design_valid"])
        self.assertTrue(r_sub_extra["eligible_for_sequential"])
        self.assertEqual(r_sub_extra["distinct_dependence_groups"], 1)
        self.assertEqual(r_sub_extra["group_updates"][0]["unique_readings_in_group"], 2)
        self.assertEqual(r_sub_extra["group_updates"][0]["group_mean_diff"], "-1")
        self.assertEqual((r_sub_extra["e_value_fixed_bet"], r_sub_extra["e_value_predictable"]), ("191/192", "1"))

        d_both = make_design(["evt-1", "evt-1b"], ["evt-2"])
        r_inc = cc.evaluate_registered_comparison(d_both, obs_dg1, expected_merkle_root=d_both["merkle_log_root"])
        self.assertTrue(r_inc["design_valid"])
        self.assertFalse(r_inc["eligible_for_sequential"])
        self.assertEqual(r_inc["distinct_dependence_groups"], 0)
        self.assertEqual(r_inc["group_updates"], [])
        self.assertEqual((r_inc["e_value_fixed_bet"], r_inc["e_value_predictable"]), ("1", "1"))
        self.assertIn("FCHEM-GYM-PANEL-INCOMPLETE", {r["code"] for r in r_inc["refusals"]})

        r_both = cc.evaluate_registered_comparison(d_both, obs_dg1_both, expected_merkle_root=d_both["merkle_log_root"])
        self.assertTrue(r_both["design_valid"])
        self.assertTrue(r_both["eligible_for_sequential"])
        self.assertEqual(r_both["distinct_dependence_groups"], 1)
        self.assertEqual((r_both["e_value_fixed_bet"], r_both["e_value_predictable"]), ("191/192", "1"))

        # Empty, missing, duplicated, unknown, or wrong-group expected_events fail even on an unobserved group.
        for label, dg1_exp, dg2_exp in (
            ("empty_observed", [], ["evt-2"]),
            ("missing_observed", None, ["evt-2"]),
            ("empty_unobserved", ["evt-1"], []),
            ("missing_unobserved", ["evt-1"], None),
            ("duplicate_observed", ["evt-1", "evt-1"], ["evt-2"]),
            ("duplicate_unobserved", ["evt-1"], ["evt-2", "evt-2"]),
            ("unknown_observed", ["evt-ghost"], ["evt-2"]),
            ("unknown_unobserved", ["evt-1"], ["evt-ghost"]),
            ("wrong_group_observed", ["evt-2"], ["evt-2"]),
            ("wrong_group_unobserved", ["evt-1"], ["evt-1"]),
        ):
            with self.subTest(case=label):
                bad_d = make_design(dg1_exp, dg2_exp)
                res = cc.evaluate_registered_comparison(bad_d, obs_dg1, expected_merkle_root=bad_d["merkle_log_root"])
                codes = {r["code"] for r in res["refusals"]}
                self.assertFalse(res["design_valid"])
                self.assertFalse(res["eligible_for_sequential"])
                self.assertEqual(res["distinct_dependence_groups"], 0)
                self.assertEqual(res["group_updates"], [])
                self.assertEqual((res["e_value_fixed_bet"], res["e_value_predictable"]), ("1", "1"))
                self.assertTrue(codes)
                self.assertNotIn("FCHEM-GYM-SEALED-LINEAGE", codes)

    def test_descriptive_means_only_use_comparable_measurements(self) -> None:
        design = _synthetic_honest_design(n_groups=2)
        control = _obs("dg-lab-1", "spec-1", "300", event_id="evt-1")
        expected = cc.evaluate_registered_comparison(design, [control])["descriptive_scores"]
        self.assertEqual(expected[0]["model_registered_score"], "4")
        self.assertEqual(expected[0]["reference_registered_score"], "20")
        other = _obs("dg-lab-1", "spec-1b", "27", event_id="evt-1b")
        for change in ({"unit": "degC"}, {"unit": " K"}, {"unit": "K\x00"}, {"method_key": "other"},
                       {"protocol_id": "other"}, {"pressure_band": "other"}):
            rejected = {**other, **change}
            for rows in ([rejected], [control, rejected], [rejected, control]):
                with self.subTest(change=change, first=rows[0]["specimen_id"], count=len(rows)):
                    result = cc.evaluate_registered_comparison(design, rows)
                    self.assertEqual(result["raw_observation_count"], len(rows))
                    self.assertIn("FCHEM-GYM-SCORING-TARGET", [r["code"] for r in result["refusals"]])
                    self.assertFalse(result["eligible_for_sequential"])
                    self.assertEqual(result["group_updates"], [])
                    self.assertEqual(result["e_value_fixed_bet"], "1")
                    self.assertEqual(result["descriptive_scores"], expected if len(rows) == 2 else [])

    def test_incompatible_and_padded_prediction_arm_units_refused(self) -> None:
        # Honest control: matching K across design, both arms, and observation passes cleanly.
        d_ok = _synthetic_honest_design(support_bound="144", n_groups=2)
        obs_ok = [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1")]
        r_ok = cc.evaluate_registered_comparison(d_ok, obs_ok, expected_merkle_root=d_ok["merkle_log_root"])
        self.assertTrue(r_ok["design_valid"])
        self.assertTrue(r_ok["eligible_for_sequential"])
        self.assertEqual(r_ok["support_bound_proof"]["proved_min_support_bound"], "144")

        # 1. Cross-unit arms: model in K ([298, 302]), reference in degC ([25, 29]) -> REFUSED before outcome!
        d_cross = _synthetic_honest_design(support_bound="5500", n_groups=2)
        d_cross["reference_prediction"] = {"kind": "Interval", "level": "0.90", "lo": "25", "hi": "29", "unit": "degC"}
        r_cross = cc.evaluate_registered_comparison(d_cross, obs_ok, expected_merkle_root=d_cross["merkle_log_root"])
        self.assertFalse(r_cross["design_valid"])
        self.assertFalse(r_cross["eligible_for_sequential"])
        self.assertEqual(r_cross["e_value_fixed_bet"], "1")
        self.assertIsNone(r_cross["support_bound_proof"]["proved_min_support_bound"])
        self.assertIn("FCHEM-GYM-SCORING-TARGET", [r["code"] for r in r_cross["refusals"]])
        desc = r_cross["descriptive_scores"][0]
        self.assertEqual(desc["model_registered_score"], "4")
        self.assertNotIn("reference_registered_score", desc)
        self.assertNotIn("model_winkler_90", desc)
        self.assertNotIn("reference_winkler_90", desc)

        # 2. Both arms in degC while design and observations are in K -> REFUSED!
        d_both_c = _synthetic_honest_design(support_bound="144", n_groups=2)
        d_both_c["model_prediction"]["unit"] = "degC"
        d_both_c["reference_prediction"]["unit"] = "degC"
        r_both_c = cc.evaluate_registered_comparison(d_both_c, obs_ok, expected_merkle_root=d_both_c["merkle_log_root"])
        self.assertFalse(r_both_c["design_valid"])
        self.assertFalse(r_both_c["eligible_for_sequential"])
        self.assertEqual(r_both_c["e_value_fixed_bet"], "1")
        self.assertIn("FCHEM-GYM-SCORING-TARGET", [r["code"] for r in r_both_c["refusals"]])
        self.assertEqual(r_both_c["descriptive_scores"], [])

        # 3. Missing unit on prediction arm -> REFUSED!
        d_no_u = _synthetic_honest_design(support_bound="144", n_groups=2)
        del d_no_u["model_prediction"]["unit"]
        r_no_u = cc.evaluate_registered_comparison(d_no_u, obs_ok, expected_merkle_root=d_no_u["merkle_log_root"])
        self.assertFalse(r_no_u["design_valid"])
        self.assertIn("FCHEM-GYM-SCORING-TARGET", [r["code"] for r in r_no_u["refusals"]])

        # 4. Identical padded unit "K " on design, both arms, and observation -> REFUSED!
        d_pad_u = _synthetic_honest_design(support_bound="144", n_groups=2)
        d_pad_u["unit"] = "K "
        d_pad_u["model_prediction"]["unit"] = "K "
        d_pad_u["reference_prediction"]["unit"] = "K "
        obs_pad_u = [_obs("dg-lab-1", "spec-1", "300", unit="K ", event_id="evt-1")]
        r_pad_u = cc.evaluate_registered_comparison(d_pad_u, obs_pad_u, expected_merkle_root=d_pad_u["merkle_log_root"])
        self.assertFalse(r_pad_u["design_valid"])
        self.assertFalse(r_pad_u["eligible_for_sequential"])
        self.assertEqual(r_pad_u["e_value_fixed_bet"], "1")
        self.assertIn("FCHEM-GYM-SCORING-TARGET", [r["code"] for r in r_pad_u["refusals"]])

        # 5. Direct prove_support_bound check catches QuantileGrid arm unit mismatch too!
        p_wis_mismatch = cc.prove_support_bound(
            model_pred={"kind": "QuantileGrid", "levels": ["0.05", "0.5", "0.95"], "values": ["290", "300", "310"], "unit": "K"},
            ref_pred={"kind": "QuantileGrid", "levels": ["0.05", "0.5", "0.95"], "values": ["17", "27", "37"], "unit": "degC"},
            m_rule="WeightedIntervalScore",
            r_rule="WeightedIntervalScore",
            declared_support_bound="1000",
            design_unit="K",
            comparison_key="unit-test-wis",
        )
        self.assertFalse(p_wis_mismatch["ok"])
        self.assertIn("FCHEM-GYM-SCORING-TARGET", [r["code"] for r in p_wis_mismatch["refusals"]])

        # Standalone prove_support_bound also refuses a padded design_unit.
        p_pad_design = cc.prove_support_bound(
            model_pred=d_ok["model_prediction"],
            ref_pred=d_ok["reference_prediction"],
            m_rule="IntervalWinklerScore",
            r_rule="IntervalWinklerScore",
            declared_support_bound="144",
            design_unit="K ",
            comparison_key="unit-test-pad-design",
        )
        self.assertFalse(p_pad_design["ok"])
        self.assertIn("FCHEM-GYM-SCORING-TARGET", [r["code"] for r in p_pad_design["refusals"]])

    def test_effective_witnessed_cutoff_across_access_receipt_prospective_and_archive(self) -> None:
        # Self-declared sealed_at is backdated well before the external witness cutoff:
        # sealed_at = 2026-12-20T10:00:00Z, witnessed_at = 2026-12-22T10:33:00Z -> effective cutoff = 2026-12-22T10:33:00Z.
        sealed_at = "2026-12-20T10:00:00Z"
        cutoff = "2026-12-22T10:33:00Z"
        after_1s = "2026-12-22T10:33:01Z"

        # 1. Prospective modality: acquisition, first_access, and receipt must all be strictly after witnessed_at.
        d_prosp = _synthetic_honest_design(n_groups=2, evidence_basis="synthetic_prospective_witnessed")
        d_prosp["sealed_at"] = sealed_at
        d_prosp["seal_witness"] = cc.make_synthetic_seal_witness(witnessed_at=cutoff)

        # Equality at witnessed_at for prospective acquisition -> REFUSED FCHEM-CLM-SEAL-AFTER-ACQUISITION!
        obs_prosp_eq = _obs(
            "dg-lab-1", "spec-1", "300", event_id="evt-1",
            acquisition_ts=cutoff, first_access_ts=after_1s, receipt_ts=after_1s,
        )
        r_prosp_eq = cc.evaluate_registered_comparison(d_prosp, [obs_prosp_eq], expected_merkle_root=d_prosp["merkle_log_root"])
        self.assertFalse(r_prosp_eq["eligible_for_sequential"])
        self.assertEqual(r_prosp_eq["e_value_fixed_bet"], "1")
        self.assertIn("FCHEM-CLM-SEAL-AFTER-ACQUISITION", [r["code"] for r in r_prosp_eq["refusals"]])

        # Honest control (+1 s strictly after witnessed_at) -> ACCEPTED!
        obs_prosp_ok = _obs(
            "dg-lab-1", "spec-1", "300", event_id="evt-1",
            acquisition_ts=after_1s, first_access_ts=after_1s, receipt_ts=after_1s,
        )
        r_prosp_ok = cc.evaluate_registered_comparison(d_prosp, [obs_prosp_ok], expected_merkle_root=d_prosp["merkle_log_root"])
        self.assertTrue(r_prosp_ok["eligible_for_sequential"])
        self.assertEqual(r_prosp_ok["distinct_dependence_groups"], 1)

        # 2. BlindedArchive modality: archive release, first_access, receipt, and witness gate all enforce witnessed_at.
        d_ba = _synthetic_honest_design(n_groups=2, evidence_basis="synthetic_blinded_archive_qualified")
        d_ba["sealed_at"] = sealed_at
        d_ba["seal_witness"] = cc.make_synthetic_seal_witness(witnessed_at=cutoff)

        # (a) Archive release between sealed_at and witnessed_at (pre-witness) -> REFUSED FCHEM-GYM-PRESEAL-INGEST!
        obs_rel_pre = _obs(
            "dg-lab-1", "spec-1", "300", event_id="evt-1",
            acquisition_ts="2023-05-01T00:00:00Z",
            first_access_ts="2026-12-23T00:00:00Z",
            receipt_ts="2026-12-23T00:05:00Z",
            blinded_archive_witness=cc.make_synthetic_blinded_archive_witness(release_ts="2026-12-21T00:00:00Z"),
        )
        r_rel_pre = cc.evaluate_registered_comparison(d_ba, [obs_rel_pre], expected_merkle_root=d_ba["merkle_log_root"])
        self.assertFalse(r_rel_pre["eligible_for_sequential"])
        self.assertEqual(r_rel_pre["e_value_fixed_bet"], "1")
        self.assertIn("FCHEM-GYM-PRESEAL-INGEST", [r["code"] for r in r_rel_pre["refusals"]])

        # (b) Archive release == witnessed_at (exact equality) -> REFUSED FCHEM-GYM-PRESEAL-INGEST!
        obs_rel_eq = _obs(
            "dg-lab-1", "spec-1", "300", event_id="evt-1",
            acquisition_ts="2023-05-01T00:00:00Z",
            first_access_ts=after_1s,
            receipt_ts=after_1s,
            blinded_archive_witness=cc.make_synthetic_blinded_archive_witness(release_ts=cutoff),
        )
        r_rel_eq = cc.evaluate_registered_comparison(d_ba, [obs_rel_eq], expected_merkle_root=d_ba["merkle_log_root"])
        self.assertFalse(r_rel_eq["eligible_for_sequential"])
        self.assertIn("FCHEM-GYM-PRESEAL-INGEST", [r["code"] for r in r_rel_eq["refusals"]])

        # (c) First access == witnessed_at (even though > sealed_at) -> REFUSED FCHEM-GYM-PRESEAL-INGEST!
        obs_acc_eq = _obs(
            "dg-lab-1", "spec-1", "300", event_id="evt-1",
            acquisition_ts="2023-05-01T00:00:00Z",
            first_access_ts=cutoff,
            receipt_ts=after_1s,
            blinded_archive_witness=cc.make_synthetic_blinded_archive_witness(release_ts=after_1s),
        )
        r_acc_eq = cc.evaluate_registered_comparison(d_ba, [obs_acc_eq], expected_merkle_root=d_ba["merkle_log_root"])
        self.assertFalse(r_acc_eq["eligible_for_sequential"])
        self.assertIn("FCHEM-GYM-PRESEAL-INGEST", [r["code"] for r in r_acc_eq["refusals"]])

        # (d) Receipt == witnessed_at (even though > sealed_at) -> REFUSED FCHEM-GYM-PRESEAL-INGEST!
        obs_rec_eq = _obs(
            "dg-lab-1", "spec-1", "300", event_id="evt-1",
            acquisition_ts="2023-05-01T00:00:00Z",
            first_access_ts=after_1s,
            receipt_ts=cutoff,
            blinded_archive_witness=cc.make_synthetic_blinded_archive_witness(release_ts=after_1s),
        )
        r_rec_eq = cc.evaluate_registered_comparison(d_ba, [obs_rec_eq], expected_merkle_root=d_ba["merkle_log_root"])
        self.assertFalse(r_rec_eq["eligible_for_sequential"])
        self.assertIn("FCHEM-GYM-PRESEAL-INGEST", [r["code"] for r in r_rec_eq["refusals"]])

        # (e) Acquisition between sealed_at and witnessed_at (or == witnessed_at) with NO blinded_archive_witness -> REFUSED!
        for acq_between in ("2026-12-21T00:00:00Z", cutoff):
            obs_no_baw = _obs(
                "dg-lab-1", "spec-1", "300", event_id="evt-1",
                acquisition_ts=acq_between,
                first_access_ts=after_1s,
                receipt_ts=after_1s,
            )
            r_no_baw = cc.evaluate_registered_comparison(d_ba, [obs_no_baw], expected_merkle_root=d_ba["merkle_log_root"])
            self.assertFalse(r_no_baw["eligible_for_sequential"])
            self.assertIn("FCHEM-CLM-NO-TIME-WITNESS", [r["code"] for r in r_no_baw["refusals"]])

        # (f) Honest BlindedArchive control: release, first_access, and receipt all +1 s after witnessed_at -> ACCEPTED!
        obs_ba_ok = _obs(
            "dg-lab-1", "spec-1", "300", event_id="evt-1",
            acquisition_ts="2023-05-01T00:00:00Z",
            first_access_ts=after_1s,
            receipt_ts=after_1s,
            blinded_archive_witness=cc.make_synthetic_blinded_archive_witness(release_ts=after_1s),
        )
        r_ba_ok = cc.evaluate_registered_comparison(d_ba, [obs_ba_ok], expected_merkle_root=d_ba["merkle_log_root"])
        self.assertTrue(r_ba_ok["eligible_for_sequential"])
        self.assertEqual(r_ba_ok["distinct_dependence_groups"], 1)

        # (g) Honest BlindedArchive post-witness acquisition (+1 s after witnessed_at, no archive witness needed) -> ACCEPTED!
        obs_ba_post_acq = _obs(
            "dg-lab-1", "spec-1", "300", event_id="evt-1",
            acquisition_ts=after_1s,
            first_access_ts=after_1s,
            receipt_ts=after_1s,
        )
        r_ba_post = cc.evaluate_registered_comparison(d_ba, [obs_ba_post_acq], expected_merkle_root=d_ba["merkle_log_root"])
        self.assertTrue(r_ba_post["eligible_for_sequential"])

        # 3. Date-only semantics match seal.py UTC day intervals [d 00:00:00Z, (d+1) 00:00:00Z):
        #    same-day equality refused, unambiguous next day accepted.
        d_date = _synthetic_honest_design(n_groups=2, evidence_basis="synthetic_prospective_witnessed")
        d_date["sealed_at"] = "2026-12-20"
        d_date["seal_witness"] = cc.make_synthetic_seal_witness(witnessed_at="2026-12-22")
        r_date_eq = cc.evaluate_registered_comparison(
            d_date,
            [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1", acquisition_ts="2026-12-22", first_access_ts="2026-12-23", receipt_ts="2026-12-23")],
            expected_merkle_root=d_date["merkle_log_root"],
        )
        self.assertFalse(r_date_eq["eligible_for_sequential"])
        self.assertIn("FCHEM-CLM-SEAL-AFTER-ACQUISITION", [r["code"] for r in r_date_eq["refusals"]])
        r_date_ok = cc.evaluate_registered_comparison(
            d_date,
            [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1", acquisition_ts="2026-12-23", first_access_ts="2026-12-23", receipt_ts="2026-12-23")],
            expected_merkle_root=d_date["merkle_log_root"],
        )
        self.assertTrue(r_date_ok["eligible_for_sequential"])

    def test_timestamp_canonical_utc_intervals_offsets_and_noncanonical_refusals(self) -> None:
        d = _synthetic_honest_design(n_groups=2, evidence_basis="synthetic_prospective_witnessed")

        # 1. Noncanonical unpadded, padded-whitespace, naive, non-ASCII, and invalid timestamps MUST be refused
        #    (prevents lexicographic inversion such as "2026-2-01T00:00:00Z" > "2026-12-22T10:33:00Z").
        for bad_ts in (
            "2026-2-01T00:00:00Z",
            "2026-12-22T9:00:00Z",
            "2026-12-9T00:00:00Z",
            "2026-12-22T10:9:00Z",
            "2026-12-22T10:33:9Z",
            "2026-2-01",
            " 2026-12-25T12:00:00Z",
            "2026-12-25T12:00:00Z ",
            "2026-12-25 12:00:00Z",
            "2026-12-25T12:00:00",
            "2026-02-29T00:00:00Z",
            "٢٠٢٦-١٢-٢٥T12:00:00Z",
        ):
            r_obs_bad = cc.evaluate_registered_comparison(
                d,
                [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1", acquisition_ts=bad_ts, first_access_ts=bad_ts, receipt_ts=bad_ts)],
                expected_merkle_root=d["merkle_log_root"],
            )
            self.assertFalse(r_obs_bad["eligible_for_sequential"], f"obs accepted {bad_ts!r}")
            self.assertEqual(r_obs_bad["e_value_fixed_bet"], "1")
            self.assertIn("FCHEM-CLM-NO-TIME-WITNESS", [r["code"] for r in r_obs_bad["refusals"]])

        # Unpadded seal_at / seal_witness.witnessed_at / blinded_archive_witness.release_ts are also refused.
        d_bad_seal = copy.deepcopy(d)
        d_bad_seal["sealed_at"] = "2026-2-01T00:00:00Z"
        r_bad_seal = cc.evaluate_registered_comparison(d_bad_seal, [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1")], expected_merkle_root=d["merkle_log_root"])
        self.assertFalse(r_bad_seal["design_valid"])
        self.assertIn("FCHEM-CLM-NO-TIME-WITNESS", [r["code"] for r in r_bad_seal["refusals"]])

        d_bad_wit = copy.deepcopy(d)
        d_bad_wit["seal_witness"] = cc.make_synthetic_seal_witness(witnessed_at="2026-2-01T00:00:00Z")
        r_bad_wit = cc.evaluate_registered_comparison(d_bad_wit, [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1")], expected_merkle_root=d["merkle_log_root"])
        self.assertFalse(r_bad_wit["design_valid"])
        self.assertIn("FCHEM-CLM-NO-TIME-WITNESS", [r["code"] for r in r_bad_wit["refusals"]])

        d_ba_bad_rel = _synthetic_honest_design(n_groups=2, evidence_basis="synthetic_blinded_archive_qualified")
        r_bad_rel = cc.evaluate_registered_comparison(
            d_ba_bad_rel,
            [
                _obs(
                    "dg-lab-1", "spec-1", "300", event_id="evt-1",
                    acquisition_ts="2023-05-01T00:00:00Z",
                    first_access_ts="2026-12-26T12:00:00Z",
                    receipt_ts="2026-12-26T12:05:00Z",
                    blinded_archive_witness=cc.make_synthetic_blinded_archive_witness(release_ts="2026-2-01T00:00:00Z"),
                )
            ],
            expected_merkle_root=d_ba_bad_rel["merkle_log_root"],
        )
        self.assertFalse(r_bad_rel["eligible_for_sequential"])
        self.assertIn("FCHEM-CLM-NO-TIME-WITNESS", [r["code"] for r in r_bad_rel["refusals"]])

        # Zero-padded pre-seal controls refuse with preseal/acquisition chronology codes.
        for pre_ts in ("2026-02-01T00:00:00Z", "2026-12-22T09:00:00Z"):
            r_pre = cc.evaluate_registered_comparison(
                d,
                [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1", acquisition_ts=pre_ts, first_access_ts=pre_ts, receipt_ts=pre_ts)],
                expected_merkle_root=d["merkle_log_root"],
            )
            self.assertFalse(r_pre["eligible_for_sequential"])
            self.assertEqual(r_pre["e_value_fixed_bet"], "1")
            codes = {r["code"] for r in r_pre["refusals"]}
            self.assertIn("FCHEM-GYM-PRESEAL-INGEST", codes)
            self.assertIn("FCHEM-CLM-SEAL-AFTER-ACQUISITION", codes)

        # 2. Date-only seal cutoff [2026-12-22T00:00:00Z, 2026-12-23T00:00:00Z) fails closed on same-day instants
        #    and accepts unambiguous next-day instants/dates (matching seal.py intervals).
        d_day = _synthetic_honest_design(n_groups=2, evidence_basis="synthetic_prospective_witnessed")
        d_day["sealed_at"] = "2026-12-22"
        d_day["seal_witness"] = cc.make_synthetic_seal_witness(witnessed_at="2026-12-22")
        for same_day_ts in ("2026-12-22T00:00:01Z", "2026-12-22T23:59:59.500Z", "2026-12-23T01:00:00+05:00"):
            r_same = cc.evaluate_registered_comparison(
                d_day,
                [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1", acquisition_ts=same_day_ts, first_access_ts=same_day_ts, receipt_ts=same_day_ts)],
                expected_merkle_root=d_day["merkle_log_root"],
            )
            self.assertFalse(r_same["eligible_for_sequential"], f"same-day {same_day_ts!r} bypassed date-only seal")
            self.assertEqual(r_same["e_value_fixed_bet"], "1")
            codes = {r["code"] for r in r_same["refusals"]}
            self.assertIn("FCHEM-GYM-PRESEAL-INGEST", codes)
            self.assertIn("FCHEM-CLM-SEAL-AFTER-ACQUISITION", codes)

        for next_day_ts in ("2026-12-23T00:00:00Z", "2026-12-22T23:00:00-05:00", "2026-12-23"):
            r_next = cc.evaluate_registered_comparison(
                d_day,
                [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1", acquisition_ts=next_day_ts, first_access_ts=next_day_ts, receipt_ts=next_day_ts)],
                expected_merkle_root=d_day["merkle_log_root"],
            )
            self.assertTrue(r_next["eligible_for_sequential"], f"unambiguous next-day {next_day_ts!r} rejected: {r_next['refusals']}")

        # Instant seal cutoff vs date-only observation: same-day date-only refused, next-day date-only accepted.
        r_day_vs_inst_bad = cc.evaluate_registered_comparison(
            d,
            [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1", acquisition_ts="2026-12-22", first_access_ts="2026-12-22", receipt_ts="2026-12-22")],
            expected_merkle_root=d["merkle_log_root"],
        )
        self.assertFalse(r_day_vs_inst_bad["eligible_for_sequential"])
        r_day_vs_inst_ok = cc.evaluate_registered_comparison(
            d,
            [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1", acquisition_ts="2026-12-23", first_access_ts="2026-12-23", receipt_ts="2026-12-23")],
            expected_merkle_root=d["merkle_log_root"],
        )
        self.assertTrue(r_day_vs_inst_ok["eligible_for_sequential"])

        # 3. BlindedArchive date-only interval boundaries: ambiguous same-day release/access fails closed,
        #    unambiguous ordering passes cleanly.
        d_ba_day = _synthetic_honest_design(n_groups=2, evidence_basis="synthetic_blinded_archive_qualified")
        d_ba_day["sealed_at"] = "2026-12-22"
        d_ba_day["seal_witness"] = cc.make_synthetic_seal_witness(witnessed_at="2026-12-22")

        # Same-day acquisition without archive witness fails closed against date-only seal.
        r_ba_no_wit = cc.evaluate_registered_comparison(
            d_ba_day,
            [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1", acquisition_ts="2026-12-22T12:00:00Z", first_access_ts="2026-12-23", receipt_ts="2026-12-23")],
            expected_merkle_root=d_ba_day["merkle_log_root"],
        )
        self.assertFalse(r_ba_no_wit["eligible_for_sequential"])
        self.assertIn("FCHEM-CLM-NO-TIME-WITNESS", [r["code"] for r in r_ba_no_wit["refusals"]])

        # Ambiguous release vs seal or release vs access fails closed; unambiguous next-day or midnight release passes.
        for rel_ts, acc_ts, rec_ts, want_ok in (
            ("2026-12-22T23:59:59Z", "2026-12-23", "2026-12-23", False),
            ("2026-12-23", "2026-12-23T00:01:00Z", "2026-12-23T00:02:00Z", False),
            ("2026-12-23T11:00:00Z", "2026-12-23", "2026-12-23", False),
            ("2026-12-23", "2026-12-24", "2026-12-24", True),
            ("2026-12-23T00:00:00Z", "2026-12-23", "2026-12-23", True),
        ):
            r_ba = cc.evaluate_registered_comparison(
                d_ba_day,
                [
                    _obs(
                        "dg-lab-1", "spec-1", "300", event_id="evt-1",
                        acquisition_ts="2023-05-01",
                        first_access_ts=acc_ts,
                        receipt_ts=rec_ts,
                        blinded_archive_witness=cc.make_synthetic_blinded_archive_witness(release_ts=rel_ts),
                    )
                ],
                expected_merkle_root=d_ba_day["merkle_log_root"],
            )
            self.assertEqual(r_ba["eligible_for_sequential"], want_ok, f"rel={rel_ts}, acc={acc_ts}: {r_ba['refusals']}")
            if not want_ok:
                self.assertIn("FCHEM-GYM-PRESEAL-INGEST", [r["code"] for r in r_ba["refusals"]])

        # 4. Explicit UTC offsets and sub-microsecond fractional seconds compare by exact UTC instant.
        d_off = _synthetic_honest_design(n_groups=2, evidence_basis="synthetic_prospective_witnessed")
        d_off["sealed_at"] = "2026-12-22T15:32:33+05:00"  # 10:32:33Z
        d_off["seal_witness"] = cc.make_synthetic_seal_witness(witnessed_at="2026-12-22T15:33:00+05:00")  # 10:33:00Z
        r_off_eq = cc.evaluate_registered_comparison(
            d_off,
            [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1", acquisition_ts="2026-12-22T10:33:00Z", first_access_ts="2026-12-22T10:33:00Z", receipt_ts="2026-12-22T10:33:00Z")],
            expected_merkle_root=d_off["merkle_log_root"],
        )
        self.assertFalse(r_off_eq["eligible_for_sequential"])
        r_off_ok = cc.evaluate_registered_comparison(
            d_off,
            [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1", acquisition_ts="2026-12-22T05:33:01-05:00", first_access_ts="2026-12-22T05:33:01-05:00", receipt_ts="2026-12-22T05:33:01-05:00")],
            expected_merkle_root=d_off["merkle_log_root"],
        )
        self.assertTrue(r_off_ok["eligible_for_sequential"])

        d_frac = _synthetic_honest_design(n_groups=2, evidence_basis="synthetic_prospective_witnessed")
        d_frac["seal_witness"] = cc.make_synthetic_seal_witness(witnessed_at="2026-12-22T10:33:00.0000002Z")
        for obs_ts, want_ok in (
            ("2026-12-22T10:33:00Z", False),
            ("2026-12-22T10:33:00.0000001Z", False),
            ("2026-12-22T10:33:00.0000002Z", False),
            ("2026-12-22T10:33:00.0000003Z", True),
        ):
            r_frac = cc.evaluate_registered_comparison(
                d_frac,
                [_obs("dg-lab-1", "spec-1", "300", event_id="evt-1", acquisition_ts=obs_ts, first_access_ts=obs_ts, receipt_ts=obs_ts)],
                expected_merkle_root=d_frac["merkle_log_root"],
            )
            self.assertEqual(r_frac["eligible_for_sequential"], want_ok, f"frac {obs_ts!r}: {r_frac['refusals']}")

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

    @staticmethod
    def _incomplete_model(history: str, overrides: dict | None = None) -> tuple[dict, dict[str, Path]]:
        root = Path(tempfile.mkdtemp(prefix="fw78-incomplete-"))
        inventory, requests = root / "inventory.toml", root / "requests.toml"
        inventory.write_text(
            '[leads.synthetic]\ndoi = "example"\ndependence_group_id = "one"\n'
            '[leads.other]\ndoi = "example2"\ndependence_group_id = "two"\n'
            '[[entry]]\nentry_id = "synthetic/q"\nlead_id = "synthetic"\n'
            'target_class = "IndependentEndpoint"\nmethod_key = "tg_dsc"\nmethod_axis = "dsc"\nunit = "K"\n',
            encoding="utf-8",
        )
        requests.write_text(history, encoding="utf-8")
        forecasts = root / "forecasts"
        forecasts.mkdir()
        for arm in ("model", "NULL-1"):
            body = {
                "arm": arm, "entry_id": "synthetic/q", "family": arm + "|demo",
                "resolution": {"lead_id": "synthetic", "unit": "K", "method_key": "tg_dsc"},
                "scoring_target": {"method_key": "tg_dsc", "target_class": "IndependentEndpoint"},
                "prediction": {"unit": "K"},
                "commitment": {
                    "label": cc.fw78_seal.UNWITNESSED_LABEL, "mode": "PreAccessRegistration",
                    "requests_status_at_forecast": "QUEUED", "witness_status": "unwitnessed",
                },
            }
            if arm == "model" and overrides:
                body.update(overrides)
            (forecasts / f"{arm}.json").write_text(json.dumps(body, sort_keys=True), encoding="utf-8")
        doc = cc.fw78_seal.build_seal(
            forecasts, requests, seal_ts="2026-12-22T09:00:00Z", commit_id="0" * 40,
        )
        seal = root / "SEAL.toml"
        seal.write_text(cc.fw78_seal.render_seal_toml(doc), encoding="utf-8")
        log = root / "log"
        cc.merkle_log.append_files(log, sorted(forecasts.glob("*.json")), appended_at=doc["sealed_at"])
        return doc, {
            "inventory_path": inventory, "seal_path": seal, "forecasts_dir": forecasts,
            "log_dir": log, "requests_path": requests,
        }

    def test_missing_null_excludes_incomplete_model_without_offering_pairs(self) -> None:
        _, paths = self._incomplete_model('[[request]]\nlead_id = "synthetic"\nstatus = "QUEUED"\n')
        reg = cc.build_comparison_register(**paths)
        self.assertEqual(reg["reconciliation"]["partial_arm_quantities"], 1)
        self.assertEqual(reg["quantities"][0]["exclusion_refusal_code"], "FCHEM-GYM-NULL-MISSING")
        self.assertEqual(reg["comparisons"], [])
        self.assertEqual(reg["reconciliation"]["offered_model_comparisons"], 0)

    def test_inventory_cannot_repeat_drop_or_relabel_a_sealed_quantity(self) -> None:
        _, paths = self._incomplete_model(
            '[[request]]\nlead_id = "synthetic"\nstatus = "QUEUED"\n'
            '[[request]]\nlead_id = "other"\nstatus = "QUEUED"\n'
        )
        original = paths["inventory_path"].read_text(encoding="utf-8")
        row = original[original.index("[[entry]]"):]
        for field, plant in [
            ("duplicate", original + row),
            ("orphan", original.replace("synthetic/q", "synthetic/other")),
            ("resolution.lead_id", original.replace('lead_id = "synthetic"', 'lead_id = "other"')),
            ("method_key", original.replace("tg_dsc", "onset_dsc")),
            ("method_axis", original.replace('"dsc"', '"dma"')),
            ("target_class", original.replace("IndependentEndpoint", "IndirectUnderModel")),
            ("target_class", original.replace("IndependentEndpoint", "Direct")),
            ("unit", original.replace('"K"', '"Pa"')),
            ("unit", original.replace('"K"', '"K\u3164"')),
            ("model", original + 'model = "none"\n'),
        ]:
            with self.subTest(field=field, plant=plant):
                self.assertNotEqual(plant, original)
                with tempfile.NamedTemporaryFile(mode="w", suffix=".toml", delete=False) as planted:
                    planted.write(plant)
                with self.assertRaisesRegex(ValueError, field):
                    cc.build_comparison_register(**{**paths, "inventory_path": Path(planted.name)})

    def test_sealed_prediction_resolution_and_scoring_target_match_inventory(self) -> None:
        for key, value, error in [
            ("prediction", {"unit": "degC"}, "prediction.unit"),
            ("resolution", {"lead_id": "synthetic", "unit": "K"}, "resolution.method_key"),
            ("scoring_target", {"method_key": "tg_dsc"}, "scoring_target.target_class"),
        ]:
            with self.subTest(key=key):
                _, paths = self._incomplete_model(
                    '[[request]]\nlead_id = "synthetic"\nstatus = "QUEUED"\n', {key: value},
                )
                with self.assertRaisesRegex(ValueError, error):
                    cc.build_comparison_register(**paths)

    def test_no_return_register_cannot_claim_queued_after_contact_or_exclusion(self) -> None:
        def request(status: str, fields: str = "") -> str:
            return f'[[request]]\nlead_id = "synthetic"\nstatus = "{status}"\n{fields}\n'

        queued = request("QUEUED")
        earlier = request("REPLIED", 'reply_received_on = "2026-12-20"')
        later = request("RECEIVED", 'reply_received_on = "2026-12-24"')
        for history, post_count in (
            (request("SENT", 'sent_on = "2026-12-19"'), 0),
            (request("QUEUED", 'sent_on = "2026-12-19"'), 0),
            (request("QUEUED", 'replied_on = "2026-12-25"'), 0),
            (request("DECLINED", 'replied_on = "2026-12-25"'), 0),
            (earlier, 2),
            (later, 0),
            (earlier + queued, 2),
            (queued + earlier, 2),
            (later + queued, 0),
        ):
            with self.subTest(history=history):
                doc, paths = self._incomplete_model(history)
                self.assertEqual(doc["post_access_count"], post_count)
                self.assertEqual(cc.fw78_seal.verify_seal(
                    doc, paths["forecasts_dir"], paths["requests_path"],
                ), [])
                with self.assertRaisesRegex(ValueError, "historical register") as refused:
                    cc.build_comparison_register(**paths)
                self.assertIn("synthetic", str(refused.exception))

    def test_spec_requires_the_actual_decisions_and_exact_toml_types(self) -> None:
        reg = cc.build_comparison_register()
        source = cc.render_spec_toml(reg)
        self.assertEqual(cc._spec_errors(cc.DEFAULT_SPEC_PATH.read_bytes(), reg), [])
        self.assertEqual(cc._spec_errors(("# extra comment\n" + source).encode(), reg), [])

        for before, after, field in (
            ("sequential_eligible = false", "sequential_eligible = true", "comparison[0].sequential_eligible"),
            ("registered_by_original_bodies = false", "registered_by_original_bodies = 0", "registered_by_original_bodies"),
            ("raw_score_subtraction_allowed = false", "raw_score_subtraction_allowed = true", "raw_score_subtraction_allowed"),
            ('target_class = "IndirectUnderModel"', 'target_class = "IndependentEndpoint"', "target_class"),
            ('witness_status = "unwitnessed"', 'witness_status = "external_timestamp"', "witness_status"),
            ("distinct_dependence_groups = 1", "distinct_dependence_groups = true", "distinct_dependence_groups"),
            ("[[comparison]]", "[[unrecognized]]", "comparison length"),
            ("[bindings]", 'extra_authority = true\n[bindings]', "extra_authority"),
            (f'checker_version = "{cc.CHECKER_VERSION}"', 'checker_version = "99.0.0"', "checker_version"),
        ):
            with self.subTest(field=field):
                self.assertIn(before, source)
                changed = source.replace(before, after, 1)
                errors = cc._spec_errors(changed.encode(), reg)
                self.assertTrue(errors)
                self.assertIn(field, errors[0])
        for invalid in (b"[[comparison", b"\xff"):
            self.assertIn("invalid comparison spec", cc._spec_errors(invalid, reg)[0])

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
