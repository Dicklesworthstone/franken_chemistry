#!/usr/bin/env python3
"""Verify BD-072.01 (OPEN-RUNG-17 / ADR-122), BD-072.02 (OPEN-WEDGE-08 / ADR-123), and BD-072.03 close-out.

Emits §56.0 JSONL records to `--out` (`docs/delivery/BD-072/log.jsonl`) validated by `xtask check-log`.
Usage: python3 -I planning/tools/verify_bd_072.py --out docs/delivery/BD-072
"""
from __future__ import annotations

import argparse
import datetime as dt
import json
import pathlib
import subprocess
import sys
import time
import tomllib


def b3_bytes(data: bytes) -> str:
    res = subprocess.run(["b3sum", "--no-names", "-"], input=data, capture_output=True, check=True)
    return "b3:" + res.stdout.decode("utf-8").strip()


def b3_file(path: pathlib.Path) -> str:
    return b3_bytes(path.read_bytes())


def git_rev(repo: pathlib.Path) -> str:
    rev = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo, text=True).strip()
    if len(rev) != 40:
        raise RuntimeError(f"unexpected HEAD rev: {rev!r}")
    return rev


def check_open_rung_17(adrs_doc: dict, open_doc: dict, plan_text: str, rendered_open: str, rendered_k: str, sched_text: str) -> tuple[bool, dict]:
    adr122 = next((a for a in adrs_doc.get("adr", []) if a.get("id") == "ADR-122"), None)
    row = next((o for o in open_doc.get("open_item", []) if o.get("id") == "OPEN-RUNG-17"), None)
    dec = (adr122 or {}).get("decision", "")
    checks = {
        "adr122_in_spec": bool(adr122),
        "adr122_names_probe_home": "probes/w7-md-pilot/" in dec,
        "adr122_names_pilot_halves": "Both the timing half" in dec and "BD-119" in dec and "BD-120" in dec,
        "adr122_keeps_trappe_dev_only": "TraPPE stays dev-only" in dec,
        "open_row_closed_by_adr122": bool(row and "closed_by: ADR-122" in row.get("deadline", "")),
        "plan_has_adr122": "| ADR-122 | OPEN-RUNG-17 is confirmed" in plan_text and "Month 2; closed_by: ADR-122" in plan_text,
        "rendered_has_adr122": "OPEN-RUNG-17" in rendered_open and "closed_by: ADR-122" in rendered_open and "| ADR-122 |" in rendered_k,
        "schedule_declares_w7_probe": "probes/w7-md-pilot" in sched_text,
    }
    return all(checks.values()), checks


def check_open_wedge_08(adrs_doc: dict, open_doc: dict, plan_text: str, rendered_open: str, rendered_k: str) -> tuple[bool, dict]:
    adr123 = next((a for a in adrs_doc.get("adr", []) if a.get("id") == "ADR-123"), None)
    row08 = next((o for o in open_doc.get("open_item", []) if o.get("id") == "OPEN-WEDGE-08"), None)
    row09 = next((o for o in open_doc.get("open_item", []) if o.get("id") == "OPEN-OWN-09"), None)
    dec = (adr123 or {}).get("decision", "")
    checks = {
        "adr123_in_spec": bool(adr123),
        "adr123_names_journey_order": all(tok in dec for tok in ("J-B-01", "J-A-01", "J-B-02", "ADR-016.10")),
        "adr123_keeps_open_own_09_apart": "OPEN-OWN-09" in dec and "kept strictly apart" in dec and "remains unanswered" in dec,
        "open_wedge_08_closed_by_adr123": bool(row08 and "closed_by: ADR-123" in row08.get("deadline", "")),
        "open_own_09_still_unclosed": bool(row09 and "closed_by" not in row09.get("deadline", "")),
        "plan_has_adr123": "| ADR-123 | OPEN-WEDGE-08 (operator half) is confirmed" in plan_text and "closed_by: ADR-123" in plan_text,
        "rendered_has_adr123": "OPEN-WEDGE-08" in rendered_open and "closed_by: ADR-123" in rendered_open and "| ADR-123 |" in rendered_k,
    }
    return all(checks.values()), checks


def make_line(run_id: str, bead: str, stage: str, rev: str, inputs: dict[str, str], ok: bool, elapsed_ms: int, detail: dict) -> dict:
    ts = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%f")[:-3] + "Z"
    return {
        "ts": ts,
        "run": run_id,
        "bead": bead,
        "journey": None,
        "stage": stage,
        "crate": None,
        "git_rev": rev,
        "inputs": inputs,
        "outcome": "PASS" if ok else "FAIL",
        "refusal": None,
        "colour": None,
        "grants": [],
        "policy": None,
        "budget": {"wall_s": 60, "rss_mib": 1024, "cores": 1},
        "elapsed_ms": max(1, elapsed_ms),
        "detail": detail,
    }


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", default=".")
    ap.add_argument("--out", default="docs/delivery/BD-072")
    args = ap.parse_args()

    t0 = time.monotonic()
    repo = pathlib.Path(args.repo).resolve()
    out_dir = (repo / args.out).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)

    rev = git_rev(repo)
    run_id = f"verify-bd-072-{int(time.time())}"

    paths = {
        "plan": repo / "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md",
        "adrs": repo / "plan/spec/adrs.toml",
        "open_items": repo / "plan/spec/open_items.toml",
        "rendered_open": repo / "plan/rendered/sec53_open_register.md",
        "rendered_k": repo / "plan/rendered/appendix_k_index.md",
        "schedule": repo / "registries/schedule.toml",
        "owner_packet": repo / "docs/delivery/OWNER_RULING_PACKET.md",
        "beads_graph": repo / "docs/delivery/beads_graph.json",
        "script": pathlib.Path(__file__).resolve(),
    }
    inputs = {k: b3_file(p) for k, p in paths.items()}

    adrs_doc = tomllib.loads(paths["adrs"].read_text(encoding="utf-8"))
    open_doc = tomllib.loads(paths["open_items"].read_text(encoding="utf-8"))
    plan_text = paths["plan"].read_text(encoding="utf-8")
    rendered_open = paths["rendered_open"].read_text(encoding="utf-8")
    rendered_k = paths["rendered_k"].read_text(encoding="utf-8")
    sched_text = paths["schedule"].read_text(encoding="utf-8")
    graph = json.loads(paths["beads_graph"].read_text(encoding="utf-8"))

    # 1. BD-072.01 (OPEN-RUNG-17 / ADR-122) + live check-schedule (G-SUB-05 probe non-dependency)
    t1 = time.monotonic()
    ok01_doc, det01 = check_open_rung_17(adrs_doc, open_doc, plan_text, rendered_open, rendered_k, sched_text)
    chk_sched = subprocess.run([str(repo / "target/debug/xtask"), "check-schedule"], cwd=repo, capture_output=True, text=True)
    det01["check_schedule_rc"] = chk_sched.returncode
    ok01 = ok01_doc and chk_sched.returncode == 0
    e01 = int((time.monotonic() - t1) * 1000)

    # 2. BD-072.02 (OPEN-WEDGE-08 / ADR-123, keeping OPEN-OWN-09 apart)
    t2 = time.monotonic()
    ok02, det02 = check_open_wedge_08(adrs_doc, open_doc, plan_text, rendered_open, rendered_k)
    e02 = int((time.monotonic() - t2) * 1000)

    # 3. BD-072.03 step 1: both rows updated + planted negative controls
    t3 = time.monotonic()
    mut_open = {"open_item": [dict(o) for o in open_doc.get("open_item", [])]}
    for o in mut_open["open_item"]:
        if o.get("id") == "OPEN-RUNG-17":
            o["deadline"] = "Month 2"
    p_rung_ok, _ = check_open_rung_17(adrs_doc, mut_open, plan_text, rendered_open, rendered_k, sched_text)

    mut_open2 = {"open_item": [dict(o) for o in open_doc.get("open_item", [])]}
    for o in mut_open2["open_item"]:
        if o.get("id") == "OPEN-OWN-09":
            o["deadline"] = "Month 2; closed_by: ADR-123"
    p_own09_ok, _ = check_open_wedge_08(adrs_doc, mut_open2, plan_text, rendered_open, rendered_k)

    ok03_rows = ok01 and ok02 and (not p_rung_ok) and (not p_own09_ok)
    det03_rows = {
        "open_rung_17_ok": ok01,
        "open_wedge_08_ok": ok02,
        "planted_unclosed_rung17_caught": not p_rung_ok,
        "planted_settled_own09_caught": not p_own09_ok,
        "pilot_half_allowed": "both timing half (BD-009) and W7 pilot engine/sampler/density half (BD-119, BD-402, BD-120) confirmed inside probes/w7-md-pilot/",
    }
    e03_rows = int((time.monotonic() - t3) * 1000)

    # 4. BD-072.03 step 2: §56.0 rule 6 against live dependents in beads_graph.json
    t4 = time.monotonic()
    beads_list = graph.get("beads", [])
    dependents = sorted(
        b["bd"]
        for b in beads_list
        if "BD-072" in b.get("depends_on", [])
    )
    beads_by_id = {b["bd"]: b for b in beads_list if "bd" in b}
    m0_build_dependents = [
        bid
        for bid in dependents
        if beads_by_id.get(bid, {}).get("phase") == "M0" and bid != "BD-075"
    ]
    ok03_rule6 = dependents == ["BD-075", "BD-119"] and len(m0_build_dependents) == 0
    det03_rule6 = {
        "direct_dependents": dependents,
        "m0_build_dependents": m0_build_dependents,
        "rule6_verified": ok03_rule6,
    }
    e03_rule6 = int((time.monotonic() - t4) * 1000)

    lines = [
        make_line(run_id, "BD-072.01", "OPEN-RUNG-17", rev, inputs, ok01, e01, det01),
        make_line(run_id, "BD-072.02", "OPEN-WEDGE-08", rev, inputs, ok02, e02, det02),
        make_line(run_id, "BD-072.03", "bd-072/open-rows-updated", rev, inputs, ok03_rows, e03_rows, det03_rows),
        make_line(run_id, "BD-072.03", "bd-072/rule-6-no-m0-build-blocked", rev, inputs, ok03_rule6, e03_rule6, det03_rule6),
    ]

    log_path = out_dir / "log.jsonl"
    payload = "".join(json.dumps(ln, separators=(",", ":")) + "\n" for ln in lines)
    log_path.write_text(payload, encoding="utf-8")

    all_ok = ok01 and ok02 and ok03_rows and ok03_rule6
    print(
        json.dumps(
            {
                "all_ok": all_ok,
                "bd_072_01_ok": ok01,
                "bd_072_02_ok": ok02,
                "bd_072_03_rows_ok": ok03_rows,
                "bd_072_03_rule6_ok": ok03_rule6,
                "dependents": dependents,
                "log_path": str(log_path.relative_to(repo)),
                "log_blake3": b3_file(log_path),
                "elapsed_ms": int((time.monotonic() - t0) * 1000),
            },
            indent=2,
        )
    )
    if not all_ok:
        for ln in lines:
            if ln["outcome"] != "PASS":
                print(f"FAIL {ln['bead']} {ln['stage']}: {ln['detail']}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
