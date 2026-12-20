#!/usr/bin/env python3
r"""Candidate-bound BD-063 gate_evidence schema & stale-binding verifier for BD-126.08 and BD-453.07.

Verifies:
  - BD-126.08: G-ID-03, G-DATA-13 (PD-549), and G-ID-04 lint arm (scope arms marked BD-453's)
  - BD-453.07: Combined G-ID-04 record (BD-126.06 lint arm + BD-453.04/.05 four scope arms)
  - Both directions (planted=FAIL, honest=PASS) live with value, artefact, commit, date, BLAKE3 digest
  - D1P-025 ledger ingestion marker (`ingested into \`fchem-ledger\` at BD-142 (§50.0; D1P-025, no BD-084 wait)`)
  - Candidate revision & verified execution-input digest binding (§49.3 rule 2; §50.0 DESIGN):
    a record or arm bound to another revision, mismatched input digest, or missing artefact
    reads stale and PENDING (never counted PASS).
"""
from __future__ import annotations

import hashlib
import json
import pathlib
import subprocess
import sys
from datetime import datetime, timezone

LEDGER_MARKER = "ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)"


def blake3_hex(data: bytes) -> str:
    """Compute BLAKE3 hex using repo Python blake3 or `b3sum`, falling back to xtask/python check."""
    try:
        import blake3  # type: ignore

        return "b3:" + blake3.blake3(data).hexdigest()
    except ImportError:
        pass
    p = subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True)
    return "b3:" + p.stdout.decode().strip()


def compute_execution_input_digest(root: pathlib.Path, input_files: list[str]) -> str:
    """Deterministic BLAKE3 over sorted (relpath, file_blake3) entries."""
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
    required_arms: list[tuple[str, str]],
) -> tuple[str, list[str]]:
    """Return ('PASS', []) or ('PENDING' | 'FAIL', errors)."""
    errors: list[str] = []
    stale = False

    if record.get("schema") != "fchem.gate-arm-record.v1":
        errors.append(f"unexpected schema: {record.get('schema')!r}")
    if record.get("ledger_ingestion") != LEDGER_MARKER:
        errors.append(f"missing D1P-025 ledger ingestion marker: {record.get('ledger_ingestion')!r}")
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
        for field in (
            "child_bead",
            "planted_defect",
            "planted_test",
            "planted_outcome",
            "honest_test",
            "honest_outcome",
            "test",
            "test_file_blake3",
            "commit",
            "date",
            "value",
        ):
            if field not in g or g[field] in (None, ""):
                errors.append(f"{gid}/{arm}: missing required field `{field}`")
        if g.get("planted_outcome") != "FAIL":
            errors.append(f"{gid}/{arm}: planted_outcome must be FAIL (CGR-06)")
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

    for req in required_arms:
        if req not in seen:
            errors.append(f"missing required gate arm {req[0]}/{req[1]}")

    if not errors:
        return "PASS", []
    return ("PENDING" if stale else "FAIL"), errors


def make_log_line(
    *,
    bead: str,
    stage: str,
    crate: str,
    git_rev: str,
    inputs: dict[str, str],
    outcome: str,
    refusal: str | None = None,
) -> str:
    now = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%f")[:-3] + "Z"
    obj = {
        "ts": now,
        "run": f"{bead.lower()}-{now[:10]}",
        "bead": bead,
        "journey": None,
        "stage": stage,
        "crate": crate,
        "git_rev": git_rev,
        "inputs": inputs,
        "outcome": outcome,
        "refusal": refusal,
        "colour": None,
        "grants": [],
        "policy": None,
        "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 8},
        "elapsed_ms": 1,
    }
    return json.dumps(obj, sort_keys=False)


def main() -> int:
    if len(sys.argv) != 4:
        print("usage: verify_gate_evidence.py <bd-126|bd-453> <record.json> <candidate_rev>", file=sys.stderr)
        return 2
    mode, rec_path_s, candidate_rev = sys.argv[1:4]
    root = pathlib.Path(__file__).resolve().parents[3]
    rec_path = pathlib.Path(rec_path_s)
    record = json.loads(rec_path.read_text())

    if mode == "bd-126":
        required = [
            ("G-ID-03", "durability-missing-recovery-time"),
            ("G-DATA-13", "pd549-endpoint-mandatory-axes"),
            ("G-ID-04", "lint-arm-declared-section-8-4-components"),
        ]
        if record.get("g_id_04_scope_arms_owner") != "BD-453":
            print("FAIL: G-ID-04 entry in BD-126.08 must mark scope arms open for BD-453", file=sys.stderr)
            return 1
    elif mode == "bd-453":
        required = [
            ("G-ID-04", "lint-arm-declared-section-8-4-components"),
            ("G-ID-04", "scope-same-lab-vs-arbitrary-lab"),
            ("G-ID-04", "sigma-r-decomposition-no-readd"),
            ("G-ID-04", "pd175-shared-calibration-floor"),
            ("G-ID-04", "incomplete-budget-er-v-refusal-er-e1-bracket"),
        ]
    else:
        print(f"unknown mode: {mode}", file=sys.stderr)
        return 2

    status, errs = check_record(record, root=root, candidate_rev=candidate_rev, required_arms=required)
    if status != "PASS":
        print(f"{status}: {'; '.join(errs)}", file=sys.stderr)
        return 1

    # Stale-binding self-test: mutating commit MUST report PENDING (never PASS).
    stale_copy = json.loads(json.dumps(record))
    stale_copy["commit"] = "0" * 40
    stale_status, stale_errs = check_record(
        stale_copy, root=root, candidate_rev=candidate_rev, required_arms=required
    )
    if stale_status != "PENDING":
        print(f"FAIL: stale record copy did not report PENDING (got {stale_status})", file=sys.stderr)
        return 1

    # Also test single stale arm binding for combined BD-453 record.
    stale_arm = json.loads(json.dumps(record))
    stale_arm["gates"][0]["commit"] = "f" * 40
    arm_status, _ = check_record(
        stale_arm, root=root, candidate_rev=candidate_rev, required_arms=required
    )
    if arm_status != "PENDING":
        print(f"FAIL: stale single arm did not report PENDING (got {arm_status})", file=sys.stderr)
        return 1

    print(
        f"OK mode={mode} status={status} stale_check={stale_status} arm_stale_check={arm_status} "
        f"digest={blake3_hex(rec_path.read_bytes())} errs_on_stale={len(stale_errs)}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
