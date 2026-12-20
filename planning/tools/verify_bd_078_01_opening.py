#!/usr/bin/env python3
"""BD-078.01 opening-condition check for `workers/fsim-worker/` (§43.4, §54.3, §56.7 item 5, ADR-015).

Executes both fixture branches (G-WK-00 PASS and KILL-WK-03) BEFORE evaluating the live BD-008 /
BD-016 records, and emits one §56.0 JSON-lines event per check (`bead = "BD-078.01"`, `journey = null`,
`crate = null`, `policy = null`, `colour = null`, `grants = []`, `outcome` in `LOG_SCHEMA.md`'s
non-journey vocabulary: `"PASS"` or `"gated"`).

A missing or unreadable BD-008 record prints its expected path and refuses to close (`may_close = False`).
"""

from __future__ import annotations

import datetime
import json
import os
import pathlib
import subprocess
import sys
import time
import tomllib
from dataclasses import dataclass
from typing import Any


REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]
FIXTURE_ROOT = pathlib.Path(__file__).resolve().parent / "fixtures" / "bd_078_01"

REAL_RECEIPT = REPO_ROOT / "docs/delivery/BD-008/G-WK-00_PROBE_RECEIPT.md"
REAL_MANIFEST = REPO_ROOT / "docs/delivery/branch_manifest.toml"
REAL_GATE_EVIDENCE = REPO_ROOT / "docs/delivery/BD-016/gate_evidence.json"
REAL_BUILD_PATH = REPO_ROOT / "docs/delivery/BD-016/build_path_disposition.md"

EXPECTED_GATED_POLICY = "Open, never closed as dropped (ADR-015; §56.7 item 5)"
NO_RUNNER_DEFAULT_NOTE = (
    "Under no-runner defaults (OPEN-SUB-100, OPEN-SUB-170) after G-WK-00 PASS, BD-078 still opens "
    "and builds normally on BD-003's build path (built 1, admitted 0; §54.3): only a G-WK-00 failure "
    "(KILL-WK-03) gates BD-078. An unavailable build path is blocked, never failed (BD-016.02)."
)


@dataclass(frozen=True)
class OpeningInputs:
    receipt_path: pathlib.Path
    manifest_path: pathlib.Path
    gate_evidence_path: pathlib.Path
    build_path_disposition_path: pathlib.Path


def b3_bytes(data: bytes) -> str:
    proc = subprocess.run(
        ["b3sum", "--no-names"],
        input=data,
        capture_output=True,
        check=True,
        timeout=30,
    )
    return "b3:" + proc.stdout.decode("utf-8").strip()


def b3_file(path: pathlib.Path) -> str:
    return b3_bytes(path.read_bytes())


def git_head_rev(repo_root: pathlib.Path = REPO_ROOT) -> str:
    proc = subprocess.run(
        ["git", "rev-parse", "HEAD"],
        cwd=str(repo_root),
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    rev = proc.stdout.strip()
    if len(rev) != 40:
        raise RuntimeError(f"unexpected git HEAD rev `{rev}`")
    return rev


def rel_str(path: pathlib.Path, repo_root: pathlib.Path = REPO_ROOT) -> str:
    try:
        return path.resolve().relative_to(repo_root.resolve()).as_posix()
    except ValueError:
        return str(path)


def evaluate_opening_condition(
    inputs: OpeningInputs,
    *,
    stage: str,
    run_id: str,
    git_rev: str,
    repo_root: pathlib.Path = REPO_ROOT,
) -> tuple[dict[str, Any], bool]:
    """Evaluate BD-078.01 opening condition for one record bundle.

    Returns `(json_line_dict, may_close)`. Raises `FileNotFoundError` / `ValueError`
    naming the expected path when the BD-008 or BD-016 records are missing, unreadable,
    or fail BLAKE3 integrity verification.
    """
    t0 = time.monotonic()
    for label, p in [
        ("BD-008 G-WK-00 receipt", inputs.receipt_path),
        ("BD-016.04 branch manifest", inputs.manifest_path),
        ("BD-016.01 gate evidence", inputs.gate_evidence_path),
        ("BD-016.02 build-path disposition", inputs.build_path_disposition_path),
    ]:
        if not p.is_file():
            raise FileNotFoundError(
                f"missing required {label}: expected path `{p}` (child BD-078.01 stays open)"
            )

    receipt_bytes = inputs.receipt_path.read_bytes()
    manifest_bytes = inputs.manifest_path.read_bytes()
    gate_bytes = inputs.gate_evidence_path.read_bytes()
    build_bytes = inputs.build_path_disposition_path.read_bytes()

    receipt_b3 = b3_bytes(receipt_bytes)
    manifest_b3 = b3_bytes(manifest_bytes)
    gate_b3 = b3_bytes(gate_bytes)
    build_b3 = b3_bytes(build_bytes)

    manifest = tomllib.loads(manifest_bytes.decode("utf-8"))
    gate_doc = json.loads(gate_bytes.decode("utf-8"))

    selection = manifest.get("selection")
    if not isinstance(selection, dict):
        raise ValueError(f"{inputs.manifest_path}: missing [selection] table")
    kill_ref = manifest.get("kill_wk_03_reference")
    if not isinstance(kill_ref, dict):
        raise ValueError(f"{inputs.manifest_path}: missing [kill_wk_03_reference] table")

    g_wk_00 = gate_doc.get("gate_evidence", {}).get("G-WK-00")
    if not isinstance(g_wk_00, dict):
        raise ValueError(f"{inputs.gate_evidence_path}: missing gate_evidence.G-WK-00")

    manifest_receipt_b3 = selection.get("g_wk_00_receipt_blake3")
    gate_receipt_b3 = g_wk_00.get("artefact_digest")
    if manifest_receipt_b3 != receipt_b3:
        raise ValueError(
            f"BD-008 receipt BLAKE3 mismatch against branch_manifest.toml: "
            f"file={receipt_b3} manifest={manifest_receipt_b3} (path={inputs.receipt_path})"
        )
    if gate_receipt_b3 != receipt_b3:
        raise ValueError(
            f"BD-008 receipt BLAKE3 mismatch against gate_evidence.json: "
            f"file={receipt_b3} gate_evidence={gate_receipt_b3} (path={inputs.receipt_path})"
        )

    manifest_outcome = selection.get("g_wk_00_outcome")
    gate_outcome = g_wk_00.get("value")
    if manifest_outcome != gate_outcome:
        raise ValueError(
            f"G-WK-00 outcome disagreement: branch_manifest={manifest_outcome!r} vs "
            f"gate_evidence={gate_outcome!r}"
        )

    worker_unbuilt = bool(selection.get("worker_unbuilt_branch_active"))
    selected_branch = str(selection.get("selected_branch", ""))
    bd_008_date = str(g_wk_00.get("date", ""))
    bd_008_commit = str(g_wk_00.get("commit", ""))
    if not bd_008_date or not bd_008_commit:
        raise ValueError(f"{inputs.gate_evidence_path}: G-WK-00 missing date or commit")

    elapsed_ms = max(1, int((time.monotonic() - t0) * 1000))
    now_ts = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    common_inputs = {
        "bd_008_g_wk_00_receipt": receipt_b3,
        "bd_016_branch_manifest": manifest_b3,
        "bd_016_gate_evidence": gate_b3,
        "bd_016_build_path_disposition": build_b3,
    }

    base_line: dict[str, Any] = {
        "ts": now_ts,
        "run": run_id,
        "bead": "BD-078.01",
        "journey": None,
        "stage": stage,
        "crate": None,
        "git_rev": git_rev,
        "inputs": common_inputs,
        "refusal": None,
        "colour": None,
        "grants": [],
        "policy": None,
        "budget": {"wall_s": round(elapsed_ms / 1000.0, 3), "rss_mib": 24, "cores": 1},
        "elapsed_ms": elapsed_ms,
        "bd_008_receipt_path": rel_str(inputs.receipt_path, repo_root),
        "bd_008_receipt_blake3": receipt_b3,
        "bd_008_date": bd_008_date,
        "bd_008_commit": bd_008_commit,
    }

    if gate_outcome == "PASS" and not worker_unbuilt and selected_branch == "ordinary":
        base_line.update(
            {
                "outcome": "PASS",
                "branch_held": "PASS",
                "selected_branch": selected_branch,
                "selected_branch_id": selection.get("selected_branch_id", "BRANCH-ORDINARY"),
                "may_close": True,
                "no_runner_default_note": NO_RUNNER_DEFAULT_NOTE,
            }
        )
        return base_line, True

    if gate_outcome == "KILL-WK-03" or worker_unbuilt:
        gated_beads = list(kill_ref.get("gated_beads", []))
        released_edges = list(kill_ref.get("released_edges", []))
        kill_forms = list(kill_ref.get("kill_wk_03_forms", []))
        fail_closed_43_4 = str(kill_ref.get("fail_closed_rule_43_4", ""))
        if not gated_beads or "BD-078" not in gated_beads or "BD-079" not in gated_beads:
            raise ValueError(f"{inputs.manifest_path}: KILL-WK-03 manifest missing BD-078/BD-079 in gated_beads")
        has_bd081_release = any(
            e.get("from") == "BD-081" and e.get("to") == "BD-079" for e in released_edges
        )
        if not has_bd081_release:
            raise ValueError(f"{inputs.manifest_path}: KILL-WK-03 manifest missing released edge BD-081 -> BD-079")
        if "FCHEM-WK-NOT-ADMITTED" not in fail_closed_43_4:
            raise ValueError(f"{inputs.manifest_path}: KILL-WK-03 manifest missing §43.4 fail-closed rule")

        base_line.update(
            {
                "outcome": "gated",
                "branch_held": "KILL-WK-03",
                "selected_branch": selected_branch or "kill_wk_03",
                "selected_branch_id": selection.get("selected_branch_id", "BRANCH-WK0-FAIL"),
                "may_close": False,
                "gated_policy": str(kill_ref.get("gated_policy", EXPECTED_GATED_POLICY)),
                "gated_beads": gated_beads,
                "released_edges": released_edges,
                "bd_081_released_edge": "BD-081 -> BD-079",
                "kill_wk_03_forms_note": "BD-081 and BD-082 close in their KILL-WK-03 forms; BD-016's manifest releases BD-081's edge to BD-079 before BD-081 runs (§56.7 item 5).",
                "kill_wk_03_forms": kill_forms,
                "fail_closed_rule_43_4": fail_closed_43_4,
            }
        )
        return base_line, False

    raise ValueError(
        f"unrecognized G-WK-00 state: outcome={gate_outcome!r}, selected_branch={selected_branch!r}, "
        f"worker_unbuilt_branch_active={worker_unbuilt!r}"
    )


def run_all_checks(
    *,
    out_path: pathlib.Path | None = None,
    run_id: str | None = None,
    real_inputs: OpeningInputs | None = None,
) -> tuple[list[dict[str, Any]], bool]:
    """Run PASS fixture, KILL-WK-03 fixture, then the real BD-008/BD-016 record."""
    rev = git_head_rev(REPO_ROOT)
    rid = run_id or f"bd-078-01-opening-{rev[:12]}"

    # 1. Fixture G-WK-00 PASS branch (MUST run before real record).
    pass_inputs = OpeningInputs(
        receipt_path=FIXTURE_ROOT / "pass/G-WK-00_PROBE_RECEIPT.md",
        manifest_path=FIXTURE_ROOT / "pass/branch_manifest.toml",
        gate_evidence_path=FIXTURE_ROOT / "pass/gate_evidence.json",
        build_path_disposition_path=FIXTURE_ROOT / "pass/build_path_disposition.md",
    )
    pass_line, pass_may_close = evaluate_opening_condition(
        pass_inputs,
        stage="worker-workspace/opening/fixture-pass",
        run_id=rid,
        git_rev=rev,
    )
    if pass_line["outcome"] != "PASS" or not pass_may_close:
        raise RuntimeError(f"PASS fixture failed to produce PASS/may_close=True: {pass_line}")

    # 2. Fixture KILL-WK-03 branch (MUST run before real record).
    kill_inputs = OpeningInputs(
        receipt_path=FIXTURE_ROOT / "kill_wk_03/G-WK-00_PROBE_RECEIPT.md",
        manifest_path=FIXTURE_ROOT / "kill_wk_03/branch_manifest.toml",
        gate_evidence_path=FIXTURE_ROOT / "kill_wk_03/gate_evidence.json",
        build_path_disposition_path=FIXTURE_ROOT / "kill_wk_03/build_path_disposition.md",
    )
    kill_line, kill_may_close = evaluate_opening_condition(
        kill_inputs,
        stage="worker-workspace/opening/fixture-kill-wk-03",
        run_id=rid,
        git_rev=rev,
    )
    if kill_line["outcome"] != "gated" or kill_may_close:
        raise RuntimeError(f"KILL-WK-03 fixture failed to produce gated/may_close=False: {kill_line}")

    # 3. Live repository BD-008 + BD-016 record.
    live_inputs = real_inputs or OpeningInputs(
        receipt_path=REAL_RECEIPT,
        manifest_path=REAL_MANIFEST,
        gate_evidence_path=REAL_GATE_EVIDENCE,
        build_path_disposition_path=REAL_BUILD_PATH,
    )
    live_line, live_may_close = evaluate_opening_condition(
        live_inputs,
        stage="worker-workspace/opening",
        run_id=rid,
        git_rev=rev,
    )

    lines = [pass_line, kill_line, live_line]
    if out_path is not None:
        out_path.parent.mkdir(parents=True, exist_ok=True)
        payload = "\n".join(json.dumps(line, separators=(",", ":"), ensure_ascii=False) for line in lines) + "\n"
        out_path.write_text(payload, encoding="utf-8")

    return lines, live_may_close


def main(argv: list[str]) -> int:
    out_path: pathlib.Path | None = None
    if "--out" in argv:
        idx = argv.index("--out")
        if idx + 1 >= len(argv):
            print("usage: verify_bd_078_01_opening.py [--out PATH]", file=sys.stderr)
            return 2
        out_path = pathlib.Path(argv[idx + 1])

    try:
        lines, may_close = run_all_checks(out_path=out_path)
    except (FileNotFoundError, ValueError, RuntimeError) as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 1

    for line in lines:
        print(json.dumps(line, separators=(",", ":"), ensure_ascii=False))
    if out_path is not None:
        print(
            f"# wrote {len(lines)} lines to {out_path} ({b3_file(out_path)}); live_may_close={may_close}",
            file=sys.stderr,
        )
    return 0 if may_close else 3


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
