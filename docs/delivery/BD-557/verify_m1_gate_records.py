#!/usr/bin/env python3
r"""Candidate-bound BD-063 gate_evidence verifier for BD-557.09 (G-DATA-02 M1 amended arms & G-DATA-97)
and BD-559.08 (G-DATA-98 arms (a)-(c)).

Reuses `docs/delivery/BD-126/verify_gate_evidence.py`'s `check_record` and verifies:
  - Every required arm present in both directions (planted=FAIL, honest=PASS) with value, artefact,
    commit, date, and BLAKE3 digest.
  - D1P-025 ledger ingestion marker (`ingested into \`fchem-ledger\` at BD-142 (§50.0; D1P-025, no BD-084 wait)`).
  - For BD-557.09 (G-DATA-02 M1): cites BD-053.09's M0 registry record (`docs/delivery/BD-053/gate_evidence.json`)
    and verifies its BLAKE3 digest matches the tree without editing it.
  - Candidate binding & stale-copy check: a copy bound to another revision reads stale and PENDING (§50.0).
"""
from __future__ import annotations

import copy
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path("/dp/franken_chemistry")
sys.path.insert(0, str(ROOT / "docs/delivery/BD-126"))
import verify_gate_evidence as vge  # noqa: E402

BD557_G_DATA_02_ARMS = [
    ("G-DATA-02", "m1-run-rooted-chain"),
    ("G-DATA-02", "m1-relabelled-forward-prediction"),
    ("G-DATA-02", "m1-rootless-handbook"),
]

BD557_G_DATA_97_ARMS = [
    ("G-DATA-97", "forward-trace-as-observation"),
    ("G-DATA-97", "relabelled-prediction-step"),
    ("G-DATA-97", "nu-e-counted-as-independent-measurement"),
    ("G-DATA-97", "nu-e-offered-to-chemdb"),
]

BD559_G_DATA_98_ARMS = [
    ("G-DATA-98", "arm-a-copies-as-sources"),
    ("G-DATA-98", "arm-b-scan-rate-spread"),
    ("G-DATA-98", "arm-c-unidentified-between-lab"),
]

BD560_G_DATA_99_ARMS = [
    ("G-DATA-99", "arm-a-palle-2023-tautology"),
    ("G-DATA-99", "dependence-group-nu-e-and-e-prime"),
    ("G-DATA-99", "arm-b-shared-t-pd441"),
    ("G-DATA-99", "leakage-through-fitting"),
]

BD451_G_CLM_71_ARMS = [
    ("G-CLM-71", "island-pd170"),
    ("G-CLM-71", "winners-curse-deterministic-pd121"),
    ("G-CLM-71", "winners-curse-envelope-pd121"),
    ("G-CLM-71", "selection-episodes-ed20"),
    ("G-CLM-71", "pool-growth-m20-to-m10000"),
]

BD124_G_DATA_18_ARMS = [
    ("G-DATA-18", "pd548-reprint-count"),
    ("G-DATA-18", "pd548-quarantined-unadmitted"),
]

BD127_G_DATA_16_ARMS = [
    ("G-DATA-16", "destination-header-field"),
]

BD127_G_DATA_05_ARMS = [
    ("G-DATA-05", "reordered-claims"),
    ("G-DATA-05", "dropped-normalization-receipt"),
]


def verify(mode: str, record_path: pathlib.Path, candidate_rev: str) -> tuple[str, list[str], str]:
    rec = json.loads(record_path.read_text())
    if mode == "bd-557-g-data-02":
        required = BD557_G_DATA_02_ARMS
    elif mode == "bd-557-g-data-97":
        required = BD557_G_DATA_97_ARMS
    elif mode == "bd-559-g-data-98":
        required = BD559_G_DATA_98_ARMS
    elif mode == "bd-560-g-data-99":
        required = BD560_G_DATA_99_ARMS
    elif mode == "bd-451-g-clm-71":
        required = BD451_G_CLM_71_ARMS
    elif mode == "bd-124-g-data-18":
        required = BD124_G_DATA_18_ARMS
    elif mode == "bd-127-g-data-16":
        required = BD127_G_DATA_16_ARMS
    elif mode == "bd-127-g-data-05":
        required = BD127_G_DATA_05_ARMS
    else:
        raise ValueError(f"unknown mode: {mode}")

    status, errs = vge.check_record(
        rec, root=ROOT, candidate_rev=candidate_rev, required_arms=required
    )

    if mode == "bd-127-g-data-05":
        disp = rec.get("open_data_10_disposition")
        if not isinstance(disp, dict):
            errs.append("G-DATA-05 record missing open_data_10_disposition")
            status = "FAIL"
        else:
            if disp.get("gate_status") != "RED":
                errs.append(f"G-DATA-05 under OPEN-DATA-10 MUST be RED, never PASS: {disp!r}")
                status = "FAIL"
            if disp.get("owner") != "engineering" or "BD-181" not in str(disp.get("acquisition", "")):
                errs.append(f"G-DATA-05 red disposition missing owner/acquisition: {disp!r}")
                status = "FAIL"

    if mode == "bd-124-g-data-18":
        kd = rec.get("kill_data_03")
        kw = rec.get("kill_wedge_09")
        if not isinstance(kd, dict) or not isinstance(kw, dict):
            errs.append("G-DATA-18 record missing kill_data_03 or kill_wedge_09")
            status = "FAIL"
        elif kd.get("rule7_status") != kw.get("rule7_status") or kd.get("fire_kind") != kw.get("fire_kind"):
            errs.append(f"KILL-DATA-03 and KILL-WEDGE-09 must share identical rule7_status and fire_kind: {kd!r} vs {kw!r}")
            status = "FAIL"
        for rk in ("risk_03_status", "risk_06_status", "risk_07_status"):
            if not rec.get(rk):
                errs.append(f"G-DATA-18 record missing {rk}")
                status = "FAIL"
        if "Estimated ceiling" not in str(rec.get("estimated_ceiling", "")):
            errs.append("G-DATA-18 record missing Estimated ceiling statement (RISK-07)")
            status = "FAIL"

    if mode == "bd-451-g-clm-71":
        if rec.get("decision_record") != "ADR-072":
            errs.append(f"G-CLM-71 record must cite decision_record='ADR-072', got {rec.get('decision_record')!r}")
            status = "FAIL"
        env = rec.get("oc_envelope_verdict")
        if not isinstance(env, dict) or not env.get("honest_accepted") or not env.get("planted_detected"):
            errs.append(f"G-CLM-71 record missing passing BD-505 oc_envelope_verdict: {env!r}")
            status = "FAIL"

    if mode == "bd-557-g-data-02":
        m0_path = rec.get("cites_m0_record")
        m0_b3 = rec.get("cites_m0_record_blake3")
        if m0_path != "docs/delivery/BD-053/gate_evidence.json":
            errs.append(f"must cite BD-053.09 M0 record, got {m0_path!r}")
            status = "FAIL"
        else:
            actual = vge.blake3_hex((ROOT / m0_path).read_bytes())
            if m0_b3 != actual:
                errs.append(f"cited M0 record digest mismatch: {m0_b3!r} != {actual!r}")
                status = "PENDING"

    # Confirm a copy bound to another revision reads stale and PENDING (§50.0).
    stale_copy = copy.deepcopy(rec)
    stale_copy["commit"] = "0" * 40
    stale_status, _ = vge.check_record(
        stale_copy, root=ROOT, candidate_rev=candidate_rev, required_arms=required
    )
    return status, errs, stale_status


def main() -> int:
    if len(sys.argv) < 3:
        print(
            "usage: verify_m1_gate_records.py <bd-557-g-data-02|bd-557-g-data-97|bd-559-g-data-98> <record.json> [rev]",
            file=sys.stderr,
        )
        return 2
    mode = sys.argv[1]
    path = pathlib.Path(sys.argv[2])
    rev = (
        sys.argv[3]
        if len(sys.argv) > 3
        else subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    )
    status, errs, stale_status = verify(mode, path, rev)
    if status == "PASS" and stale_status == "PENDING":
        print(f"OK mode={mode} status={status} stale_check={stale_status}")
        return 0
    print(f"ERROR mode={mode} status={status} stale_check={stale_status} errs={errs}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
