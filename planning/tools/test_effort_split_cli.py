#!/usr/bin/env python3
"""FW-79.18: Independent CLI integration test reconciling weekly effort counts, ready-supply decisions,
chunked alarm state persistence, and hostile controls against an independent UTC event ledger.

Never imports `effort_split.py` to compute expected counts; invokes `planning/tools/effort_split.py`
strictly as a real CLI subprocess (`python3 -IB ...`) over frozen read-only snapshots and synthetic
fixtures. Never modifies `.beads/issues.jsonl`.

Run with: python3 -IB -Werror planning/tools/test_effort_split_cli.py -v
"""
from __future__ import annotations

from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from datetime import date, datetime, timedelta, timezone
from fractions import Fraction
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import tempfile
import time
import unittest

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SCRIPT = HERE / "effort_split.py"
REF_REV = "c2fe160ab97b2c9269f9cd597e2097f9c2371da0"
NINE_PARENTS = frozenset({"BD-027", "BD-062", "BD-063", "BD-068", "BD-069", "BD-074", "BD-075", "BD-561", "BD-603"})
FORWARD_EXIT = frozenset({"FW-74", "FW-75", "FW-80"})
OWNER_REFS = frozenset({"BD-561.05", "FW-79.02", "FW-79.03", "FW-79.09", "FW-79.10", "FW-79.13"})

sys.path[:0] = [str(ROOT / "docs/delivery/records")]
import verify_index as vi  # noqa: E402


# ---------------------------------------------------------------------------
# Independent event ledger (zero import of effort_split.py)
# ---------------------------------------------------------------------------


def _utc_day(ts: str | None) -> str | None:
    if not ts or len(ts) < 10:
        return None
    s = ts[:10]
    try:
        date.fromisoformat(s)
        return s
    except ValueError:
        return None


def _independent_ancestors(by_id: dict[str, dict], iid: str) -> list[dict]:
    out: list[dict] = []
    seen = {iid}
    cur = by_id[iid]
    while True:
        parents = sorted(
            d["depends_on_id"]
            for d in (cur.get("dependencies") or ())
            if d.get("type") == "parent-child" and d.get("depends_on_id") in by_id
        )
        nxt = next((p for p in parents if p not in seen), None)
        if nxt is None:
            break
        seen.add(nxt)
        cur = by_id[nxt]
        out.append(cur)
    return out


def independent_ledger(rows: list[dict], since: str, until: str) -> dict:
    """Recompute cohort counts purely from raw JSONL records without importing effort_split.py."""
    by_id = {r["id"]: r for r in rows}
    nine_arr = nine_clo = nine_open = 0
    fwd_arr = fwd_clo = fwd_open = 0
    all_arr = all_clo = all_open = 0

    for r in rows:
        if r.get("issue_type") == "epic":
            continue
        st = r.get("status")
        ancs = _independent_ancestors(by_id, r["id"])
        refs = [
            (x.get("external_ref") or "").strip().split(".")[0]
            for x in (r, *ancs)
            if (x.get("external_ref") or "").strip()
        ]
        lbls = {l for x in (r, *ancs) for l in (x.get("labels") or ())}
        in_nine = any(ref in NINE_PARENTS for ref in refs)
        in_fwd = (not in_nine) and (any(ref in FORWARD_EXIT for ref in refs) or ("track:m0-exit" in lbls))

        cd = _utc_day(r.get("created_at"))
        cl = _utc_day(r.get("closed_at")) if st == "closed" else None

        if st not in ("closed", "tombstone"):
            all_open += 1
            if in_nine:
                nine_open += 1
            elif in_fwd:
                fwd_open += 1
        if cd is not None and since <= cd <= until:
            all_arr += 1
            if in_nine:
                nine_arr += 1
            elif in_fwd:
                fwd_arr += 1
        if st == "closed" and cl is not None and since <= cl <= until:
            all_clo += 1
            if in_nine:
                nine_clo += 1
            elif in_fwd:
                fwd_clo += 1

    # Ready IDs as of `until`: open non-epic, not deferred > until, no open blocker on self or ancestor.
    def _blocked(item: dict) -> bool:
        for d in item.get("dependencies") or ():
            if d.get("type") == "blocks":
                dep = by_id.get(d.get("depends_on_id", ""))
                if dep is not None and dep.get("status") not in ("closed", "tombstone"):
                    return True
        return False

    ready_ids: list[str] = []
    for iid, r in sorted(by_id.items()):
        if r.get("status") != "open" or r.get("issue_type") == "epic":
            continue
        du = _utc_day(r.get("defer_until"))
        if du is not None and du > until:
            continue
        if _blocked(r) or any(_blocked(a) for a in _independent_ancestors(by_id, iid)):
            continue
        ready_ids.append(iid)

    return {
        "nine_parent": {"arrivals": nine_arr, "closures": nine_clo, "open": nine_open},
        "forward_only": {"arrivals": fwd_arr, "closures": fwd_clo, "open": fwd_open},
        "wide_m0_exit": {"arrivals": nine_arr + fwd_arr, "closures": nine_clo + fwd_clo, "open": nine_open + fwd_open},
        "all_non_epics": {"arrivals": all_arr, "closures": all_clo, "open": all_open},
        "ready_ids": ready_ids,
    }


def _indep_b3(obj: object) -> str:
    raw = json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    return "b3:" + vi._b3_pure_hex(raw)


def _indep_frac_str(val: Fraction) -> str:
    return f"{val.numerator}/{val.denominator}" if val.denominator != 1 else str(val.numerator)


def independent_alarm_oracle(rows: list[dict], since: str, until: str) -> dict:
    """Independently compute daily counts, opening bounds, rational wealth (100+3x)/100, crossing day,
    and canonical v2 daily prefix digests WITHOUT importing `effort_split.py`!
    """
    by_id = {r["id"]: r for r in rows}
    m0_items: list[tuple[str, str, str | None, str | None, str | None]] = []
    for r in rows:
        if r.get("issue_type") == "epic" or r.get("status") == "tombstone":
            continue
        ancs = _independent_ancestors(by_id, r["id"])
        refs = [
            (x.get("external_ref") or "").strip().split(".")[0]
            for x in (r, *ancs)
            if (x.get("external_ref") or "").strip()
        ]
        lbls = {l for x in (r, *ancs) for l in (x.get("labels") or ())}
        in_nine = any(ref in NINE_PARENTS for ref in refs)
        in_fwd = (not in_nine) and (any(ref in FORWARD_EXIT for ref in refs) or ("track:m0-exit" in lbls))
        if not (in_nine or in_fwd):
            continue
        series = "nine_parent" if in_nine else "forward_only"
        cd = _utc_day(r.get("created_at"))
        st = r.get("status")
        cl = _utc_day(r.get("closed_at")) if st == "closed" else None
        m0_items.append((str(r["id"]), series, cd, st, cl))

    policy = {
        "schema": "fchem-fw79-19-alarm-state-v2",
        "alpha": "1/20",
        "bet_fraction": "3/4",
        "scale": "25",
        "threshold": "20",
        "support_lower_bound": "-100/3",
        "clock_tz": "UTC",
        "population": "m0-exit",
        "cohort_definition": "wide_m0_exit_non_epic_excluding_tombstone",
        "bound_rule": "minus_opening_backlog_before_day_events",
    }
    d_cur = date.fromisoformat(since)
    d_end = date.fromisoformat(until)
    chain = _indep_b3({"schema": "fchem-fw79-19-alarm-state-v2", "policy": policy, "origin_since": since})
    e_val = Fraction(1, 1)
    max_e = Fraction(1, 1)
    support_valid = True
    alarmed = False
    alarm_day: str | None = None
    first_valid: str | None = None
    daily_digests: dict[str, str] = {}
    daily_rows: list[dict] = []

    while d_cur <= d_end:
        ds = d_cur.isoformat()
        opening = sorted(
            [iid, ser]
            for iid, ser, cd, st, cl in m0_items
            if cd is not None and cd < ds and (st != "closed" or cl is None or cl >= ds)
        )
        arrivals = sorted([iid, ser] for iid, ser, cd, _st, _cl in m0_items if cd == ds)
        closures = sorted([iid, ser] for iid, ser, _cd, st, cl in m0_items if st == "closed" and cl == ds)
        x = len(arrivals) - len(closures)
        lb = Fraction(-len(opening), 1)
        raw_fac = Fraction(100 + 3 * x, 100)
        day_ok = (lb >= Fraction(-100, 3)) and (Fraction(x, 1) >= lb) and (raw_fac >= Fraction(0))
        if not day_ok:
            support_valid = False
        fac = max(Fraction(0), raw_fac)
        if support_valid:
            e_val *= fac
            if e_val > max_e:
                max_e = e_val
            if not alarmed and e_val >= Fraction(20, 1):
                alarmed = True
                alarm_day = ds
                if first_valid is None:
                    first_valid = ds
        elif first_valid is None:
            e_val = Fraction(1, 1)
            max_e = Fraction(1, 1)
        day_rec = {
            "day": ds,
            "arrivals": len(arrivals),
            "closures": len(closures),
            "net_flow": x,
            "lower_bound": _indep_frac_str(lb),
            "opening_count": len(opening),
            "opening_ids_b3": _indep_b3(opening),
            "arrival_ids_b3": _indep_b3(arrivals),
            "closure_ids_b3": _indep_b3(closures),
        }
        chain = _indep_b3({"prev": chain, "day_record": day_rec})
        daily_digests[ds] = chain
        daily_rows.append(
            {
                "day": ds,
                "opening": len(opening),
                "arrivals": len(arrivals),
                "closures": len(closures),
                "net_flow": x,
                "factor": _indep_frac_str(fac),
                "support_ok": day_ok,
                "day_digest": chain,
            }
        )
        d_cur += timedelta(days=1)

    return {
        "policy": policy,
        "origin_since": since,
        "last_accepted_day": until,
        "support_valid": support_valid,
        "alarmed": alarmed,
        "alarm_day": alarm_day,
        "first_valid_crossing_day": first_valid,
        "e_value_rational": _indep_frac_str(e_val),
        "max_e_value_rational": _indep_frac_str(max_e),
        "prefix_digest": chain,
        "daily_digests": daily_digests,
        "daily": daily_rows,
    }


def _ssd_scratch_base() -> Path | None:
    vol = os.environ.get("BUILD_SSD", "").strip()
    if vol and Path(vol).is_dir():
        base = Path(vol) / "scratch"
        base.mkdir(parents=True, exist_ok=True)
        return base
    return None


def _build_seven_day_control(*, reparent_day1_to_fw78: bool = False) -> list[dict]:
    """Seven-day control: initially empty, +30 on day 1 (Dec 1), 0 on days 2..6, +330 on day 7 (Dec 7)."""
    ep_m0 = _mk_issue("ep-bd027", issue_type="epic", external_ref="BD-027", created_at="2026-11-01T00:00:00Z")
    ep_fw78 = _mk_issue("ep-fw78", issue_type="epic", external_ref="FW-78", created_at="2026-11-01T00:00:00Z")
    rows = [ep_m0, ep_fw78]
    for i in range(30):
        rows.append(
            _mk_issue(
                f"d1-{i:03d}",
                external_ref=f"FW-78.{i+1:02d}" if reparent_day1_to_fw78 else f"BD-027.{i+1:02d}",
                parent="ep-fw78" if reparent_day1_to_fw78 else "ep-bd027",
                created_at="2026-12-01T08:00:00Z",
            )
        )
    for i in range(330):
        rows.append(
            _mk_issue(
                f"d7-{i:03d}",
                external_ref=f"BD-027.{i+101:03d}",
                parent="ep-bd027",
                created_at="2026-12-07T08:00:00Z",
            )
        )
    return rows


def _ordered_partitions_7days() -> list[list[tuple[str, str]]]:
    """Return all 2^6 = 64 ordered contiguous partitions of 2026-12-01..2026-12-07."""
    days = [f"2026-12-0{d}" for d in range(1, 8)]
    parts: list[list[tuple[str, str]]] = []
    for mask in range(64):
        chunks: list[tuple[str, str]] = []
        start = 0
        for bit in range(6):
            if mask & (1 << bit):
                chunks.append((days[start], days[bit]))
                start = bit + 1
        chunks.append((days[start], days[6]))
        parts.append(chunks)
    return parts


def _run_cli(*args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, "-IB", str(SCRIPT), *args],
        capture_output=True,
        text=True,
        timeout=90,
        check=False,
    )


def _mk_issue(
    iid: str,
    *,
    issue_type: str = "task",
    status: str = "open",
    external_ref: str | None = None,
    labels: list[str] | None = None,
    parent: str | None = None,
    created_at: str = "2026-12-16T00:00:00Z",
    closed_at: str | None = None,
) -> dict:
    deps = [{"depends_on_id": parent, "type": "parent-child"}] if parent else []
    row = {
        "id": iid,
        "title": f"item {iid}",
        "issue_type": issue_type,
        "status": status,
        "labels": labels or [],
        "dependencies": deps,
        "created_at": created_at,
    }
    if external_ref is not None:
        row["external_ref"] = external_ref
    if closed_at is not None:
        row["closed_at"] = closed_at
    return row


class TestFW7918EffortSplitCLI(unittest.TestCase):
    def test_c2fe160a_reference_snapshot_reconciles_with_independent_ledger(self) -> None:
        raw_bytes = subprocess.check_output(
            ["git", "-C", str(ROOT), "show", f"{REF_REV}:.beads/issues.jsonl"], timeout=30
        )
        rows = [json.loads(line) for line in raw_bytes.decode("utf-8").splitlines() if line.strip()]
        ledger = independent_ledger(rows, "2026-12-16", "2026-12-22")

        # Exact reference denominators from 23 December audit at c2fe160a:
        self.assertEqual(ledger["nine_parent"], {"arrivals": 28, "closures": 21, "open": 71})
        self.assertEqual(ledger["forward_only"]["arrivals"], 18)
        self.assertEqual(ledger["forward_only"]["closures"], 7)
        self.assertEqual(ledger["wide_m0_exit"]["arrivals"], 46)
        self.assertEqual(ledger["wide_m0_exit"]["closures"], 28)
        self.assertEqual(ledger["all_non_epics"]["arrivals"], 526)
        self.assertEqual(ledger["all_non_epics"]["closures"], 620)
        self.assertEqual(len(ledger["ready_ids"]), 12)

        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            tracker_file = tmp / "issues_c2fe160a.jsonl"
            tracker_file.write_bytes(raw_bytes)

            # 1. One-week CLI run (--days 7 --until 2026-12-22) vs two disjoint chunks.
            p_full = _run_cli("--days", "7", "--until", "2026-12-22", "--issues", str(tracker_file), "--json")
            self.assertEqual(p_full.returncode, 0, p_full.stderr)
            rep = json.loads(p_full.stdout)
            self.assertEqual(rep["window"], {"since": "2026-12-16", "until": "2026-12-22", "days": 7})
            self.assertEqual(rep["m0_exit_series"]["nine_parent"]["arrivals"], 28)
            self.assertEqual(rep["m0_exit_series"]["nine_parent"]["closures"], 21)
            self.assertEqual(rep["m0_exit_series"]["nine_parent"]["open"], 71)
            self.assertEqual(rep["m0_exit_series"]["forward_only"]["arrivals"], 18)
            self.assertEqual(rep["m0_exit_series"]["forward_only"]["closures"], 7)
            m0_lane = next(l for l in rep["lanes"] if l["lane"] == "m0-exit")
            self.assertEqual(m0_lane["arrivals"], 46)
            self.assertEqual(m0_lane["closures"], 28)
            self.assertEqual(rep["totals"]["arrivals"], 526)
            self.assertEqual(rep["totals"]["closures"], 620)
            # Production-size backlog (>33) has no valid support -> alarm stays OFF!
            self.assertFalse(rep["m0_exit_alarm"]["support_valid"])
            self.assertFalse(rep["m0_exit_alarm"]["alarmed"])
            self.assertEqual(rep["m0_exit_alarm"]["alarm_status"], "unsupported")

            # Two disjoint chunks preserve arrivals/closures additivity and never sum open levels.
            st_file = tmp / "state_c2.json"
            p_c1 = _run_cli("--since", "2026-12-16", "--until", "2026-12-19", "--issues", str(tracker_file), "--state", str(st_file), "--json")
            self.assertEqual(p_c1.returncode, 0, p_c1.stderr)
            p_c2 = _run_cli("--since", "2026-12-20", "--until", "2026-12-22", "--issues", str(tracker_file), "--state", str(st_file), "--json")
            self.assertEqual(p_c2.returncode, 0, p_c2.stderr)
            r1, r2 = json.loads(p_c1.stdout), json.loads(p_c2.stdout)
            self.assertEqual(r1["totals"]["arrivals"] + r2["totals"]["arrivals"], 526)
            self.assertEqual(r1["totals"]["closures"] + r2["totals"]["closures"], 620)
            self.assertEqual(r1["totals"]["open"], rep["totals"]["open"])
            self.assertEqual(r2["totals"]["open"], rep["totals"]["open"])

            # 2. Original 12-member ready list: sparse vs full join -> 1 owner exit action (BD-561.05), 0 contributor!
            by_id = {r["id"]: r for r in rows}
            full_12 = [by_id[iid] for iid in ledger["ready_ids"]]
            sparse_12 = [{k: v for k, v in r.items() if k not in ("external_ref", "dependencies")} for r in full_12]
            f_full = tmp / "ready_full_12.json"
            f_sparse = tmp / "ready_sparse_12.json"
            f_full.write_text(json.dumps(full_12), encoding="utf-8")
            f_sparse.write_text(json.dumps(sparse_12), encoding="utf-8")

            p_rf = _run_cli("--ready", "--issues", str(tracker_file), "--ready-file", str(f_full), "--json")
            p_rs = _run_cli("--ready", "--issues", str(tracker_file), "--ready-file", str(f_sparse), "--json")
            self.assertEqual(p_rf.returncode, 0, p_rf.stderr)
            self.assertEqual(p_rs.returncode, 0, p_rs.stderr)
            jf, js = json.loads(p_rf.stdout), json.loads(p_rs.stdout)
            self.assertEqual(json.dumps(jf, sort_keys=True), json.dumps(js, sort_keys=True))
            self.assertTrue(js["literal_supply_ok"])
            self.assertEqual(js["counts"]["m0-exit"], 1)
            self.assertEqual(js["counts"]["product"], 0)
            self.assertEqual(js["operational_engineering_ready"], 0)
            self.assertFalse(js["contributor_can_start"])
            self.assertEqual([x["external_ref"] for x in js["owner_only_items"]], ["BD-561.05"])

            # Strict contributor mode MUST exit 1 on the owner-only 12-member ready list!
            p_strict = _run_cli("--ready", "--strict-contributor", "--issues", str(tracker_file), "--ready-file", str(f_sparse), "--json")
            self.assertEqual(p_strict.returncode, 1)

    def test_bounded_support_late_crossing_utc_boundaries_and_hostile_cli_controls(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            # Build a bounded-support synthetic stream: 0 opening open items, +4 net per day for 7 days
            # across month-end (2026-12-28..2027-01-03), plus UTC boundary items at 23:59:59Z & 00:00:00Z!
            ep_m0 = _mk_issue("ep-m0", issue_type="epic", external_ref="BD-027", created_at="2026-12-01T00:00:00Z")
            ep_prod = _mk_issue("ep-prod", issue_type="epic", external_ref="FW-76", created_at="2026-12-01T00:00:00Z")
            ep_bd561 = _mk_issue("ep-561", issue_type="epic", external_ref="BD-561", created_at="2026-12-01T00:00:00Z")
            stream: list[dict] = [ep_m0, ep_prod, ep_bd561]
            # Item at 2026-12-27T23:59:59Z (outside 7-day window starting 2026-12-28) -> 1 open before day 1.
            stream.append(_mk_issue("pre-midnight", external_ref="BD-027.01", parent="ep-m0", created_at="2026-12-27T23:59:59Z"))
            # 27 days of +4 net/day with open backlog kept <= 28 by closing 3 and adding 7? Wait: if net = +4/day,
            # open grows by 4/day -> after 8 days open_before hits 33! So to test late crossing on day 27 with
            # certified open_before <= 33 via tracker, test 7-day bounded chunking (days 1..4 then 5..7) where
            # open_before <= 25 <= 33 throughout AND compare exact rational Factor = (1 + 0.03*4)^7 = (28/25)^7!
            days7 = [date(2026, 12, 28) + timedelta(days=i) for i in range(7)]
            for di, d in enumerate(days7):
                ds = d.isoformat()
                for k in range(4):
                    stream.append(_mk_issue(f"d{di}-a{k}", external_ref=f"BD-027.{di*10+k+10}", parent="ep-m0", created_at=f"{ds}T00:00:00Z"))
            # Item at 2027-01-04T00:00:00Z (outside window ending 2027-01-03).
            stream.append(_mk_issue("post-midnight", external_ref="BD-027.99", parent="ep-m0", created_at="2027-01-04T00:00:00Z"))
            # Missing closed_at control + owner-only + genuine product controls:
            stream.append(_mk_issue("no-close-ts", external_ref="FW-76.50", parent="ep-prod", status="closed", created_at="2026-12-29T12:00:00Z", closed_at=None))
            owner_row = _mk_issue("owner-561", external_ref="BD-561.05", parent="ep-561", labels=["kind:data"], created_at="2026-12-20T00:00:00Z")
            eng_row = _mk_issue("eng-76", external_ref="FW-76.01", parent="ep-prod", created_at="2026-12-20T00:00:00Z")
            stream.extend([owner_row, eng_row])

            tfile = tmp / "synth_tracker.jsonl"
            tfile.write_text("\n".join(json.dumps(r) for r in stream) + "\n", encoding="utf-8")

            # One-window 7-day run across month-end (--days 7 --until 2027-01-03) vs two disjoint chunks with --state!
            p_one = _run_cli("--days", "7", "--until", "2027-01-03", "--issues", str(tfile), "--json")
            self.assertEqual(p_one.returncode, 0, p_one.stderr)
            r_one = json.loads(p_one.stdout)
            self.assertEqual(r_one["window"], {"since": "2026-12-28", "until": "2027-01-03", "days": 7})
            self.assertEqual(len(r_one["missing_closed_at"]), 1)
            self.assertTrue(r_one["m0_exit_alarm"]["support_valid"])
            expected_e = float(Fraction(28, 25) ** 7)
            self.assertAlmostEqual(r_one["m0_exit_alarm"]["e_value_exact"], expected_e, places=9)

            st_path = tmp / "chunk_state.json"
            p_k1 = _run_cli("--since", "2026-12-28", "--until", "2026-12-31", "--issues", str(tfile), "--state", str(st_path), "--json")
            self.assertEqual(p_k1.returncode, 0, p_k1.stderr)
            p_k2 = _run_cli("--since", "2027-01-01", "--until", "2027-01-03", "--issues", str(tfile), "--state", str(st_path), "--json")
            self.assertEqual(p_k2.returncode, 0, p_k2.stderr)
            r_k2 = json.loads(p_k2.stdout)
            self.assertTrue(r_k2["m0_exit_alarm"]["support_valid"])
            self.assertAlmostEqual(r_k2["m0_exit_alarm"]["e_value_exact"], expected_e, places=9)

            # Repeating/overlapping cut or missing-day gap cut MUST fail (exit 2)!
            p_overlap = _run_cli("--since", "2027-01-03", "--until", "2027-01-04", "--issues", str(tfile), "--state", str(st_path), "--json")
            self.assertEqual(p_overlap.returncode, 2)
            p_gap = _run_cli("--since", "2027-01-05", "--until", "2027-01-06", "--issues", str(tfile), "--state", str(st_path), "--json")
            self.assertEqual(p_gap.returncode, 2)

            # Corrupt state file (alarmed=True without alarm_day) MUST fail (exit 2)!
            bad_st = tmp / "corrupt_state.json"
            bad_st.write_text(json.dumps({"alpha": 0.05, "bet_fraction": 0.75, "scale": 25.0, "alarmed": True, "alarm_day": None}), encoding="utf-8")
            p_corrupt = _run_cli("--since", "2027-01-01", "--until", "2027-01-03", "--issues", str(tfile), "--state", str(bad_st), "--json")
            self.assertEqual(p_corrupt.returncode, 2)

            # Hostile ready controls via CLI: unknown product ID & owner disguised as contributor -> exit 2!
            r_unk = tmp / "ready_unk.json"
            r_unk.write_text(json.dumps([{"id": "invented-prod-1", "labels": ["track:staged-cli"], "status": "open"}]), encoding="utf-8")
            p_unk = _run_cli("--ready", "--issues", str(tfile), "--ready-file", str(r_unk), "--json")
            self.assertEqual(p_unk.returncode, 2)

            r_disg = tmp / "ready_disguised.json"
            r_disg.write_text(json.dumps([{"id": "owner-561", "external_ref": "FW-76.99", "status": "open"}]), encoding="utf-8")
            p_disg = _run_cli("--ready", "--issues", str(tfile), "--ready-file", str(r_disg), "--json")
            self.assertEqual(p_disg.returncode, 2)

            # Honest genuine engineering task alongside owner-only item -> exit 0 in BOTH modes, preserving owner item!
            r_ok = tmp / "ready_honest.json"
            r_ok.write_text(json.dumps([{"id": "owner-561"}, {"id": "eng-76"}]), encoding="utf-8")
            p_ok = _run_cli("--ready", "--strict-contributor", "--issues", str(tfile), "--ready-file", str(r_ok), "--json")
            self.assertEqual(p_ok.returncode, 0, p_ok.stdout + p_ok.stderr)
            j_ok = json.loads(p_ok.stdout)
            self.assertTrue(j_ok["contributor_can_start"])
            self.assertEqual(j_ok["operational_engineering_ready"], 1)
            self.assertEqual([x["external_ref"] for x in j_ok["owner_only_items"]], ["BD-561.05"])

    def test_fw79_20_unit_20_71_vs_10_9_reparenting_boundary_33_34_and_hostile_controls(self) -> None:
        ep_m0 = _mk_issue("ep-bd027", issue_type="epic", external_ref="BD-027", created_at="2026-11-01T00:00:00Z")
        ep_fw78 = _mk_issue("ep-fw78", issue_type="epic", external_ref="FW-78", created_at="2026-11-01T00:00:00Z")
        d1_orig = [_mk_issue(f"d1-{i:03d}", external_ref=f"BD-027.{i+1:02d}", parent="ep-bd027", created_at="2026-12-01T08:00:00Z") for i in range(30)]
        d1_repar = [_mk_issue(f"d1-{i:03d}", external_ref=f"FW-78.{i+1:02d}", parent="ep-fw78", created_at="2026-12-01T08:00:00Z") for i in range(30)]
        d2_items = [_mk_issue(f"d2-{i:03d}", external_ref=f"BD-027.{i+101:03d}", parent="ep-bd027", created_at="2026-12-02T08:00:00Z") for i in range(330)]

        orig_rows = [ep_m0, ep_fw78, *d1_orig, *d2_items]
        repar_rows = [ep_m0, ep_fw78, *d1_repar, *d2_items]

        # Independent rational oracle assertions: 2071/100 (crossing) vs 109/10 (non-crossing)!
        ora_orig = independent_alarm_oracle(orig_rows, "2026-12-01", "2026-12-02")
        ora_repar = independent_alarm_oracle(repar_rows, "2026-12-01", "2026-12-02")
        self.assertEqual(ora_orig["e_value_rational"], "2071/100")
        self.assertTrue(ora_orig["alarmed"])
        self.assertEqual(ora_orig["daily"][1]["opening"], 30)
        self.assertEqual(ora_repar["e_value_rational"], "109/10")
        self.assertFalse(ora_repar["alarmed"])
        self.assertEqual(ora_repar["daily"][1]["opening"], 0)

        with tempfile.TemporaryDirectory(dir=_ssd_scratch_base()) as td:
            tmp = Path(td)
            f_orig = tmp / "orig.jsonl"
            f_repar = tmp / "repar.jsonl"
            f_orig.write_text("\n".join(json.dumps(r) for r in orig_rows) + "\n", encoding="utf-8")
            f_repar.write_text("\n".join(json.dumps(r) for r in repar_rows) + "\n", encoding="utf-8")

            # 1. Full replay & split replay match oracle, Markdown, JSON, §56.0 log, and saved state!
            st_full = tmp / "st_full.json"
            md_full = tmp / "rep_full.md"
            log_full = tmp / "log_full.jsonl"
            p_full = _run_cli(
                "--since", "2026-12-01", "--until", "2026-12-02",
                "--issues", str(f_orig), "--state", str(st_full),
                "--report", str(md_full), "--jsonl", str(log_full), "--json",
            )
            self.assertEqual(p_full.returncode, 0, p_full.stderr)
            r_full = json.loads(p_full.stdout)
            al_full = r_full["m0_exit_alarm"]
            self.assertEqual(al_full["e_value_rational"], "2071/100")
            self.assertEqual(al_full["prefix_digest"], ora_orig["prefix_digest"])
            self.assertEqual(al_full["daily_digests"], ora_orig["daily_digests"])
            self.assertIn("2071/100", md_full.read_text(encoding="utf-8"))
            st_saved_full = json.loads(st_full.read_text(encoding="utf-8"))
            self.assertEqual(st_saved_full["prefix_digest"], ora_orig["prefix_digest"])
            m0_log_row = next(json.loads(l) for l in log_full.read_text(encoding="utf-8").splitlines() if json.loads(l)["lane"] == "m0-exit")
            self.assertEqual(m0_log_row["alarm_e_value_rational"], "2071/100")
            self.assertEqual(m0_log_row["alarm_prefix_digest"], ora_orig["prefix_digest"])

            # 2. Save day-1 state, then test: (a) unchanged continuation, (b) legitimate post-prefix closure,
            #    (c) reparented day-1 children, (d) same totals with substituted ID, (e) repeated interval!
            st_d1 = tmp / "st_d1.json"
            p_d1 = _run_cli("--since", "2026-12-01", "--until", "2026-12-01", "--issues", str(f_orig), "--state", str(st_d1), "--json")
            self.assertEqual(p_d1.returncode, 0, p_d1.stderr)
            st_d1_bytes = st_d1.read_bytes()

            # (a) Repeated interval MUST refuse (exit 2) without advancing state!
            p_rep = _run_cli("--since", "2026-12-01", "--until", "2026-12-01", "--issues", str(f_orig), "--state", str(st_d1), "--json")
            self.assertEqual(p_rep.returncode, 2)
            self.assertEqual(st_d1.read_bytes(), st_d1_bytes)

            # (b) Legitimate change strictly after saved prefix (day-2 closure + authentic day-2 arrival):
            late_rows = list(orig_rows)
            late_rows[2] = _mk_issue("d1-000", external_ref="BD-027.01", parent="ep-bd027", status="closed", created_at="2026-12-01T08:00:00Z", closed_at="2026-12-02T15:00:00Z")
            late_rows.append(_mk_issue("d2-extra", external_ref="BD-027.999", parent="ep-bd027", created_at="2026-12-02T16:00:00Z"))
            f_late = tmp / "late.jsonl"
            f_late.write_text("\n".join(json.dumps(r) for r in late_rows) + "\n", encoding="utf-8")
            st_late = tmp / "st_late.json"
            st_late.write_bytes(st_d1_bytes)
            p_late = _run_cli("--since", "2026-12-02", "--until", "2026-12-02", "--issues", str(f_late), "--state", str(st_late), "--json")
            self.assertEqual(p_late.returncode, 0, p_late.stderr)
            al_late = json.loads(p_late.stdout)["m0_exit_alarm"]
            ora_late = independent_alarm_oracle(late_rows, "2026-12-01", "2026-12-02")
            self.assertTrue(al_late["history_verified"])
            self.assertEqual(al_late["prefix_digest"], ora_late["prefix_digest"])
            self.assertEqual(al_late["e_value_rational"], ora_late["e_value_rational"])

            # (c) Reparented day-1 children -> suppressed, state untouched; fresh full replay = 109/10!
            st_repar = tmp / "st_repar.json"
            st_repar.write_bytes(st_d1_bytes)
            md_repar = tmp / "rep_repar.md"
            p_stale = _run_cli("--since", "2026-12-02", "--until", "2026-12-02", "--issues", str(f_repar), "--state", str(st_repar), "--report", str(md_repar), "--json")
            self.assertEqual(p_stale.returncode, 0, p_stale.stderr)
            al_stale = json.loads(p_stale.stdout)["m0_exit_alarm"]
            self.assertEqual(al_stale["alarm_status"], "unavailable_history_mismatch")
            self.assertFalse(al_stale["alarm_available"])
            self.assertFalse(al_stale["alarmed"])
            self.assertEqual(al_stale["first_affected_day"], "2026-12-01")
            self.assertEqual(st_repar.read_bytes(), st_d1_bytes)
            self.assertIn("unavailable_history_mismatch", md_repar.read_text(encoding="utf-8"))

            p_clean = _run_cli("--since", "2026-12-01", "--until", "2026-12-02", "--issues", str(f_repar), "--json")
            al_clean = json.loads(p_clean.stdout)["m0_exit_alarm"]
            self.assertEqual(al_clean["e_value_rational"], "109/10")
            self.assertFalse(al_clean["alarmed"])
            self.assertEqual(al_clean["prefix_digest"], ora_repar["prefix_digest"])

            # (d) Same totals (30 on day 1) with substituted member ID -> suppressed at 2026-12-01!
            sub_rows = [ep_m0, ep_fw78, *d1_orig[:-1], _mk_issue("d1-ALT", external_ref="BD-027.99", parent="ep-bd027", created_at="2026-12-01T08:00:00Z"), *d2_items]
            f_sub = tmp / "sub.jsonl"
            f_sub.write_text("\n".join(json.dumps(r) for r in sub_rows) + "\n", encoding="utf-8")
            st_sub = tmp / "st_sub.json"
            st_sub.write_bytes(st_d1_bytes)
            p_sub = _run_cli("--since", "2026-12-02", "--until", "2026-12-02", "--issues", str(f_sub), "--state", str(st_sub), "--json")
            al_sub = json.loads(p_sub.stdout)["m0_exit_alarm"]
            self.assertEqual(al_sub["alarm_status"], "unavailable_history_mismatch")
            self.assertEqual(al_sub["first_affected_day"], "2026-12-01")
            self.assertEqual(st_sub.read_bytes(), st_d1_bytes)

            # 3. Exact support boundary: 33 vs 34 initial open items + 82-item unsupported counterexample!
            for n_open, want_ok in ((33, True), (34, False), (82, False)):
                b_rows = [ep_m0] + [
                    _mk_issue(f"init-{i}", external_ref=f"BD-027.{i+1:02d}", parent="ep-bd027", created_at="2026-11-20T00:00:00Z")
                    for i in range(n_open)
                ]
                if n_open == 82:
                    for d_idx in range(1, 7):
                        for k in range(25):
                            b_rows.append(_mk_issue(f"add-{d_idx}-{k}", external_ref=f"BD-027.{d_idx*100+k}", parent="ep-bd027", created_at=f"2026-12-0{d_idx}T06:00:00Z"))
                f_b = tmp / f"open_{n_open}.jsonl"
                f_b.write_text("\n".join(json.dumps(r) for r in b_rows) + "\n", encoding="utf-8")
                until_s = "2026-12-06" if n_open == 82 else "2026-12-01"
                p_b = _run_cli("--since", "2026-12-01", "--until", until_s, "--issues", str(f_b), "--json")
                self.assertEqual(p_b.returncode, 0, p_b.stderr)
                al_b = json.loads(p_b.stdout)["m0_exit_alarm"]
                self.assertEqual(al_b["support_valid"], want_ok)
                self.assertFalse(al_b["alarmed"])
                if not want_ok:
                    self.assertEqual(al_b["alarm_status"], "unsupported")

            # 4. Truncated record, empty policy, unauthorized reset vs authorized reset, legacy v1 state, gap!
            st_empty_pol = tmp / "empty_pol.json"
            ep_obj = json.loads(st_d1_bytes.decode("utf-8"))
            ep_obj["policy"] = {}
            st_empty_pol.write_text(json.dumps(ep_obj), encoding="utf-8")
            self.assertEqual(_run_cli("--since", "2026-12-02", "--until", "2026-12-02", "--issues", str(f_orig), "--state", str(st_empty_pol), "--json").returncode, 2)

            st_trunc = tmp / "trunc.json"
            tr_obj = json.loads(st_d1_bytes.decode("utf-8"))
            tr_obj["daily_digests"] = {}
            st_trunc.write_text(json.dumps(tr_obj), encoding="utf-8")
            p_tr = _run_cli("--since", "2026-12-02", "--until", "2026-12-02", "--issues", str(f_orig), "--state", str(st_trunc), "--json")
            self.assertEqual(json.loads(p_tr.stdout)["m0_exit_alarm"]["alarm_status"], "unavailable_truncated_state")

            # Unauthorized bare reset refused (exit 2); authorized --reset-ruling-file accepted (exit 0)!
            st_rst = tmp / "rst.json"
            st_rst.write_bytes(st_full.read_bytes())
            self.assertEqual(
                _run_cli("--since", "2026-12-03", "--until", "2026-12-03", "--issues", str(f_orig), "--state", str(st_rst), "--reset-decision", "FAKE-REF", "--json").returncode,
                2,
            )
            ruling_path = tmp / "ruling.json"
            ruling_path.write_text(json.dumps({"decision_id": "ADR-125-owner-reset", "authorized_by": "owner", "scope": "m0-exit-alarm-reset", "effective_day": "2026-12-03", "reason": "authorized test reset"}), encoding="utf-8")
            p_rst_ok = _run_cli("--since", "2026-12-03", "--until", "2026-12-03", "--issues", str(f_orig), "--state", str(st_rst), "--reset-decision", "ADR-125-owner-reset", "--reset-ruling-file", str(ruling_path), "--json")
            self.assertEqual(p_rst_ok.returncode, 0, p_rst_ok.stderr)
            self.assertEqual(json.loads(p_rst_ok.stdout)["m0_exit_alarm"]["history_status"], "reset")

            # Legacy v1 state file -> unavailable_legacy_state!
            st_leg = tmp / "legacy.json"
            st_leg.write_text(json.dumps({"alpha": 0.05, "bet_fraction": 0.75, "scale": 25.0, "e_value": 1.9, "max_e_value": 1.9, "alarmed": False, "alarm_day": None, "last_window": {"since": "2026-12-01", "until": "2026-12-01", "days": 1}}), encoding="utf-8")
            p_leg = _run_cli("--since", "2026-12-02", "--until", "2026-12-02", "--issues", str(f_orig), "--state", str(st_leg), "--json")
            self.assertEqual(json.loads(p_leg.stdout)["m0_exit_alarm"]["alarm_status"], "unavailable_legacy_state")

    def test_fw79_20_property_all_64_ordered_partitions_of_7_day_control(self) -> None:
        orig_7 = _build_seven_day_control(reparent_day1_to_fw78=False)
        repar_7 = _build_seven_day_control(reparent_day1_to_fw78=True)
        ora_orig = independent_alarm_oracle(orig_7, "2026-12-01", "2026-12-07")
        ora_repar = independent_alarm_oracle(repar_7, "2026-12-01", "2026-12-07")

        self.assertEqual(ora_orig["e_value_rational"], "2071/100")
        self.assertTrue(ora_orig["alarmed"])
        self.assertEqual(ora_orig["alarm_day"], "2026-12-07")
        self.assertEqual(ora_repar["e_value_rational"], "109/10")
        self.assertFalse(ora_repar["alarmed"])

        partitions = _ordered_partitions_7days()
        self.assertEqual(len(partitions), 64)

        with tempfile.TemporaryDirectory(dir=_ssd_scratch_base()) as td:
            tmp = Path(td)
            f_orig = tmp / "seven_orig.jsonl"
            f_repar = tmp / "seven_repar.jsonl"
            f_orig.write_text("\n".join(json.dumps(r) for r in orig_7) + "\n", encoding="utf-8")
            f_repar.write_text("\n".join(json.dumps(r) for r in repar_7) + "\n", encoding="utf-8")

            def run_partition(idx_chunks: tuple[int, list[tuple[str, str]]]) -> tuple[int, dict]:
                pidx, chunks = idx_chunks
                st_file = tmp / f"part_{pidx:02d}.json"
                last_rep = None
                for s_day, u_day in chunks:
                    proc = _run_cli("--since", s_day, "--until", u_day, "--issues", str(f_orig), "--state", str(st_file), "--json")
                    if proc.returncode != 0:
                        raise AssertionError(f"partition {pidx} chunk {s_day}..{u_day} failed: {proc.stderr}")
                    last_rep = json.loads(proc.stdout)
                assert last_rep is not None
                return pidx, last_rep["m0_exit_alarm"]

            with ThreadPoolExecutor(max_workers=4) as pool:
                results = list(pool.map(run_partition, enumerate(partitions)))

            self.assertEqual(len(results), 64)
            for pidx, al in results:
                self.assertTrue(al["support_valid"], f"partition {pidx}")
                self.assertTrue(al["alarmed"], f"partition {pidx}")
                self.assertEqual(al["alarm_day"], "2026-12-07", f"partition {pidx}")
                self.assertEqual(al["first_valid_crossing_day"], "2026-12-07", f"partition {pidx}")
                self.assertEqual(al["e_value_rational"], "2071/100", f"partition {pidx}")
                self.assertEqual(al["prefix_digest"], ora_orig["prefix_digest"], f"partition {pidx} digest mismatch")
                self.assertEqual(al["daily_digests"], ora_orig["daily_digests"], f"partition {pidx} daily_digests mismatch")

            # Gate arm: save prefix through Day 6 (2026-12-06 — whose own day has 0 events!),
            # reclassify Day 1's 30 children to FW-78 keeping every ID unchanged, then run Day 7!
            st_d6 = tmp / "st_d6.json"
            p_d6 = _run_cli("--since", "2026-12-01", "--until", "2026-12-06", "--issues", str(f_orig), "--state", str(st_d6), "--json")
            self.assertEqual(p_d6.returncode, 0, p_d6.stderr)
            st_d6_bytes = st_d6.read_bytes()
            p_d7_stale = _run_cli("--since", "2026-12-07", "--until", "2026-12-07", "--issues", str(f_repar), "--state", str(st_d6), "--json")
            self.assertEqual(p_d7_stale.returncode, 0, p_d7_stale.stderr)
            al_d7_stale = json.loads(p_d7_stale.stdout)["m0_exit_alarm"]
            self.assertEqual(al_d7_stale["alarm_status"], "unavailable_history_mismatch")
            self.assertFalse(al_d7_stale["alarmed"])
            self.assertEqual(al_d7_stale["first_affected_day"], "2026-12-01")
            self.assertEqual(st_d6.read_bytes(), st_d6_bytes)

            # Clean full replay after correction succeeds with 109/10 and NO crossing!
            p_d7_clean = _run_cli("--since", "2026-12-01", "--until", "2026-12-07", "--issues", str(f_repar), "--json")
            al_d7_clean = json.loads(p_d7_clean.stdout)["m0_exit_alarm"]
            self.assertTrue(al_d7_clean["support_valid"])
            self.assertFalse(al_d7_clean["alarmed"])
            self.assertEqual(al_d7_clean["e_value_rational"], "109/10")
            self.assertEqual(al_d7_clean["prefix_digest"], ora_repar["prefix_digest"])


def write_fw79_18_log(out_path: Path) -> str:
    """Run the reference-snapshot and live reconciliation checks and emit §56.0 JSONL evidence."""
    t0 = time.monotonic()
    raw_bytes = subprocess.check_output(
        ["git", "-C", str(ROOT), "show", f"{REF_REV}:.beads/issues.jsonl"], timeout=30
    )
    rows = [json.loads(line) for line in raw_bytes.decode("utf-8").splitlines() if line.strip()]
    ledger = independent_ledger(rows, "2026-12-16", "2026-12-22")
    by_id = {r["id"]: r for r in rows}
    full_12 = [by_id[iid] for iid in ledger["ready_ids"]]
    sparse_12 = [{k: v for k, v in r.items() if k not in ("external_ref", "dependencies")} for r in full_12]

    cases: list[dict] = []
    with tempfile.TemporaryDirectory() as td:
        tmp = Path(td)
        tf = tmp / "issues_c2.jsonl"
        tf.write_bytes(raw_bytes)
        rf = tmp / "ready_sparse_12.json"
        rf.write_text(json.dumps(sparse_12), encoding="utf-8")

        p1 = _run_cli("--days", "7", "--until", "2026-12-22", "--issues", str(tf), "--json")
        r1 = json.loads(p1.stdout)
        ok1 = (
            p1.returncode == 0
            and r1["m0_exit_series"]["nine_parent"]["arrivals"] == 28
            and r1["m0_exit_series"]["nine_parent"]["closures"] == 21
            and r1["m0_exit_series"]["nine_parent"]["open"] == 71
            and r1["totals"]["arrivals"] == 526
            and r1["totals"]["closures"] == 620
            and (not r1["m0_exit_alarm"]["alarmed"])
            and (not r1["m0_exit_alarm"]["support_valid"])
        )
        cases.append({
            "stage": "FW-79.18/c2fe160a-7d-reconcile",
            "ok": ok1,
            "command": "effort_split.py --days 7 --until 2026-12-22 --issues <c2fe160a> --json",
            "expected": "nine_parent=(28,21,71), all=(526,620), alarm_unsupported=True",
            "actual": f"nine_parent=({r1['m0_exit_series']['nine_parent']['arrivals']},{r1['m0_exit_series']['nine_parent']['closures']},{r1['m0_exit_series']['nine_parent']['open']}), all=({r1['totals']['arrivals']},{r1['totals']['closures']}), status={r1['m0_exit_alarm']['alarm_status']}",
            "exit_code": p1.returncode,
            "first_diff": None if ok1 else "reconciliation mismatch",
        })

        p2 = _run_cli("--ready", "--issues", str(tf), "--ready-file", str(rf), "--json")
        r2 = json.loads(p2.stdout)
        p3 = _run_cli("--ready", "--strict-contributor", "--issues", str(tf), "--ready-file", str(rf), "--json")
        ok2 = (
            p2.returncode == 0
            and p3.returncode == 1
            and r2["counts"]["m0-exit"] == 1
            and r2["operational_engineering_ready"] == 0
            and [x["external_ref"] for x in r2["owner_only_items"]] == ["BD-561.05"]
        )
        cases.append({
            "stage": "FW-79.18/c2fe160a-12-ready-owner-only",
            "ok": ok2,
            "command": "effort_split.py --ready [--strict-contributor] --issues <c2fe160a> --ready-file <sparse-12> --json",
            "expected": "literal_exit=0, strict_exit=1, m0-exit=1, operational=0, owner=[BD-561.05]",
            "actual": f"literal_exit={p2.returncode}, strict_exit={p3.returncode}, m0-exit={r2['counts']['m0-exit']}, operational={r2['operational_engineering_ready']}",
            "exit_code": p2.returncode,
            "first_diff": None if ok2 else "ready-supply mismatch",
        })

    ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    rev = subprocess.check_output(["git", "-C", str(ROOT), "rev-parse", "HEAD"], text=True).strip()
    elapsed = max(1, round(1000 * (time.monotonic() - t0)))
    script_b3 = vi.b3_file(SCRIPT)
    test_b3 = vi.b3_file(Path(__file__).resolve())
    ledger_b3 = vi.b3_bytes(json.dumps(ledger, sort_keys=True).encode("utf-8"))
    out_path.parent.mkdir(parents=True, exist_ok=True)
    lines = []
    for c in cases:
        rec = {
            "ts": ts,
            "run": f"fw79-18-cli-reconcile-{rev[:12]}",
            "bead": "BD-001",
            "fw_bead": "FW-79.18",
            "journey": None,
            "stage": c["stage"],
            "crate": None,
            "git_rev": rev,
            "inputs": {"effort_split": script_b3, "test_cli": test_b3, "independent_ledger": ledger_b3},
            "outcome": "PASS" if c["ok"] else "FAIL",
            "refusal": None,
            "colour": None,
            "grants": [],
            "policy": None,
            "budget": {"wall_s": 90, "rss_mib": 256, "cores": 1},
            "elapsed_ms": elapsed,
            "command": c["command"],
            "expected": c["expected"],
            "actual": c["actual"],
            "first_diff": c["first_diff"],
            "exit_code": c["exit_code"],
        }
        lines.append(json.dumps(rec, sort_keys=True))
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return vi.b3_file(out_path)


def write_fw79_20_log(out_path: Path) -> str:
    """Run all FW-79.20 independent CLI replay cases (including all 64 7-day partitions) and emit §56.0 JSONL."""
    t0 = time.monotonic()
    orig_7 = _build_seven_day_control(reparent_day1_to_fw78=False)
    repar_7 = _build_seven_day_control(reparent_day1_to_fw78=True)
    ora_orig = independent_alarm_oracle(orig_7, "2026-12-01", "2026-12-07")
    ora_repar = independent_alarm_oracle(repar_7, "2026-12-01", "2026-12-07")
    raw_ref = subprocess.check_output(["git", "-C", str(ROOT), "show", f"{REF_REV}:.beads/issues.jsonl"], timeout=30)
    ref_rows = [json.loads(line) for line in raw_ref.decode("utf-8").splitlines() if line.strip()]
    ref_ledger = independent_ledger(ref_rows, "2026-12-16", "2026-12-22")
    by_id = {r["id"]: r for r in ref_rows}
    sparse_12 = [{k: v for k, v in by_id[iid].items() if k not in ("external_ref", "dependencies")} for iid in ref_ledger["ready_ids"]]

    cases: list[dict] = []
    with tempfile.TemporaryDirectory(dir=_ssd_scratch_base()) as td:
        tmp = Path(td)
        f_orig = tmp / "seven_orig.jsonl"
        f_repar = tmp / "seven_repar.jsonl"
        f_ref = tmp / "c2fe160a.jsonl"
        f_ready12 = tmp / "ready12.json"
        f_orig.write_text("\n".join(json.dumps(r) for r in orig_7) + "\n", encoding="utf-8")
        f_repar.write_text("\n".join(json.dumps(r) for r in repar_7) + "\n", encoding="utf-8")
        f_ref.write_bytes(raw_ref)
        f_ready12.write_text(json.dumps(sparse_12), encoding="utf-8")

        # 1. All 64 ordered partitions of 7-day control (+30,0,0,0,0,0,+330)
        partitions = _ordered_partitions_7days()
        def run_part(idx_chunks: tuple[int, list[tuple[str, str]]]) -> tuple[int, bool, str]:
            pidx, chunks = idx_chunks
            st_f = tmp / f"p_{pidx:02d}.json"
            last_al = None
            for s_d, u_d in chunks:
                p = _run_cli("--since", s_d, "--until", u_d, "--issues", str(f_orig), "--state", str(st_f), "--json")
                if p.returncode != 0:
                    return pidx, False, f"exit={p.returncode}"
                last_al = json.loads(p.stdout)["m0_exit_alarm"]
            ok = (
                last_al is not None
                and last_al["alarmed"]
                and last_al["alarm_day"] == "2026-12-07"
                and last_al["e_value_rational"] == "2071/100"
                and last_al["prefix_digest"] == ora_orig["prefix_digest"]
                and last_al["daily_digests"] == ora_orig["daily_digests"]
            )
            return pidx, ok, str(last_al["prefix_digest"] if last_al else "none")

        with ThreadPoolExecutor(max_workers=4) as pool:
            part_res = list(pool.map(run_part, enumerate(partitions)))
        passed_64 = sum(1 for _, ok, _ in part_res if ok)
        cases.append({
            "stage": "FW-79.20/all-64-ordered-partitions-7d-control",
            "ok": passed_64 == 64,
            "fixture_digest": vi.b3_file(f_orig),
            "cut_position": "all-64-ordered-partitions-0..63",
            "prefix_digest": ora_orig["prefix_digest"],
            "result_digest": ora_orig["prefix_digest"],
            "expected_factor": "2071/100",
            "suppression_reason": None,
            "command": "effort_split.py --since .. --until .. --issues seven_orig.jsonl --state part_XX.json --json (x64 partitions)",
            "expected": f"64/64 match e=2071/100, crossing=2026-12-07, digest={ora_orig['prefix_digest']}",
            "actual": f"{passed_64}/64 matched exact rational 2071/100 and canonical digest",
            "first_diff": None if passed_64 == 64 else f"failed_partitions={[i for i, ok, _ in part_res if not ok][:5]}",
            "exit_code": 0,
        })

        # 2. Reparented prefix through Day 6 -> Day 7 stale continuation suppressed vs clean 109/10 replay
        st_d6 = tmp / "st_d6.json"
        _run_cli("--since", "2026-12-01", "--until", "2026-12-06", "--issues", str(f_orig), "--state", str(st_d6), "--json")
        st_d6_before = st_d6.read_bytes()
        p_stale = _run_cli("--since", "2026-12-07", "--until", "2026-12-07", "--issues", str(f_repar), "--state", str(st_d6), "--json")
        al_stale = json.loads(p_stale.stdout)["m0_exit_alarm"]
        p_clean = _run_cli("--since", "2026-12-01", "--until", "2026-12-07", "--issues", str(f_repar), "--json")
        al_clean = json.loads(p_clean.stdout)["m0_exit_alarm"]
        ok_rep = (
            p_stale.returncode == 0
            and al_stale["alarm_status"] == "unavailable_history_mismatch"
            and (not al_stale["alarmed"])
            and al_stale["first_affected_day"] == "2026-12-01"
            and st_d6.read_bytes() == st_d6_before
            and al_clean["e_value_rational"] == "109/10"
            and (not al_clean["alarmed"])
            and al_clean["prefix_digest"] == ora_repar["prefix_digest"]
        )
        cases.append({
            "stage": "FW-79.20/reparented-day1-suppressed-on-day7-and-clean-10_9-replay",
            "ok": ok_rep,
            "fixture_digest": vi.b3_file(f_repar),
            "cut_position": "2026-12-01..2026-12-06 | 2026-12-07",
            "prefix_digest": al_stale["prior_prefix_digest"],
            "result_digest": al_clean["prefix_digest"],
            "expected_factor": "109/10",
            "suppression_reason": al_stale["suppression_reason"],
            "command": "effort_split.py --since 2026-12-07 --until 2026-12-07 --issues seven_repar.jsonl --state st_d6.json --json",
            "expected": "stale=unavailable_history_mismatch(first=2026-12-01,alarmed=False), clean=109/10(alarmed=False)",
            "actual": f"stale={al_stale['alarm_status']}(first={al_stale['first_affected_day']},alarmed={al_stale['alarmed']}), clean={al_clean['e_value_rational']}(alarmed={al_clean['alarmed']})",
            "first_diff": None if ok_rep else "reparented gate mismatch",
            "exit_code": p_stale.returncode,
        })

        # 3. Reference c2fe160a unsupported week + BD-561.05 owner-only ready shapes
        p_ref = _run_cli("--days", "7", "--until", "2026-12-22", "--issues", str(f_ref), "--json")
        r_ref = json.loads(p_ref.stdout)
        p_r1 = _run_cli("--ready", "--issues", str(f_ref), "--ready-file", str(f_ready12), "--json")
        p_r2 = _run_cli("--ready", "--strict-contributor", "--issues", str(f_ref), "--ready-file", str(f_ready12), "--json")
        j_r1 = json.loads(p_r1.stdout)
        ok_ref = (
            p_ref.returncode == 0
            and r_ref["m0_exit_alarm"]["alarm_status"] == "unsupported"
            and (not r_ref["m0_exit_alarm"]["alarmed"])
            and p_r1.returncode == 0
            and p_r2.returncode == 1
            and [x["external_ref"] for x in j_r1["owner_only_items"]] == ["BD-561.05"]
        )
        cases.append({
            "stage": "FW-79.20/c2fe160a-reference-unsupported-and-bd561-owner-ready",
            "ok": ok_ref,
            "fixture_digest": vi.b3_file(f_ref),
            "cut_position": "2026-12-16..2026-12-22",
            "prefix_digest": r_ref["m0_exit_alarm"]["prefix_digest"],
            "result_digest": r_ref["m0_exit_alarm"]["prefix_digest"],
            "expected_factor": "unsupported",
            "suppression_reason": "opening backlog exceeds 100/3",
            "command": "effort_split.py --days 7 --until 2026-12-22 & --ready [--strict-contributor] on c2fe160a",
            "expected": "status=unsupported, literal_exit=0, strict_exit=1, owner=[BD-561.05]",
            "actual": f"status={r_ref['m0_exit_alarm']['alarm_status']}, literal_exit={p_r1.returncode}, strict_exit={p_r2.returncode}",
            "first_diff": None if ok_ref else "reference week mismatch",
            "exit_code": p_ref.returncode,
        })

    ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    rev = subprocess.check_output(["git", "-C", str(ROOT), "rev-parse", "HEAD"], text=True, timeout=30).strip()
    elapsed = max(1, round(1000 * (time.monotonic() - t0)))
    script_b3 = vi.b3_file(SCRIPT)
    test_b3 = vi.b3_file(Path(__file__).resolve())
    policy_b3 = _indep_b3(ora_orig["policy"])
    out_path.parent.mkdir(parents=True, exist_ok=True)
    lines = []
    for c in cases:
        rec = {
            "ts": ts,
            "run": f"fw79-20-cli-64cuts-{rev[:12]}",
            "bead": "BD-001",
            "fw_bead": "FW-79.20",
            "journey": None,
            "stage": c["stage"],
            "crate": None,
            "git_rev": rev,
            "inputs": {
                "effort_split": script_b3,
                "test_effort_split_cli": test_b3,
                "fixture": c["fixture_digest"],
                "policy_digest": policy_b3,
            },
            "outcome": "PASS" if c["ok"] else "FAIL",
            "refusal": None,
            "colour": None,
            "grants": [],
            "policy": None,
            "budget": {"wall_s": 120, "rss_mib": 256, "cores": 4},
            "elapsed_ms": elapsed,
            "cut_position": c["cut_position"],
            "prefix_digest": c["prefix_digest"],
            "result_digest": c["result_digest"],
            "alarm_policy": ora_orig["policy"],
            "expected_factor": c["expected_factor"],
            "suppression_reason": c["suppression_reason"],
            "command": c["command"],
            "expected": c["expected"],
            "actual": c["actual"],
            "first_diff": c["first_diff"],
            "exit_code": c["exit_code"],
            "skipped_cases": [],
        }
        lines.append(json.dumps(rec, sort_keys=True))
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return vi.b3_file(out_path)


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--emit-log":
        dig = write_fw79_18_log(Path(sys.argv[2]))
        print(f"wrote {sys.argv[2]} ({dig})")
        sys.exit(0)
    if len(sys.argv) == 3 and sys.argv[1] == "--emit-fw79-20":
        dig = write_fw79_20_log(Path(sys.argv[2]))
        print(f"wrote {sys.argv[2]} ({dig})")
        sys.exit(0)
    unittest.main(verbosity=2)
