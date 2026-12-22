#!/usr/bin/env python3
"""FW-79.04: Collect one day (24h) of franken_chemistry rch job outcomes without worker hostnames.

Reads strictly local RCH state files:
- ~/.local/state/rch/job-leases/*.json (durable wrapper/build leases filtered to this project_root)
- ~/.local/state/rch/incidents.jsonl (admission/proof refusals filtered to franken_chemistry)
- ~/.config/rch/logs/daemon.log (queue timeouts & source-owner exclusions for franken_chemistry)
- ~/Library/Caches/rch/rch.history.jsonl & history.json (completed build timing metadata)

Sanitizes all text so zero worker hostnames or worker IP addresses ever enter any report or log.
Emits:
- docs/delivery/FW-79/fleet_log.jsonl (one §56.0 JSONL line per recorded job/incident event)
- Prints full structured summary for FLEET.md.
"""

from __future__ import annotations

import argparse
import collections
import datetime as dt
import json
import os
import re
import subprocess
import time
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[3]
OUT_DIR = Path(__file__).resolve().parent
PROJECT_ROOT_STR = str(REPO_ROOT.resolve())

# Strip ANSI escapes and any configured worker hostnames or IPv4 addresses defensively.
ANSI_RE = re.compile(r"\x1b\[[0-9;]*m")
IP_RE = re.compile(r"\b\d{1,3}(?:\.\d{1,3}){3}\b")
QUEUE_TIMEOUT_RE = re.compile(
    r"^(?P<ts>\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d+Z)\s+WARN\s+rchd::api:\s+Queue timeout after (?P<wait>\d+)s for project (?P<proj>franken_chemistry\S*)"
)
OWNER_EXCL_RE = re.compile(
    r"^(?P<ts>\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d+Z)\s+INFO\s+rchd::api:\s+Keeping project off worker: another owner holds its source there"
)


def load_worker_names() -> set[str]:
    """Read worker IDs from ~/.config/rch/workers.toml solely to redact them (never emit them)."""
    names: set[str] = set()
    wpath = Path.home() / ".config/rch/workers.toml"
    if wpath.is_file():
        for line in wpath.read_text(errors="replace").splitlines():
            m = re.match(r'\s*id\s*=\s*"([^"]+)"', line)
            if m:
                names.add(m.group(1))
    return names


def build_redactor(worker_names: set[str]) -> re.Pattern[str] | None:
    if not worker_names:
        return None
    escaped = sorted((re.escape(n) for n in worker_names if n), key=len, reverse=True)
    return re.compile(r"\b(?:" + "|".join(escaped) + r")\b")


def sanitize(text: str, redactor: re.Pattern[str] | None) -> str:
    s = IP_RE.sub("<ip>", text)
    if redactor is not None:
        s = redactor.sub("rch-worker", s)
    return s


def classify_command(kind_or_cmd: str) -> str:
    s = kind_or_cmd.lower()
    if "mutants" in s or "mutation_audit" in s:
        return "mutants"
    if "clippy" in s or s == "cargo_clippy":
        return "clippy"
    if "check" in s or s == "cargo_check":
        return "check"
    if "test" in s or s == "cargo_test":
        return "test"
    if "build" in s or "run" in s or s == "cargo_build":
        return "build"
    return "other"


def git_rev() -> str:
    return subprocess.check_output(
        ["git", "-C", str(REPO_ROOT), "rev-parse", "HEAD"], text=True
    ).strip()


def b3_bytes(payload: bytes) -> str:
    proc = subprocess.run(
        ["b3sum", "--no-names", "-"],
        input=payload,
        capture_output=True,
        check=True,
    )
    return f"b3:{proc.stdout.decode().strip()}"


def collect(hours: float) -> dict[str, Any]:
    now = dt.datetime.now(dt.timezone.utc)
    cutoff = now - dt.timedelta(hours=hours)
    cutoff_ts = cutoff.timestamp()
    cutoff_ms = int(cutoff_ts * 1000)

    worker_names = load_worker_names()
    redactor = build_redactor(worker_names)

    # 1. Completed history ring buffers (for timing & exact command strings keyed by build_id)
    history_by_id: dict[str, dict[str, Any]] = {}
    for hp in (
        Path.home() / "Library/Caches/rch/rch.history.jsonl",
        Path.home() / "Library/Caches/rch/history.json",
    ):
        if not hp.is_file():
            continue
        raw = hp.read_text(errors="replace")
        entries: list[Any] = []
        if hp.suffix == ".jsonl":
            for line in raw.splitlines():
                line = line.strip()
                if not line:
                    continue
                try:
                    entries.append(json.loads(line))
                except Exception:
                    pass
        else:
            try:
                parsed = json.loads(raw)
                if isinstance(parsed, list):
                    entries.extend(parsed)
            except Exception:
                pass
        for o in entries:
            if not isinstance(o, dict):
                continue
            if "franken_chemistry" not in json.dumps(o):
                continue
            bid = str(o.get("id", ""))
            if bid:
                history_by_id[bid] = o

    # 2. Durable job-leases filtered by mtime and exact project_root
    jl_dir = Path.home() / ".local/state/rch/job-leases"
    leases_by_key: dict[str, dict[str, Any]] = {}
    if jl_dir.is_dir():
        for entry in os.scandir(jl_dir):
            if not entry.name.endswith(".json"):
                continue
            try:
                st = entry.stat()
                if st.st_mtime < cutoff_ts:
                    continue
                txt = Path(entry.path).read_text(errors="replace")
            except (FileNotFoundError, OSError):
                continue
            if "franken_chemistry" not in txt:
                continue
            try:
                obj = json.loads(txt)
            except Exception:
                continue
            rec = obj.get("recovery") or {}
            proj_root = str(rec.get("project_root") or "")
            source_roots = rec.get("source_roots") or []
            if (
                PROJECT_ROOT_STR not in proj_root
                and "franken_chemistry" not in proj_root
                and not any("franken_chemistry" in str(r) for r in source_roots)
            ):
                continue

            ident = obj.get("identity") or {}
            wid = str(ident.get("local_wrapper_id") or entry.name)
            bid = ident.get("remote_build_id")
            dedup_key = f"build:{bid}" if bid is not None else f"wrap:{wid}"

            birth_s = (
                (obj.get("process_birth") or {}).get("start", {}).get("seconds")
            )
            hb_ms = obj.get("heartbeat_unix_ms")
            if isinstance(birth_s, (int, float)) and birth_s > 0:
                start_ts = float(birth_s)
            else:
                start_ts = st.st_mtime
            if isinstance(hb_ms, (int, float)) and hb_ms > 0:
                end_ts = float(hb_ms) / 1000.0
            else:
                end_ts = st.st_mtime
            wall_s = max(0.0, end_ts - start_ts)

            phase = str(obj.get("phase") or "unknown")
            state = str(obj.get("state") or "unknown")
            exit_code = obj.get("exit_code")
            if exit_code is None and isinstance(rec, dict):
                exit_code = rec.get("exit_code")
            exec_started = bool(rec.get("execution_started")) if isinstance(rec, dict) else False

            kind_raw = str(rec.get("kind") or "")
            hist = history_by_id.get(str(bid)) if bid is not None else None
            cmd_class = classify_command(
                str(hist.get("command")) if hist else kind_raw
            )

            # Determine outcome & refusal code
            if phase == "disk_admission_refused":
                outcome = "REFUSED"
                refusal_code = "RCH-E330/disk_admission_refused"
            elif phase == "cpu_admission_refused":
                outcome = "REFUSED"
                refusal_code = "RCH-CPU/cpu_admission_refused"
            elif state == "finished" and exit_code == 0:
                outcome = "PASS"
                refusal_code = None
            elif state == "finished" and exit_code == 137:
                outcome = "TIMEOUT"
                refusal_code = "RCH-DEADLINE-137"
            elif state == "finished" and exit_code == 120:
                outcome = "REFUSED"
                refusal_code = "RCH-ADMISSION-120"
            elif state == "finished" and exit_code in (1, 2, 101):
                outcome = "BUILD_OR_TEST_FAIL"
                refusal_code = f"CARGO-EXIT-{exit_code}"
            elif state == "running" and phase in ("sync_up", "execute", "finalize"):
                outcome = "IN_FLIGHT_OR_STALE"
                refusal_code = f"PHASE-{phase}"
            else:
                outcome = "OTHER"
                refusal_code = f"{state}:{phase}:exit={exit_code}"

            record = {
                "source": "job_lease",
                "record_id": dedup_key,
                "ts": dt.datetime.fromtimestamp(end_ts, tz=dt.timezone.utc).strftime(
                    "%Y-%m-%dT%H:%M:%SZ"
                ),
                "command_class": cmd_class,
                "raw_kind": kind_raw or "unknown",
                "outcome": outcome,
                "refusal_code": refusal_code,
                "exit_code": exit_code,
                "execution_started": exec_started,
                "queue_wait_s": None,
                "wall_s": round(wall_s, 1),
                "strict_remote": bool(obj.get("strict_remote")),
            }
            # Keep the most terminal record if duplicate build_id exists (e.g. finished > running).
            prev = leases_by_key.get(dedup_key)
            if prev is None or (prev["outcome"] == "IN_FLIGHT_OR_STALE" and outcome != "IN_FLIGHT_OR_STALE"):
                leases_by_key[dedup_key] = record

    # 3. Pre-execution admission/proof incidents (incidents.jsonl)
    incidents: list[dict[str, Any]] = []
    inc_path = Path.home() / ".local/state/rch/incidents.jsonl"
    if inc_path.is_file():
        for idx, line in enumerate(inc_path.read_text(errors="replace").splitlines()):
            if "franken_chemistry" not in line:
                continue
            try:
                o = json.loads(line)
            except Exception:
                continue
            ts_ms = o.get("occurred_at_unix_ms") or 0
            if ts_ms < cutoff_ms:
                continue
            cmd_fp = sanitize(str(o.get("command_fingerprint") or ""), redactor)
            incidents.append(
                {
                    "source": "incident",
                    "record_id": f"inc:{ts_ms}:{idx}",
                    "ts": dt.datetime.fromtimestamp(ts_ms / 1000.0, tz=dt.timezone.utc).strftime(
                        "%Y-%m-%dT%H:%M:%SZ"
                    ),
                    "command_class": classify_command(cmd_fp),
                    "raw_kind": str(o.get("event_type") or "incident"),
                    "outcome": "REFUSED",
                    "refusal_code": str(o.get("reason_code") or "RCH-INCIDENT"),
                    "exit_code": None,
                    "execution_started": False,
                    "queue_wait_s": None,
                    "wall_s": 0.0,
                    "strict_remote": not bool(o.get("local_fallback_allowed")),
                }
            )

    # 4. Daemon queue timeouts and source-owner exclusions (daemon.log)
    daemon_events: list[dict[str, Any]] = []
    dlog = Path.home() / ".config/rch/logs/daemon.log"
    if dlog.is_file():
        for idx, line in enumerate(dlog.open("r", errors="replace")):
            if "franken_chemistry" not in line:
                continue
            s = ANSI_RE.sub("", line).strip()
            m_qt = QUEUE_TIMEOUT_RE.match(s)
            if m_qt:
                ts_dt = dt.datetime.fromisoformat(m_qt.group("ts").replace("Z", "+00:00"))
                if ts_dt < cutoff:
                    continue
                wait_s = int(m_qt.group("wait"))
                daemon_events.append(
                    {
                        "source": "daemon_log",
                        "record_id": f"daemon:qtimeout:{idx}",
                        "ts": ts_dt.strftime("%Y-%m-%dT%H:%M:%SZ"),
                        "command_class": "other",
                        "raw_kind": "queue_timeout",
                        "outcome": "QUEUE_TIMEOUT",
                        "refusal_code": f"QUEUE-TIMEOUT-{wait_s}s",
                        "exit_code": None,
                        "execution_started": False,
                        "queue_wait_s": wait_s,
                        "wall_s": float(wait_s),
                        "strict_remote": True,
                    }
                )
                continue
            m_oe = OWNER_EXCL_RE.match(s)
            if m_oe:
                ts_dt = dt.datetime.fromisoformat(m_oe.group("ts").replace("Z", "+00:00"))
                if ts_dt < cutoff:
                    continue
                daemon_events.append(
                    {
                        "source": "daemon_log",
                        "record_id": f"daemon:owner_excl:{idx}",
                        "ts": ts_dt.strftime("%Y-%m-%dT%H:%M:%SZ"),
                        "command_class": "other",
                        "raw_kind": "source_owner_exclusion",
                        "outcome": "WORKER_EXCLUDED",
                        "refusal_code": "RCH-SOURCE-OWNER-EXCLUSION",
                        "exit_code": None,
                        "execution_started": False,
                        "queue_wait_s": None,
                        "wall_s": 0.0,
                        "strict_remote": True,
                    }
                )

    all_records = sorted(
        list(leases_by_key.values()) + incidents + daemon_events,
        key=lambda r: (r["ts"], r["record_id"]),
    )
    return {
        "window_start": cutoff.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "window_end": now.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "hours": hours,
        "records": all_records,
        "worker_names_checked": len(worker_names),
        "redactor": redactor,
    }


def emit_log(records: list[dict[str, Any]], out_path: Path, redactor: re.Pattern[str] | None) -> int:
    rev = git_rev()
    ts_now = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    run_id = f"fw79-04-fleet-{ts_now}"
    lines: list[str] = []
    for rec in records:
        canon = json.dumps(rec, sort_keys=True, separators=(",", ":")).encode("utf-8")
        # Map internal outcome to strict §56.0 non-journey vocabulary (PASS | PENDING | FAIL | Unavailable | gated).
        if rec["outcome"] == "PASS":
            s56_outcome = "PASS"
        elif rec["outcome"] == "WORKER_EXCLUDED":
            s56_outcome = "Unavailable"
        else:
            s56_outcome = "FAIL"
        row = {
            "run": run_id,
            "ts": rec["ts"],
            "git_rev": rev,
            "bead": "BD-003",
            "fw_bead": "FW-79.04",
            "stage": "FW-79.04/fleet",
            "crate": None,
            "journey": None,
            "colour": None,
            "policy": None,
            "grants": [],
            "refusal": None,
            "rch_refusal_code": rec["refusal_code"],
            "budget": {"cores": 1, "rss_mib": 256, "wall_s": 60},
            "elapsed_ms": max(1, int(round((rec["wall_s"] or 0.0) * 1000))),
            "inputs": {"event_record": b3_bytes(canon)},
            "outcome": s56_outcome,
            "source": rec["source"],
            "record_id": rec["record_id"],
            "command_class": rec["command_class"],
            "job_outcome": rec["outcome"],
            "queue_wait_s": rec["queue_wait_s"],
            "wall_s": rec["wall_s"],
            "execution_started": rec["execution_started"],
        }
        line = sanitize(json.dumps(row, sort_keys=True), redactor)
        lines.append(line)
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return len(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--hours", type=float, default=24.0)
    parser.add_argument("--emit-log", type=Path, default=None)
    args = parser.parse_args()

    res = collect(args.hours)
    records = res["records"]
    print(f"Window: {res['window_start']} -> {res['window_end']} ({res['hours']}h)")
    print(f"Total franken_chemistry records: {len(records)}")
    print("By source:", collections.Counter(r["source"] for r in records).most_common())
    print("By outcome:", collections.Counter(r["outcome"] for r in records).most_common())
    print("By command_class:", collections.Counter(r["command_class"] for r in records).most_common())
    print("By refusal_code:", collections.Counter(r["refusal_code"] for r in records if r["refusal_code"]).most_common())

    leases = [r for r in records if r["source"] == "job_lease"]
    print(f"\nDurable job-leases ({len(leases)} unique):")
    print("  outcomes:", collections.Counter(r["outcome"] for r in leases).most_common())
    print("  command_class x outcome:", collections.Counter((r["command_class"], r["outcome"]) for r in leases).most_common())
    print("  refusal_code:", collections.Counter(r["refusal_code"] for r in leases if r["refusal_code"]).most_common())
    waits = [r["queue_wait_s"] for r in records if r["queue_wait_s"] is not None]
    if waits:
        waits_s = sorted(waits)
        print(f"Queue timeouts ({len(waits_s)}): min={waits_s[0]}s med={waits_s[len(waits_s)//2]}s max={waits_s[-1]}s total={sum(waits_s)}s")
    walls = [r["wall_s"] for r in leases if r["outcome"] == "PASS"]
    if walls:
        walls_s = sorted(walls)
        print(f"Passed lease wall_s ({len(walls_s)}): min={walls_s[0]}s med={walls_s[len(walls_s)//2]}s max={walls_s[-1]}s")
    ref_walls = [r["wall_s"] for r in leases if r["outcome"] == "REFUSED"]
    if ref_walls:
        rw = sorted(ref_walls)
        print(f"Refused lease wasted wall_s ({len(rw)}): min={rw[0]}s med={rw[len(rw)//2]}s max={rw[-1]}s total={round(sum(rw),1)}s")

    if args.emit_log is not None:
        n = emit_log(records, args.emit_log, res["redactor"])
        print(f"\nWrote {n} §56.0 JSONL rows to {args.emit_log}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
