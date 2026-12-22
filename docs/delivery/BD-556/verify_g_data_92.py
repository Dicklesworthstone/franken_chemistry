#!/usr/bin/env python3
r"""Candidate-bound BD-063 gate_evidence schema & stale-binding verifier for BD-556.08 (G-DATA-92).

Verifies:
  - `docs/delivery/BD-556/gate_evidence.json` and `docs/delivery/G-DATA-92.md`
  - Every G-DATA-92 arm live with value, artefact, commit, date, BLAKE3 digest:
      1. `strip-extension` (covariance, protocol, and rights_ext / §7.5 L22): planted=FAIL, honest=PASS
      2. `covariance-only-change`: planted=FAIL, honest=PASS
      3. `old-schema-round-trip`: honest=PASS (plan §32.10 names no planted defect for this arm)
  - Fallback stated: `Gate stays red; export waits (OPEN-DATA-91)` (§50.1)
  - D1P-025 ledger ingestion marker (`ingested into \`fchem-ledger\` at BD-142 (§50.0; D1P-025, no BD-084 wait)`)
  - Candidate revision & verified execution-input digest binding (§49.3 rule 2; §50.0 DESIGN):
    a copy bound to another revision, mismatched input digest, or missing artefact reads stale and
    `PENDING` (never counted `PASS`).
"""
from __future__ import annotations

import json
import pathlib
import subprocess
import sys

LEDGER_MARKER = "ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)"
FALLBACK_REQUIRED = "Gate stays red; export waits (OPEN-DATA-91)"

# (gate_id, arm, has_planted_defect)
REQUIRED_ARMS = [
    ("G-DATA-92", "strip-extension", True),
    ("G-DATA-92", "covariance-only-change", True),
    ("G-DATA-92", "old-schema-round-trip", False),
]


def blake3_hex(data: bytes) -> str:
    p = subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True)
    return "b3:" + p.stdout.decode().strip()


def compute_execution_input_digest(root: pathlib.Path, input_files: list[str]) -> str:
    lines = []
    for rel in sorted(set(input_files)):
        path = root / rel
        if not path.is_file():
            raise FileNotFoundError(f"missing execution input artefact: {rel}")
        lines.append(f"{rel}\t{blake3_hex(path.read_bytes())}\n")
    payload = ("fchem.exec-inputs.v1\n" + "".join(lines)).encode()
    return blake3_hex(payload)


def check_record(
    record: dict,
    *,
    root: pathlib.Path,
    candidate_rev: str,
) -> tuple[str, list[str]]:
    errors: list[str] = []
    stale = False

    if record.get("schema") != "fchem.gate-arm-record.v1":
        errors.append(f"unexpected schema: {record.get('schema')!r}")
    if record.get("gate") != "G-DATA-92":
        errors.append(f"unexpected gate: {record.get('gate')!r}")
    if record.get("ledger_ingestion") != LEDGER_MARKER:
        errors.append(f"missing D1P-025 ledger ingestion marker: {record.get('ledger_ingestion')!r}")
    if FALLBACK_REQUIRED not in str(record.get("fallback", "")):
        errors.append(f"missing required fallback `{FALLBACK_REQUIRED}`: {record.get('fallback')!r}")
    if record.get("commit") != candidate_rev:
        stale = True
        errors.append(
            f"stale record commit {record.get('commit')!r} != candidate {candidate_rev!r}"
        )

    input_files = record.get("execution_input_files", [])
    if not isinstance(input_files, list) or not input_files:
        errors.append("missing execution_input_files list")
    else:
        try:
            actual_exec_digest = compute_execution_input_digest(root, input_files)
            if record.get("execution_input_digest") != actual_exec_digest:
                stale = True
                errors.append(
                    f"stale execution_input_digest {record.get('execution_input_digest')!r} != actual {actual_exec_digest!r}"
                )
        except FileNotFoundError as exc:
            stale = True
            errors.append(str(exc))

    gates = record.get("gates", [])
    seen: dict[tuple[str, str], dict] = {}
    for g in gates:
        gid = g.get("gate_id")
        arm = g.get("arm")
        if not gid or not arm:
            errors.append(f"gate entry missing gate_id/arm: {g!r}")
            continue
        seen[(gid, arm)] = g

    for gid, arm, has_planted in REQUIRED_ARMS:
        g = seen.get((gid, arm))
        if g is None:
            errors.append(f"missing required gate arm {gid}/{arm}")
            continue
        req_fields = [
            "child_bead",
            "honest_test",
            "honest_outcome",
            "test",
            "test_file_blake3",
            "commit",
            "date",
            "value",
        ]
        if has_planted:
            req_fields.extend(["planted_defect", "planted_test", "planted_outcome"])
        for field in req_fields:
            if field not in g or g[field] in (None, ""):
                errors.append(f"{gid}/{arm}: missing required field `{field}`")
        if has_planted and g.get("planted_outcome") != "FAIL":
            errors.append(f"{gid}/{arm}: planted_outcome must be FAIL (CGR-06)")
        if not has_planted and "no planted defect" not in str(g.get("planted_defect", "")).lower():
            errors.append(f"{gid}/{arm}: honest-only arm must explicitly note no planted defect per §32.10")
        if g.get("honest_outcome") != "PASS":
            errors.append(f"{gid}/{arm}: honest_outcome must be PASS (CGR-06)")
        if g.get("commit") != candidate_rev:
            stale = True
            errors.append(
                f"{gid}/{arm}: stale arm commit {g.get('commit')!r} != candidate {candidate_rev!r}"
            )
        art = g.get("test")
        if isinstance(art, str):
            p = root / art
            if not p.is_file():
                stale = True
                errors.append(f"{gid}/{arm}: missing test artefact {art}")
            else:
                got_b3 = blake3_hex(p.read_bytes())
                if g.get("test_file_blake3") != got_b3:
                    stale = True
                    errors.append(
                        f"{gid}/{arm}: stale artefact digest {g.get('test_file_blake3')} != {got_b3}"
                    )

    if not errors:
        return "PASS", []
    return ("PENDING" if stale else "FAIL"), errors


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: verify_g_data_92.py <gate_evidence.json> <candidate_rev>", file=sys.stderr)
        return 2
    rec_path = pathlib.Path(sys.argv[1])
    candidate_rev = sys.argv[2]
    root = pathlib.Path(__file__).resolve().parents[3]
    record = json.loads(rec_path.read_text(encoding="utf-8"))

    status, errs = check_record(record, root=root, candidate_rev=candidate_rev)
    if status != "PASS":
        print(f"{status}: {'; '.join(errs)}", file=sys.stderr)
        return 1

    # Also verify docs/delivery/G-DATA-92.md exists and carries required markers.
    md_path = root / "docs/delivery/G-DATA-92.md"
    if not md_path.is_file():
        print("FAIL: missing docs/delivery/G-DATA-92.md", file=sys.stderr)
        return 1
    md_text = md_path.read_text(encoding="utf-8")
    for needle in [LEDGER_MARKER, FALLBACK_REQUIRED, candidate_rev, "strip-extension", "covariance-only-change", "old-schema-round-trip"]:
        if needle not in md_text:
            print(f"FAIL: docs/delivery/G-DATA-92.md missing `{needle}`", file=sys.stderr)
            return 1

    # Stale-binding self-test 1: mutated record commit MUST report PENDING (never PASS).
    stale_copy = json.loads(json.dumps(record))
    stale_copy["commit"] = "0" * 40
    stale_status, stale_errs = check_record(stale_copy, root=root, candidate_rev=candidate_rev)
    if stale_status != "PENDING":
        print(f"FAIL: stale record copy did not report PENDING (got {stale_status})", file=sys.stderr)
        return 1

    # Stale-binding self-test 2: mutated single arm commit MUST report PENDING.
    stale_arm = json.loads(json.dumps(record))
    stale_arm["gates"][0]["commit"] = "f" * 40
    arm_status, _ = check_record(stale_arm, root=root, candidate_rev=candidate_rev)
    if arm_status != "PENDING":
        print(f"FAIL: stale single arm did not report PENDING (got {arm_status})", file=sys.stderr)
        return 1

    print(
        f"OK gate=G-DATA-92 status={status} stale_check={stale_status} arm_stale_check={arm_status} "
        f"json_digest={blake3_hex(rec_path.read_bytes())} md_digest={blake3_hex(md_path.read_bytes())} "
        f"errs_on_stale={len(stale_errs)}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
