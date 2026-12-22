#!/usr/bin/env python3
"""FW-78.03: Content-hash seal generator and verifier for docs/delivery/FW-78/forecasts/*.json.

Reads:
- docs/delivery/FW-78/forecasts/*.json (FW-78.02 canonical bodies)
- data/chemreg/leads/requests.toml (BD-561.05 author-request log)

Produces / verifies:
- docs/delivery/FW-78/SEAL.toml: one row per body (file, blake3, family, lead_id, entry_id, arm,
  status = "pre-access" | "post-access"), plus root_digest = BLAKE3 over sorted canonical row lines,
  witness_status ("unwitnessed" unless an external timestamp receipt is explicitly provided).
- §56.0 JSONL seal log line (bead = "BD-561", fw_bead = "FW-78.03", stage = "FW-78.03/seal").
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import subprocess
import time
import tomllib
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[3]
FW78_DIR = Path(__file__).resolve().parent
FORECASTS_DIR = FW78_DIR / "forecasts"
SEAL_PATH = FW78_DIR / "SEAL.toml"
REQUESTS_PATH = REPO_ROOT / "data/chemreg/leads/requests.toml"
SEAL_LOG_PATH = FW78_DIR / "seal_log.jsonl"


def b3_bytes(payload: bytes) -> str:
    proc = subprocess.run(
        ["b3sum", "--no-names", "-"],
        input=payload,
        capture_output=True,
        check=True,
    )
    return f"b3:{proc.stdout.decode().strip()}"


def b3_file(path: Path) -> str:
    out = subprocess.check_output(["b3sum", "--no-names", str(path)], text=True).strip()
    return f"b3:{out}"


def git_rev(repo_root: Path = REPO_ROOT) -> str:
    return subprocess.check_output(
        ["git", "-C", str(repo_root), "rev-parse", "HEAD"], text=True
    ).strip()


def compute_root_digest(rows: list[dict[str, Any]]) -> str:
    """BLAKE3 over sorted canonical row lines (file, blake3, family, lead_id, status)."""
    ordered = sorted(rows, key=lambda r: r["file"])
    payload_lines = [
        f"{r['file']}\t{r['blake3']}\t{r['family']}\t{r['lead_id']}\t{r['status']}"
        for r in ordered
    ]
    payload = ("\n".join(payload_lines) + "\n").encode("utf-8")
    return b3_bytes(payload)


def parse_reply_dates(requests_doc: dict[str, Any]) -> dict[str, str]:
    """Return map of lead_id -> reply_logged_on ISO timestamp/date for any lead with a logged reply."""
    replied: dict[str, str] = {}
    for req in requests_doc.get("request", []):
        lead_id = str(req.get("lead_id", ""))
        status = str(req.get("status", "")).upper()
        reply_on = str(req.get("reply_received_on") or req.get("replied_on") or "").strip()
        if reply_on or status in ("REPLIED", "RECEIVED", "DATA_RECEIVED"):
            replied[lead_id] = reply_on or str(req.get("sent_on") or "unknown")
    return replied


def is_reply_before_seal(reply_ts: str, seal_ts: str) -> bool:
    """Return True if a reply timestamp/date precedes or equals the seal push timestamp."""
    if not reply_ts:
        return False
    if reply_ts == "unknown":
        return True  # Fail closed: unknown reply time treated as pre-seal (post-access).
    # Normalize YYYY-MM-DD to YYYY-MM-DDT00:00:00Z for fail-closed comparison.
    norm_reply = reply_ts if "T" in reply_ts else f"{reply_ts}T00:00:00Z"
    norm_seal = seal_ts if "T" in seal_ts else f"{seal_ts}T23:59:59Z"
    return norm_reply <= norm_seal


def build_seal(
    forecasts_dir: Path = FORECASTS_DIR,
    requests_path: Path = REQUESTS_PATH,
    seal_ts: str | None = None,
    witness_status: str = "unwitnessed",
    commit_id: str | None = None,
) -> dict[str, Any]:
    ts = seal_ts or dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    with requests_path.open("rb") as fh:
        req_doc = tomllib.load(fh)
    replied = parse_reply_dates(req_doc)
    req_digest = b3_file(requests_path)

    rows: list[dict[str, Any]] = []
    for path in sorted(forecasts_dir.glob("*.json")):
        raw = path.read_bytes()
        body = json.loads(raw.decode("utf-8"))
        lead_id = body["resolution"]["lead_id"]
        digest = b3_bytes(raw)
        reply_ts = replied.get(lead_id, "")
        if reply_ts and is_reply_before_seal(reply_ts, ts):
            status = "post-access"
            excluded = True
        else:
            status = "pre-access"
            excluded = False
        rows.append(
            {
                "file": path.name,
                "blake3": digest,
                "family": body["family"],
                "lead_id": lead_id,
                "entry_id": body["entry_id"],
                "arm": body["arm"],
                "status": status,
                "excluded_from_sealed_scoring": excluded,
            }
        )

    rows.sort(key=lambda r: r["file"])
    root = compute_root_digest(rows)
    return {
        "schema": "fchem.fw78-forecast-seal.v1",
        "bead": "FW-78.03",
        "sealed_at": ts,
        "commit_id": commit_id or git_rev(),
        "witness_status": witness_status,
        "label": "Estimated, sealed-scored (unwitnessed)"
        if witness_status == "unwitnessed"
        else f"Estimated, sealed-scored ({witness_status})",
        "requests_log_digest": req_digest,
        "body_count": len(rows),
        "post_access_count": sum(1 for r in rows if r["status"] == "post-access"),
        "root_digest": root,
        "row": rows,
    }


def render_seal_toml(doc: dict[str, Any]) -> str:
    def q(s: str) -> str:
        return json.dumps(s, ensure_ascii=False)

    lines = [
        "# FW-78.03: Content-hash seal of canonical FW-78.02 forecast bodies.",
        "# Label: Estimated, sealed-scored (unwitnessed) (§27.3, UA-16).",
        f"schema = {q(doc['schema'])}",
        f"bead = {q(doc['bead'])}",
        f"sealed_at = {q(doc['sealed_at'])}",
        f"commit_id = {q(doc['commit_id'])}",
        f"witness_status = {q(doc['witness_status'])}",
        f"label = {q(doc['label'])}",
        f"requests_log_digest = {q(doc['requests_log_digest'])}",
        f"body_count = {doc['body_count']}",
        f"post_access_count = {doc['post_access_count']}",
        f"root_digest = {q(doc['root_digest'])}",
        "",
    ]
    for r in doc["row"]:
        lines.extend(
            [
                "[[row]]",
                f"file = {q(r['file'])}",
                f"blake3 = {q(r['blake3'])}",
                f"family = {q(r['family'])}",
                f"lead_id = {q(r['lead_id'])}",
                f"entry_id = {q(r['entry_id'])}",
                f"arm = {q(r['arm'])}",
                f"status = {q(r['status'])}",
                f"excluded_from_sealed_scoring = {'true' if r['excluded_from_sealed_scoring'] else 'false'}",
                "",
            ]
        )
    return "\n".join(lines)


def verify_seal(
    seal_doc: dict[str, Any],
    forecasts_dir: Path = FORECASTS_DIR,
    requests_path: Path = REQUESTS_PATH,
) -> list[str]:
    """Recompute every file digest, root digest, and post-access status. Returns error list."""
    errors: list[str] = []
    if seal_doc.get("schema") != "fchem.fw78-forecast-seal.v1":
        errors.append(f"unexpected seal schema: {seal_doc.get('schema')!r}")

    rows = seal_doc.get("row")
    if not isinstance(rows, list) or not rows:
        return ["seal has no [[row]] entries"]

    with requests_path.open("rb") as fh:
        req_doc = tomllib.load(fh)
    replied = parse_reply_dates(req_doc)
    seal_ts = str(seal_doc.get("sealed_at", ""))

    disk_files = sorted(p.name for p in forecasts_dir.glob("*.json"))
    sealed_files = sorted(r["file"] for r in rows)
    if disk_files != sealed_files:
        errors.append(
            f"file list mismatch: on_disk={len(disk_files)} vs sealed={len(sealed_files)}"
        )

    for r in rows:
        fpath = forecasts_dir / r["file"]
        if not fpath.is_file():
            errors.append(f"sealed file missing on disk: {r['file']}")
            continue
        actual_b3 = b3_file(fpath)
        if actual_b3 != r["blake3"]:
            errors.append(
                f"digest mismatch for {r['file']}: expected {r['blake3']}, got {actual_b3}"
            )
        body = json.loads(fpath.read_bytes().decode("utf-8"))
        if body["family"] != r["family"]:
            errors.append(f"family mismatch for {r['file']}")
        lead_id = body["resolution"]["lead_id"]
        if lead_id != r["lead_id"]:
            errors.append(f"lead_id mismatch for {r['file']}")

        reply_ts = replied.get(lead_id, "")
        expected_status = (
            "post-access" if (reply_ts and is_reply_before_seal(reply_ts, seal_ts)) else "pre-access"
        )
        if r["status"] != expected_status:
            errors.append(
                f"{r['file']}: status is {r['status']!r}, expected {expected_status!r} given requests.toml"
            )
        if expected_status == "post-access" and not r.get("excluded_from_sealed_scoring"):
            errors.append(f"{r['file']}: post-access forecast must be excluded_from_sealed_scoring")

    expected_root = compute_root_digest(rows)
    if seal_doc.get("root_digest") != expected_root:
        errors.append(
            f"root_digest mismatch: expected {expected_root}, recorded {seal_doc.get('root_digest')}"
        )
    if seal_doc.get("body_count") != len(rows):
        errors.append(f"body_count mismatch: {seal_doc.get('body_count')} != {len(rows)}")

    return errors


def emit_seal_log(seal_doc: dict[str, Any], seal_path: Path, log_path: Path) -> None:
    t0 = time.perf_counter_ns()
    seal_b3 = b3_file(seal_path)
    elapsed_ms = max(1, (time.perf_counter_ns() - t0) // 1_000_000)
    ts = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    row = {
        "run": f"fw78-03-seal-{ts}",
        "ts": ts,
        "git_rev": seal_doc["commit_id"],
        "bead": "BD-561",
        "fw_bead": "FW-78.03",
        "stage": "FW-78.03/seal",
        "crate": None,
        "journey": None,
        "colour": None,
        "policy": None,
        "grants": [],
        "refusal": None,
        "budget": {"cores": 1, "rss_mib": 256, "wall_s": 60},
        "elapsed_ms": elapsed_ms,
        "inputs": {
            "seal_manifest": seal_b3,
            "root_digest": seal_doc["root_digest"],
            "requests_log": seal_doc["requests_log_digest"],
        },
        "outcome": "PASS",
        "body_count": seal_doc["body_count"],
        "post_access_count": seal_doc["post_access_count"],
        "witness_status": seal_doc["witness_status"],
        "sealed_at": seal_doc["sealed_at"],
    }
    log_path.write_text(json.dumps(row, sort_keys=True) + "\n", encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="cmd", required=True)
    p_gen = sub.add_parser("generate")
    p_gen.add_argument("--forecasts-dir", type=Path, default=FORECASTS_DIR)
    p_gen.add_argument("--requests", type=Path, default=REQUESTS_PATH)
    p_gen.add_argument("--out", type=Path, default=SEAL_PATH)
    p_gen.add_argument("--log", type=Path, default=SEAL_LOG_PATH)
    p_gen.add_argument("--witness-status", default="unwitnessed")

    p_ver = sub.add_parser("verify")
    p_ver.add_argument("--seal", type=Path, default=SEAL_PATH)
    p_ver.add_argument("--forecasts-dir", type=Path, default=FORECASTS_DIR)
    p_ver.add_argument("--requests", type=Path, default=REQUESTS_PATH)

    args = parser.parse_args()
    if args.cmd == "generate":
        doc = build_seal(args.forecasts_dir, args.requests, witness_status=args.witness_status)
        args.out.write_text(render_seal_toml(doc), encoding="utf-8")
        emit_seal_log(doc, args.out, args.log)
        print(f"SEALED {doc['body_count']} bodies -> root={doc['root_digest']} witness={doc['witness_status']}")
        return 0
    if args.cmd == "verify":
        with args.seal.open("rb") as fh:
            doc = tomllib.load(fh)
        errs = verify_seal(doc, args.forecasts_dir, args.requests)
        if errs:
            for e in errs:
                print(f"FAIL: {e}")
            return 1
        print(f"VERIFIED {doc['body_count']} bodies root={doc['root_digest']} witness={doc['witness_status']}")
        return 0
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
