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


def verify(mode: str, record_path: pathlib.Path, candidate_rev: str) -> tuple[str, list[str], str]:
    rec = json.loads(record_path.read_text())
    if mode == "bd-557-g-data-02":
        required = BD557_G_DATA_02_ARMS
    elif mode == "bd-557-g-data-97":
        required = BD557_G_DATA_97_ARMS
    elif mode == "bd-559-g-data-98":
        required = BD559_G_DATA_98_ARMS
    else:
        raise ValueError(f"unknown mode: {mode}")

    status, errs = vge.check_record(
        rec, root=ROOT, candidate_rev=candidate_rev, required_arms=required
    )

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
