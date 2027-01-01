#!/usr/bin/env python3
"""Comprehensive unit, property/metamorphic, planted-defect, and 3-consumer E2E tests for FW-75.11.

Exercises the real `activate_gates.prepare_record` / `row_receipts`, `bind_candidate.py`,
`target/local/debug/xtask check-gates`, `target/local/debug/xtask check-chem-claims`, and
`docs/delivery/BD-075/exit_record.py` against read-only bundles exported from immutable commits
(zero active-checkout mutation, zero clones/worktrees, zero campaigns dispatched).
"""

from __future__ import annotations

import copy
import json
import os
import pathlib
import runpy
import shutil
import subprocess
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bind_candidate as bc

REPO_ROOT = pathlib.Path(__file__).resolve().parents[3]
HIST_REV = "c2fe160ab97b2c9269f9cd597e2097f9c2371da0"
# a6ac95d8 changed only planning/tools/test_fchem_e2e.py (outside all 34 declared gate inputs),
# so this pair exercises reuse with identical execution inputs even as HEAD moves.
REUSE_BASE_REV = "216f64a09aeee862e1fcac8e867ee627ff0e9107"
REUSE_HEAD_REV = "a6ac95d8e076085564108df36ee7e9f273ea5c3f"
FIVE_IDS = ("G-DATA-15", "G-ID-92", "G-VV-CG0-04", "G-VV-CG3-11", "G-VV-CG5-01")


def _resolve_rev(prefix: str) -> str:
    return bc.git_run(REPO_ROOT, ["rev-parse", "--verify", f"{prefix}^{{commit}}"]).decode().strip()


def _build_synthetic_activation(
    *,
    tree: pathlib.Path,
    rev: str,
    gate_ids: list[str],
    vi,
    ag,
    date: str = "2026-12-23",
    env: dict[str, str] | None = None,
    omit_arm_for: set[str] | None = None,
    wrong_state_for: dict[str, str] | None = None,
) -> dict:
    """Build an honest synthetic activation document matching `tree`'s declared inputs and cited tests."""
    decls = vi.parse_gate_inputs(tree / bc.GATE_INPUTS_REL)
    claims = bc.loads_strict((tree / bc.CLAIMS_REL).read_text(encoding="utf-8"), bc.CLAIMS_REL)
    own = ag.declared_files(tree)

    # Map each gate to the tests cited by implemented claim rows so row_receipts can verify exact bindings.
    cited_by_gate: dict[str, list[str]] = {}
    for row in claims["rows"]:
        if row["implementation_status"] != "implemented":
            continue
        for gid in row["gate_battery"]:
            ev = row["gate_evidence"][gid]
            cited_by_gate.setdefault(gid, []).extend([ev["planted"], ev["honest"]])

    gates_out = {}
    for gid in sorted(gate_ids):
        decl = decls[gid]
        # Pick one real declared file as observed_read so _covers(decl, r) is True and non-empty.
        sample_reads = []
        for _role, rel in decl["inputs"]:
            if rel.endswith("/"):
                p = tree / rel.rstrip("/")
                first_file = next((f for f in sorted(p.rglob("*")) if f.is_file()), None)
                if first_file is not None:
                    sample_reads.append(first_file.relative_to(tree).as_posix())
                    break
            elif (tree / rel).is_file():
                sample_reads.append(rel)
                break
        if not sample_reads:
            sample_reads = ["Cargo.toml"]
        tests = sorted(set(cited_by_gate.get(gid, [f"xtask/tests/synthetic.rs::{gid.lower().replace('-', '_')}_honest"])))
        arms = [{"kind": "planted", "tests": tests[:1]}, {"kind": "honest", "tests": tests[1:] or tests[:1]}]
        if omit_arm_for and gid in omit_arm_for:
            arms = [{"kind": "honest", "tests": tests[:1]}]  # omits planted test!
        state = (wrong_state_for or {}).get(gid, "live")
        gates_out[gid] = {
            "state": state,
            "problems": [] if state == "live" else [f"forced state {state}"],
            "reads": sample_reads,
            "outside": [],
            "arms": arms,
        }

    return {
        "schema": ag.SCHEMA,
        "revision": rev,
        "date": date,
        "env": env or {"isa": "x86_64", "host_class": "rch-linux"},
        "files": own,
        "gates": gates_out,
    }


class ReviewEvidence(unittest.TestCase):
    def test_blocker_citation_follows_the_review_commit_across_an_actual_closure(self) -> None:
        # The current index cannot represent both sides. Neither check changes it.
        exit_record = runpy.run_path(str(REPO_ROOT / "docs/delivery/BD-075/exit_record.py"))
        path = "docs/delivery/BD-561/bd_561_08_close_out.jsonl"
        filed = "d592012ef5fc99d55901131a7841dea33fc5b05d"
        before = "48e2a74b4b9cb044cd4a25fe326a3320428f287f"
        facts = exit_record["honest"]()
        facts["blockers"]["561"]["reason"] = f"See {path}."
        for review, present in ((before, False), (filed, True)):
            facts["files"] = exit_record["delivery_files"](review) | {"docs/delivery/ok.json"}
            self.assertEqual(path in facts["files"], present)
            missing = f"BD-561 was closed on {path}, which does not exist"
            self.assertEqual(exit_record["blockers"](facts), [] if present else [missing])

    def test_the_export_holds_the_files_that_the_gate_evidence_cites(self) -> None:
        # Without them check-gates stops at a file that the candidate has. At this revision it was the build-time log.
        rev = "5146f41d454f05552d4949aa1686dd3a3feb9d63"
        paths = bc._needed_export_paths(REPO_ROOT, rev, bc.load_activate_gates(), bc.load_verify_index())
        for cited in ("docs/delivery/BD-069/build_time.jsonl", "docs/delivery/BD-075/merge.jsonl"):
            self.assertIn(cited, paths)
        self.assertNotIn("docs/delivery/BD-069/log.jsonl", paths)


class TestFW7511BindCandidate(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.vi = bc.load_verify_index()
        cls.ag = bc.load_activate_gates()
        cls.reuse_head_rev = _resolve_rev(REUSE_HEAD_REV)
        cls.reuse_rev = _resolve_rev(REUSE_BASE_REV)
        cls.hist_rev = _resolve_rev(HIST_REV)
        cls.work = bc.staging_dir("fchem-fw75-11-")
        # Export one shared read-only reference tree for c2fe160a and reuse_rev (to build synthetic activations fast).
        cls.hist_tree = cls.work / "ref_hist_tree"
        cls.reuse_tree = cls.work / "ref_reuse_tree"
        bc._export_candidate_tree(REPO_ROOT, cls.hist_rev, cls.hist_tree)
        bc._export_candidate_tree(REPO_ROOT, cls.reuse_rev, cls.reuse_tree)

    @classmethod
    def tearDownClass(cls) -> None:
        bc._chmod_readonly_tree(cls.work)

    def _fresh_dir(self, name: str) -> pathlib.Path:
        p = self.work / name
        self.assertFalse(p.exists(), f"fixture name reused: {name}")
        return p

    def test_01_dynamic_requirements_and_1024_subset_census(self) -> None:
        reqs = bc.derive_requirements(self.hist_tree)
        self.assertEqual(reqs["declared_count"], 34)
        self.assertEqual(reqs["m0_staging_count"], 29)
        self.assertEqual(reqs["m0_table_count"], 30)
        self.assertEqual(reqs["claim_only_gates"], ["G-DATA-15", "G-ID-92"])
        self.assertEqual(reqs["required_union_count"], 32)
        self.assertEqual(reqs["unused_declarations"], ["G-VV-CG0-05", "G-VV-CG2-01"])
        self.assertEqual(reqs["undeclared_required"], [])
        self.assertEqual(reqs["implemented_row_count"], 6)
        self.assertEqual(reqs["ungated_row_count"], 12)
        self.assertEqual(reqs["row_gate_count"], 10)
        self.assertEqual(reqs["row_binding_count"], 24)

        claims_text = (self.hist_tree / bc.CLAIMS_REL).read_text(encoding="utf-8")
        census = bc.run_subset_census(claims_text)
        self.assertEqual(census["subset_count"], 1024)
        self.assertEqual(census["mismatches"], 0, census["first_mismatch"])
        self.assertEqual(census["maxima_by_cardinality"], [0, 0, 0, 1, 2, 4, 4, 5, 5, 5, 6])
        self.assertEqual(census["zero_complete_subsets"], 764)

    def test_02_five_id_control_three_consumers_revoked_arm_and_relocation(self) -> None:
        # Record pre-test source digests of tracked repo claims & registries to prove zero checkout mutation.
        tracked_claims = REPO_ROOT / bc.CLAIMS_REL
        pre_claims_b3 = self.vi.b3_file(tracked_claims)

        # Split the 5-ID control across two activation parts to test order-independent joining + relocation.
        part_a = _build_synthetic_activation(
            tree=self.hist_tree, rev=self.hist_rev, gate_ids=list(FIVE_IDS[:2]), vi=self.vi, ag=self.ag
        )
        part_b = _build_synthetic_activation(
            tree=self.hist_tree, rev=self.hist_rev, gate_ids=list(FIVE_IDS[2:]), vi=self.vi, ag=self.ag
        )
        pa_path = self.work / "five_part_a.json"
        pb_path = self.work / "five_part_b.json"
        pa_path.write_text(json.dumps(part_a, indent=1), encoding="utf-8")
        pb_path.write_text(json.dumps(part_b, indent=1), encoding="utf-8")

        b1 = self._fresh_dir("bundle_five_ab")
        b2 = self._fresh_dir("bundle_five_ba")
        idx1 = bc.build_bundle(
            repo_root=REPO_ROOT,
            candidate_rev=self.hist_rev,
            activation_paths=[pa_path, pb_path],
            dest_dir=b1,
            policy="exact",
        )
        idx2 = bc.build_bundle(
            repo_root=REPO_ROOT,
            candidate_rev=self.hist_rev,
            activation_paths=[pb_path, pa_path],
            dest_dir=b2,
            policy="exact",
        )
        # Reordered activations produce identical binding keys, body digests, and claims view digest.
        self.assertEqual(idx1["bindings"], idx2["bindings"])
        self.assertEqual(idx1["digests"]["view_claims_b3"], idx2["digests"]["view_claims_b3"])
        self.assertEqual(idx1["selection_mode"], "diagnostic_partial")
        self.assertFalse(idx1["strict_m0_eligible"])
        # Exact 5-ID control: 4 formulation rows, 17 bindings!
        self.assertEqual(len(idx1["bindings"]["claim_rows"]), 17)
        green_qois = sorted({k.split("/", 1)[0] for k in idx1["bindings"]["claim_rows"]})
        self.assertEqual(
            green_qois,
            [
                "active-hydrogen-equivalents",
                "commanded-isocyanate-index",
                "composition-closure",
                "pcm-capsule-feed-mass-fraction",
            ],
        )

        # Add an unreferenced valid body to bodies/ -> zero change to any binding or decision.
        os.chmod(b1 / "bodies", 0o755)
        extra_bytes = b'{"unreferenced":true}\n'
        extra_hex = self.vi.b3_bytes(extra_bytes).removeprefix("b3:")
        (b1 / "bodies" / extra_hex).write_bytes(extra_bytes)
        os.chmod(b1 / "bodies" / extra_hex, 0o444)
        os.chmod(b1 / "bodies", 0o555)

        # Relocate the entire bundle to a brand-new path and verify through ALL 3 canonical consumers!
        b1_reloc = self._fresh_dir("bundle_five_relocated")
        shutil.copytree(b1, b1_reloc)
        rep1 = bc.verify_bundle(b1, strict_m0=False, run_consumers=False)
        rep_reloc = bc.verify_bundle(b1_reloc, strict_m0=False, run_consumers=True)
        self.assertTrue(rep1["ok"], rep1["findings"])
        self.assertTrue(rep_reloc["ok"], rep_reloc["findings"])
        self.assertEqual(rep1["resolved_bytes"], rep_reloc["resolved_bytes"])
        # All 4 selected formulation rows are derived=green with zero selected/global findings in check-chem-claims.
        cc_info = rep_reloc["consumers"]["check_chem_claims"]
        self.assertEqual(len(cc_info["selected_row_keys"]), 4)
        self.assertEqual(cc_info["selected_findings"], [])
        for rk in cc_info["selected_row_keys"]:
            self.assertEqual(cc_info["selected_tallies"][rk]["derived"], "green")
            self.assertEqual(cc_info["selected_tallies"][rk]["stored"], "green")
        # check-gates has zero findings on selected gates/staging/parity.
        self.assertEqual(rep_reloc["consumers"]["check_gates"]["selected_findings"], [])
        self.assertEqual(rep_reloc["consumers"]["exit_record"]["exit_code"], 3)
        # Prove exit_record resolved the exact bound body digests for the 3 selected M0 gates!
        er_cited = rep_reloc["consumers"]["exit_record"]["cited_gate_digests"]
        for gid in ("G-VV-CG0-04", "G-VV-CG3-11", "G-VV-CG5-01"):
            self.assertEqual(er_cited[gid]["b3"], idx1["bindings"]["gates"][gid]["b3"])
            self.assertEqual(er_cited[gid]["disposition"], "CriterionMet")

        # Partial 5-ID selection MUST NOT satisfy strict M0!
        rep_strict = bc.verify_bundle(b1_reloc, strict_m0=True, run_consumers=True)
        self.assertFalse(rep_strict["ok"])
        self.assertEqual(rep_strict["consumers"]["check_gates"]["exit_code"], 1)

        # Revoke one shared arm (omit planted test on G-VV-CG0-04) -> formulation rows lose green!
        revoked_doc = _build_synthetic_activation(
            tree=self.hist_tree,
            rev=self.hist_rev,
            gate_ids=list(FIVE_IDS),
            vi=self.vi,
            ag=self.ag,
            omit_arm_for={"G-VV-CG0-04"},
        )
        rev_p = self.work / "five_revoked_arm.json"
        rev_p.write_text(json.dumps(revoked_doc, indent=1), encoding="utf-8")
        b_rev = self._fresh_dir("bundle_five_revoked")
        idx_rev = bc.build_bundle(
            repo_root=REPO_ROOT,
            candidate_rev=self.hist_rev,
            activation_paths=[rev_p],
            dest_dir=b_rev,
            policy="exact",
        )
        self.assertEqual(len(idx_rev["bindings"]["claim_rows"]), 0)
        self.assertEqual(len(idx_rev["lacking"]), 6)

        # Tracked repo fchem-claims.json untouched!
        self.assertEqual(self.vi.b3_file(tracked_claims), pre_claims_b3)

    def test_03_full_32_job_exact_and_reuse_policies(self) -> None:
        # Full 32-job activation built at REUSE_BASE_REV (216f64a0), then bound to:
        # (a) exact candidate = 216f64a0 under exact policy -> ALL 3 consumers pass strict M0 + 6 green rows!
        # (b) all three consumers accept the pinned descendant under the reuse policy
        # (c) the same descendant is rejected under the exact policy
        reqs = bc.derive_requirements(self.reuse_tree)
        full_doc = _build_synthetic_activation(
            tree=self.reuse_tree,
            rev=self.reuse_rev,
            gate_ids=reqs["required_union"],
            vi=self.vi,
            ag=self.ag,
        )
        full_p = self.work / "full_32_216f64a0.json"
        full_p.write_text(json.dumps(full_doc, indent=1), encoding="utf-8")

        # (a) Exact match at 216f64a0
        b_exact = self._fresh_dir("bundle_full_exact")
        idx_exact = bc.build_bundle(
            repo_root=REPO_ROOT,
            candidate_rev=self.reuse_rev,
            activation_paths=[full_p],
            dest_dir=b_exact,
            policy="exact",
        )
        self.assertEqual(idx_exact["selection_mode"], "complete_strict_attempt")
        self.assertTrue(idx_exact["strict_m0_eligible"])
        self.assertEqual(len(idx_exact["bindings"]["claim_rows"]), 24)
        registry = bc.loads_strict((b_exact / "view" / bc.CLAIMS_REL).read_text(), "activated")
        requirements = bc.derive_requirements(b_exact / "view")
        bc.check_bindings(idx_exact, registry, requirements)
        # Every selected path, including the nested trip, must bind its own
        # subject and digest. No need to duplicate the source tree to test it.
        for family in ("gates", "claim_rows", "round_trip"):
            cells = idx_exact["bindings"][family]
            for name in (cells if family != "round_trip" else [None]):
                for field in ("gate", "row", "scope", "ref", "b3", None):
                    item = copy.deepcopy(idx_exact)
                    changed = item["bindings"][family]
                    with self.subTest(family=family, name=name, field=field):
                        if field:
                            cell = changed[name] if name else changed
                            cell[field] = "wrong"
                        elif name:
                            del changed[name]
                        else:
                            item["bindings"][family] = None
                        with self.assertRaisesRegex(ValueError, "binding mismatch"):
                            bc.check_bindings(item, registry, requirements)
        rep_exact = bc.verify_bundle(b_exact, policy_override="exact", strict_m0=True, run_consumers=True)
        self.assertTrue(rep_exact["ok"], rep_exact["findings"])
        self.assertEqual(rep_exact["consumers"]["check_gates"]["exit_code"], 0)
        self.assertEqual(rep_exact["consumers"]["check_chem_claims"]["exit_code"], 0)

        # (b) Reuse from 216f64a0 to a6ac95d8.
        b_reuse = self._fresh_dir("bundle_full_reuse")
        idx_reuse = bc.build_bundle(
            repo_root=REPO_ROOT,
            candidate_rev=self.reuse_head_rev,
            activation_paths=[full_p],
            dest_dir=b_reuse,
            base_rev=self.reuse_rev,
            policy="reuse",
        )
        self.assertEqual(idx_reuse["selection_mode"], "complete_strict_attempt")
        rep_reuse = bc.verify_bundle(b_reuse, policy_override="reuse", strict_m0=True, run_consumers=True)
        self.assertTrue(rep_reuse["ok"], rep_reuse["findings"])
        self.assertEqual(rep_reuse["consumers"]["check_gates"]["exit_code"], 0)
        self.assertEqual(rep_reuse["consumers"]["check_chem_claims"]["exit_code"], 0)

        # (c) Switching the carried bundle to exact policy MUST reject carry!
        rep_carry_forbid = bc.verify_bundle(b_reuse, policy_override="exact", strict_m0=True, run_consumers=True)
        self.assertFalse(rep_carry_forbid["ok"])
        self.assertEqual(rep_carry_forbid["consumers"]["check_gates"]["exit_code"], 1)
        self.assertTrue(any("forbids carry" in f["reason"] for f in rep_carry_forbid["findings"]))

        # Also check building directly with exact policy from older activation refuses immediately.
        with self.assertRaisesRegex(ValueError, "exact policy forbids carry"):
            bc.build_bundle(
                repo_root=REPO_ROOT,
                candidate_rev=self.reuse_head_rev,
                activation_paths=[full_p],
                dest_dir=self._fresh_dir("bundle_forbid_build"),
                policy="exact",
            )

    def test_04_planted_defects_and_unit_failure_modes(self) -> None:
        # Build a clean 5-ID exact bundle as the baseline for mutation attacks.
        doc = _build_synthetic_activation(
            tree=self.hist_tree, rev=self.hist_rev, gate_ids=list(FIVE_IDS), vi=self.vi, ag=self.ag
        )
        act_p = self.work / "five_clean.json"
        act_p.write_text(json.dumps(doc, indent=1), encoding="utf-8")
        clean_b = self._fresh_dir("bundle_clean_base")
        idx = bc.build_bundle(
            repo_root=REPO_ROOT,
            candidate_rev=self.hist_rev,
            activation_paths=[act_p],
            dest_dir=clean_b,
            policy="exact",
        )

        def clone_writable(tag: str, *, omit: str | None = None) -> pathlib.Path:
            dst = self._fresh_dir(f"planted_{tag}")

            def excluded(folder, names):
                return [n for n in names if (pathlib.Path(folder) / n).relative_to(clean_b).as_posix() == omit]

            shutil.copytree(clean_b, dst, ignore=excluded)
            bc.chmod_writable_tree(dst)
            return dst

        # Plant 1: Known-good matching SHA on a wrong body (altered digest group inside body, re-hashed!).
        p1 = clone_writable("matching_sha_wrong_body")
        gid = "G-VV-CG0-04"
        orig_hex = idx["bindings"]["gates"][gid]["b3"].removeprefix("b3:")
        rc = bc.loads_strict((p1 / "bodies" / orig_hex).read_text(encoding="utf-8"), "rc")
        rc["digests"]["dependency"] = "b3:" + "f" * 64  # wrong digest, matching SHA!
        bad_bytes = (json.dumps(rc, indent=1) + "\n").encode("utf-8")
        bad_b3 = self.vi.b3_bytes(bad_bytes)
        bad_hex = bad_b3.removeprefix("b3:")
        (p1 / "bodies" / bad_hex).write_bytes(bad_bytes)
        # Re-point index + claims to the validly addressed wrong body while keeping commit == candidate_rev!
        idx1 = bc.loads_strict((p1 / "candidate_index.json").read_text(encoding="utf-8"), "idx1")
        idx1["bindings"]["gates"][gid]["b3"] = bad_b3
        idx1["bindings"]["gates"][gid]["ref"] = f"ledger:{bad_b3}"
        (p1 / "candidate_index.json").write_text(json.dumps(idx1, indent=2), encoding="utf-8")
        cl1 = bc.loads_strict((p1 / "view" / bc.CLAIMS_REL).read_text(encoding="utf-8"), "cl1")
        cl1["gate_evidence"][gid]["artefact_digest"] = bad_b3
        cl1["gate_evidence"][gid]["last_run"] = f"ledger:{bad_b3}"
        (p1 / "view" / bc.CLAIMS_REL).write_text(json.dumps(cl1, indent=2), encoding="utf-8")
        r1 = bc.verify_bundle(p1, run_consumers=True)
        self.assertFalse(r1["ok"])
        self.assertTrue(any("digest group" in f["reason"] for f in r1["findings"]), r1["findings"])
        # Verify exit_record also rejects matching-SHA wrong body (no longer CriterionMet)!
        self.assertNotEqual(
            r1["consumers"]["exit_record"]["cited_gate_digests"].get(gid, {}).get("disposition"),
            "CriterionMet",
        )

        # Plant 2: Swap a valid quantity receipt for a standalone gate receipt (same gate ID, wrong row scope!).
        p2 = clone_writable("swap_gate_for_quantity")
        row_entry = idx["bindings"]["claim_rows"]["composition-closure/G-VV-CG0-04"]
        idx2 = bc.loads_strict((p2 / "candidate_index.json").read_text(encoding="utf-8"), "idx2")
        idx2["bindings"]["gates"][gid]["b3"] = row_entry["b3"]
        idx2["bindings"]["gates"][gid]["ref"] = row_entry["ref"]
        (p2 / "candidate_index.json").write_text(json.dumps(idx2, indent=2), encoding="utf-8")
        cl2 = bc.loads_strict((p2 / "view" / bc.CLAIMS_REL).read_text(encoding="utf-8"), "cl2")
        cl2["gate_evidence"][gid]["artefact_digest"] = row_entry["b3"]
        cl2["gate_evidence"][gid]["last_run"] = row_entry["ref"]
        (p2 / "view" / bc.CLAIMS_REL).write_text(json.dumps(cl2, indent=2), encoding="utf-8")
        r2 = bc.verify_bundle(p2, run_consumers=True)
        self.assertFalse(r2["ok"])
        self.assertTrue(any("swapped gate/quantity" in f["reason"] for f in r2["findings"]), r2["findings"])
        self.assertNotEqual(
            r2["consumers"]["exit_record"]["cited_gate_digests"].get(gid, {}).get("disposition"),
            "CriterionMet",
        )

        # Plant 3: Wrong body at expected ledger path (corrupted bytes without renaming hash).
        p3 = clone_writable("wrong_body_at_path")
        (p3 / "bodies" / orig_hex).write_bytes(b'{"tampered":true}\n')
        r3 = bc.verify_bundle(p3, run_consumers=False)
        self.assertFalse(r3["ok"])
        self.assertTrue(any("body digest mismatch" in f["reason"] for f in r3["findings"]), r3["findings"])

        # Plant 4: Missing body in this bundle stays missing (even though clean_b's store has it!).
        p4 = clone_writable("missing_body", omit="bodies/" + orig_hex)
        r4 = bc.verify_bundle(p4, run_consumers=False)
        self.assertFalse(r4["ok"])
        self.assertTrue(any("missing body in bundle store" in f["reason"] for f in r4["findings"]), r4["findings"])

        # Plant 5: Missing graph file.
        p5 = clone_writable("missing_graph", omit="view/" + bc.GATE_INPUTS_REL)
        r5 = bc.verify_bundle(p5, run_consumers=False)
        self.assertFalse(r5["ok"])
        self.assertTrue(any("missing required candidate graph" in f["reason"] for f in r5["findings"]), r5["findings"])

        # Plant 6: Invalid history view.
        p6 = clone_writable("invalid_history", omit="history")
        r6 = bc.verify_bundle(p6, run_consumers=False)
        self.assertFalse(r6["ok"])
        self.assertFalse(r6["history_valid"])

        # Plant 7: Changed named base with same commit string.
        p7 = clone_writable("changed_base_same_commit")
        (p7 / "base/fchem-claims.json").write_text('{"rows":[]}\n', encoding="utf-8")
        r7 = bc.verify_bundle(p7, run_consumers=False)
        self.assertFalse(r7["ok"])
        self.assertTrue(any("base claims digest mismatch" in f["reason"] for f in r7["findings"]), r7["findings"])

        # Plant 8: Duplicate JSON key in candidate_index.json & path escape in layout.
        p8 = clone_writable("dup_key")
        (p8 / "candidate_index.json").write_text('{"schema":"a","schema":"b"}\n', encoding="utf-8")
        r8 = bc.verify_bundle(p8, run_consumers=False)
        self.assertFalse(r8["ok"])
        self.assertTrue(any("duplicate JSON key" in f["reason"] for f in r8["findings"]), r8["findings"])

        p9 = clone_writable("path_escape")
        idx9 = bc.loads_strict((p9 / "candidate_index.json").read_text(encoding="utf-8"), "idx9")
        idx9["layout"]["bodies_rel"] = "../../etc"
        (p9 / "candidate_index.json").write_text(json.dumps(idx9), encoding="utf-8")
        r9 = bc.verify_bundle(p9, run_consumers=False)
        self.assertFalse(r9["ok"])
        self.assertTrue(any("path escape" in f["reason"] for f in r9["findings"]), r9["findings"])

        # Plant 9: Changed non-evidence claim field in view/fchem-claims.json.
        p10 = clone_writable("changed_claim")
        cl10 = bc.loads_strict((p10 / "view" / bc.CLAIMS_REL).read_text(encoding="utf-8"), "cl10")
        cl10["rows"][0]["declared_color"] = "Validated"
        (p10 / "view" / bc.CLAIMS_REL).write_text(json.dumps(cl10, indent=2), encoding="utf-8")
        r10 = bc.verify_bundle(p10, run_consumers=False)
        self.assertFalse(r10["ok"])
        self.assertTrue(any("claims projection changed" in f["reason"] for f in r10["findings"]), r10["findings"])

        # Plant 12: Nested G-RUNG-01 component failure under outer PASS cannot be masked!
        p12 = clone_writable("nested_g_rung_01_failure")
        cl12 = bc.loads_strict((p12 / "view" / bc.CLAIMS_REL).read_text(encoding="utf-8"), "cl12")
        cl12["gate_evidence"]["G-RUNG-01"]["outcome"] = "PASS"
        cl12["gate_evidence"]["G-VV-CG0-04"]["outcome"] = "FAIL"
        cl12["gate_evidence"]["G-VV-CG0-04"]["honest_outcome"] = "FAIL"
        (p12 / "view" / bc.CLAIMS_REL).write_text(json.dumps(cl12, indent=2), encoding="utf-8")
        r12 = bc.verify_bundle(p12, run_consumers=False)
        self.assertFalse(r12["ok"])
        self.assertTrue(any("outer PASS cannot mask failed components" in f["reason"] for f in r12["findings"]), r12["findings"])

        # Plant 13: Wrong test subject on a claim-row receipt is caught fail-closed.
        p13 = clone_writable("wrong_test_subject")
        row_hex = idx["bindings"]["claim_rows"]["composition-closure/G-VV-CG0-04"]["b3"].removeprefix("b3:")
        rrc = bc.loads_strict((p13 / "bodies" / row_hex).read_text(encoding="utf-8"), "rrc")
        rrc["tested_subject"] = "elements"  # wrong family for formulation row!
        bad_r_bytes = (json.dumps(rrc, indent=1) + "\n").encode("utf-8")
        bad_r_b3 = self.vi.b3_bytes(bad_r_bytes)
        bad_r_hex = bad_r_b3.removeprefix("b3:")
        (p13 / "bodies" / bad_r_hex).write_bytes(bad_r_bytes)
        idx13 = bc.loads_strict((p13 / "candidate_index.json").read_text(encoding="utf-8"), "idx13")
        idx13["bindings"]["claim_rows"]["composition-closure/G-VV-CG0-04"]["b3"] = bad_r_b3
        idx13["bindings"]["claim_rows"]["composition-closure/G-VV-CG0-04"]["ref"] = f"ledger:{bad_r_b3}"
        (p13 / "candidate_index.json").write_text(json.dumps(idx13, indent=2), encoding="utf-8")
        r13 = bc.verify_bundle(p13, run_consumers=False)
        self.assertFalse(r13["ok"])
        self.assertTrue(any("subject mismatch" in f["reason"] for f in r13["findings"]), r13["findings"])

        # Control 14: Stale declared result stays stale when fresh unselected file sits beside it;
        # original `receipt:` resolver still resolves in-view receipts cleanly when selected.
        p14 = clone_writable("receipt_resolver_and_unselected_file")
        # Copy the valid G-VV-CG0-04 body to an in-view `receipt:` path and verify `_resolve_receipt_body` works.
        in_view_rel = "docs/delivery/BD-063/receipts/G-VV-CG0-04.json"
        (p14 / "view" / in_view_rel).parent.mkdir(parents=True, exist_ok=True)
        orig_body_bytes = (p14 / "bodies" / orig_hex).read_bytes()
        (p14 / "view" / in_view_rel).write_bytes(orig_body_bytes)
        got_raw, got_b3, got_src = bc._resolve_receipt_body(f"receipt:{in_view_rel}", p14 / "view", p14 / "bodies", self.vi)
        self.assertEqual(got_raw, orig_body_bytes)
        self.assertEqual(got_b3, f"b3:{orig_hex}")
        self.assertEqual(got_src, f"view/{in_view_rel}")
        # Verify unselected G-VV-CG0-01 stays stale at its original pre-binding commit even if a fresh
        # activation file exists in work/!
        cl_base = bc.loads_strict((self.hist_tree / bc.CLAIMS_REL).read_text(encoding="utf-8"), "cl_base")
        cl_bound = bc.loads_strict((clean_b / "view" / bc.CLAIMS_REL).read_text(encoding="utf-8"), "cl_bound")
        self.assertEqual(cl_bound["gate_evidence"]["G-VV-CG0-01"], cl_base["gate_evidence"]["G-VV-CG0-01"])
        self.assertNotEqual(cl_bound["gate_evidence"]["G-VV-CG0-04"]["commit"], cl_base["gate_evidence"]["G-VV-CG0-04"]["commit"])

        # Plant 10: Stale declared input (1-byte edit to declared source file in view).
        p11 = clone_writable("stale_digest_group")
        target_rs = p11 / "view/crates/fchem-formulation/src/lib.rs"
        initial = target_rs.read_bytes()
        with target_rs.open("ab") as out:
            out.write(b"\n")
        self.assertEqual(target_rs.read_bytes(), initial + b"\n")
        r11 = bc.verify_bundle(p11, run_consumers=False)
        self.assertFalse(r11["ok"])
        self.assertTrue(any("digest group" in f["reason"] for f in r11["findings"]), r11["findings"])

        # Plant 11: Duplicate activation source path & ambiguous merge conflict refused; disjoint merge succeeds!
        with self.assertRaisesRegex(ValueError, "duplicate activation source"):
            bc.build_bundle(
                repo_root=REPO_ROOT,
                candidate_rev=self.hist_rev,
                activation_paths=[act_p, act_p],
                dest_dir=self._fresh_dir("dup_act"),
                policy="exact",
            )
        # Conflicting merge: p1 changed G-VV-CG0-04 body vs clean_b -> MUST refuse!
        with self.assertRaisesRegex(ValueError, "ambiguous binding conflict"):
            bc.merge_bundles(clean_b, p1, self._fresh_dir("merge_conflict"))

        # Unambiguous disjoint merge: clean_b (FIVE_IDS) + another bundle (G-VV-CG0-01) -> succeeds!
        other_doc = _build_synthetic_activation(
            tree=self.hist_tree, rev=self.hist_rev, gate_ids=["G-VV-CG0-01"], vi=self.vi, ag=self.ag
        )
        other_p = self.work / "single_cg0_01.json"
        other_p.write_text(json.dumps(other_doc, indent=1), encoding="utf-8")
        b_other = self._fresh_dir("bundle_single_cg0_01")
        bc.build_bundle(
            repo_root=REPO_ROOT,
            candidate_rev=self.hist_rev,
            activation_paths=[other_p],
            dest_dir=b_other,
            policy="exact",
        )
        b_merged = self._fresh_dir("bundle_merged_ok")
        m_idx = bc.merge_bundles(clean_b, b_other, b_merged)
        self.assertIn("G-VV-CG0-01", m_idx["bindings"]["gates"])
        self.assertIn("G-VV-CG0-04", m_idx["bindings"]["gates"])
        rm = bc.verify_bundle(b_merged, run_consumers=False)
        self.assertTrue(rm["ok"], rm["findings"])


if __name__ == "__main__":
    unittest.main()
