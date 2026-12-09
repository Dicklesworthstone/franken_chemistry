#!/usr/bin/env python3
"""BD-192.02 & BD-192.03 standalone verifier, RISK-04 metrics, KILL-WEDGE-01 classifier & unit tests.

Plan §37.5 (G-WEDGE-00 row 5), §42.7 (G-SUB-02), §50.0, §51.1 (KILL-WEDGE-01), §52.1 (F4),
§52.2 (RISK-04), §54.0 rules 3 & 7, §56.0; ADR-012, DR-X2-01, DR-X2-02, E036, D-004.
"""
from __future__ import annotations

import datetime as dt
import hashlib
import json
import os
import pathlib
import re
import sys
import tempfile
import tomllib
import unittest

AMENDED_FALLBACK = (
    "KILL-SUB-01's lift of fs-qty; L3 stays in the worker; "
    "never in-process consumption of Cx-bearing crates"
)
VALID_CAUSES = {"frankensim-consumption", "other"}
BUILD_THRESHOLD_S = 90.0
DRAG_THRESHOLD_PCT = 20.0
CONFLICT_THRESHOLD_WD = 10
RISK04_SHIM_THRESHOLD_PCT = 20.0
RULE7_SCOPE = {
    "hypothesis": "Consuming FrankenSim stays below KILL-WEDGE-01 drag, build-time, and conflict thresholds",
    "operation": "week-2-drag-and-build-check",
    "material_family": "all-flagship-families",
    "observable": "incremental-build-wall-s-and-engineering-drag",
    "domain": "M0-substrate-and-identity",
    "intended_use": "qualification-and-decision-gating",
}


def blake3_hex(data: bytes) -> str:
    """Compute BLAKE3 hex digest via installed `blake3` or `b3sum`, fail-closed if unavailable."""
    try:
        import blake3  # type: ignore
        return "b3:" + blake3.blake3(data).hexdigest()
    except ImportError:
        import subprocess
        p = subprocess.run(["b3sum", "--no-names", "-"], input=data, capture_output=True, check=True)
        return "b3:" + p.stdout.decode().strip()


def working_days_between(start: dt.date, end: dt.date) -> int:
    """Count weekdays strictly after `start` up to and including `end` (Fri -> next Mon == 1)."""
    if end <= start:
        return 0
    days = 0
    cur = start + dt.timedelta(days=1)
    while cur <= end:
        if cur.weekday() < 5:  # Mon=0..Fri=4
            days += 1
        cur += dt.timedelta(days=1)
    return days


def parse_hours_log(path: pathlib.Path) -> tuple[str, list[dict]]:
    """Parse markdown table rows from append-only `hours.log.md`. Missing/empty -> PENDING."""
    if not path.exists():
        return ("PENDING", [])
    text = path.read_text(encoding="utf-8")
    rows: list[dict] = []
    for line in text.splitlines():
        s = line.strip()
        if not s.startswith("|") or s.startswith("| Session") or s.startswith("|---"):
            continue
        cols = [c.strip() for c in s.strip("|").split("|")]
        if len(cols) < 6:
            raise ValueError(f"malformed hours-log row: {line!r}")
        sess, date_s, hrs_s, cause, commits, summary = cols[:6]
        if cause not in VALID_CAUSES:
            raise ValueError(f"invalid cause tag {cause!r} in session {sess}")
        hrs = float(hrs_s)
        if hrs <= 0.0:
            raise ValueError(f"non-positive hours {hrs} in session {sess}")
        dt.date.fromisoformat(date_s)
        rows.append({
            "session": sess,
            "date": date_s,
            "hours": hrs,
            "cause": cause,
            "commits": commits,
            "summary": summary,
        })
    if not rows:
        return ("PENDING", [])
    return ("OK", rows)


def compute_drag(path: pathlib.Path) -> dict:
    status, rows = parse_hours_log(path)
    if status != "OK":
        return {"status": "PENDING", "drag_pct": None, "fsim_hours": None, "total_hours": None, "rows": 0}
    total = sum(r["hours"] for r in rows)
    fsim = sum(r["hours"] for r in rows if r["cause"] == "frankensim-consumption")
    drag_pct = (100.0 * fsim / total) if total > 0.0 else 0.0
    return {
        "status": "MEASURED",
        "drag_pct": round(drag_pct, 4),
        "fsim_hours": round(fsim, 4),
        "total_hours": round(total, 4),
        "rows": len(rows),
    }


def check_append_only(before_rows: list[dict], after_rows: list[dict]) -> tuple[bool, str]:
    """Verify every prior row is preserved verbatim at its index (append-only invariant)."""
    if len(after_rows) < len(before_rows):
        return (False, f"hours log shrank from {len(before_rows)} to {len(after_rows)} rows")
    for idx, old in enumerate(before_rows):
        if after_rows[idx] != old:
            return (False, f"hours log row {idx} ({old.get('session')}) was rewritten after recording")
    return (True, "append-only preserved")


def evaluate_conflicts(conflicts: list[dict], record_date: dt.date) -> dict:
    """Evaluate open asupersync/nightly conflicts. Missing open_date -> PENDING."""
    evaluated = []
    max_wd = 0
    for c in conflicts:
        od = c.get("open_date")
        if not od or not isinstance(od, str) or not od.strip():
            return {
                "status": "PENDING",
                "max_working_days": None,
                "conflicts": evaluated,
                "reason": f"conflict `{c.get('id', '?')}` missing open_date",
            }
        try:
            start = dt.date.fromisoformat(od.strip())
        except ValueError:
            return {
                "status": "PENDING",
                "max_working_days": None,
                "conflicts": evaluated,
                "reason": f"conflict `{c.get('id', '?')}` invalid open_date `{od}`",
            }
        wd = working_days_between(start, record_date)
        max_wd = max(max_wd, wd)
        evaluated.append({**c, "open_working_days": wd})
    return {
        "status": "MEASURED",
        "max_working_days": max_wd,
        "conflicts": evaluated,
    }


def count_asupersync_in_metadata(meta_obj: dict | None, *, is_main_pre_bd017: bool = False) -> dict:
    """RISK-04: count distinct `asupersync` package IDs in one workspace's cargo metadata.

    Per R7 / §50.1 G-SUB-02: a pre-BD-017 memberless main workspace (0 workspace_members)
    records `NotApplicable`, while an unresolvable membered workspace records `PENDING`.
    """
    if meta_obj is None:
        return {"status": "PENDING", "count": None, "past": False}
    members = meta_obj.get("workspace_members", [])
    if is_main_pre_bd017 and len(members) == 0:
        return {"status": "NotApplicable", "count": 0, "past": False}
    ids = sorted({
        p["id"]
        for p in meta_obj.get("packages", [])
        if p.get("name") == "asupersync" and p.get("id")
    })
    return {
        "status": "MEASURED",
        "count": len(ids),
        "ids": ids,
        "past": len(ids) > 1,
    }


def compute_shim_share(beads: list[dict]) -> dict:
    """RISK-04: share of month 1-2 beads that are sibling shims (> 20% is past).

    An unclassifiable bead (`role` missing or not in {"shim", "product"}) counts as a shim
    so the share is never understated. Empty list -> PENDING.
    """
    if not beads:
        return {"status": "PENDING", "shim_pct": None, "shims": 0, "total": 0, "past": False}
    shims = 0
    unclassified = 0
    for b in beads:
        role = b.get("role")
        if role == "shim":
            shims += 1
        elif role == "product":
            pass
        else:
            shims += 1
            unclassified += 1
    pct = round(100.0 * shims / len(beads), 4)
    return {
        "status": "MEASURED",
        "shim_pct": pct,
        "shims": shims,
        "unclassified_as_shim": unclassified,
        "total": len(beads),
        "past": pct > RISK04_SHIM_THRESHOLD_PCT,
    }


def classify_kill_wedge_01(
    *,
    build_s: float | None,
    drag_pct: float | None,
    conflict_wd: int | None,
    at_deadline: bool = False,
    commit: str | None = None,
    artefact_digest: str | None = None,
    expected_commit: str | None = None,
) -> dict:
    """Classify KILL-WEDGE-01 against §51.1 (> 90 s, > 20 %, > 10 working days) with §54.0 rule 7."""
    # Binding check (§50.0 / §49.3 rule 2)
    if expected_commit is not None and commit != expected_commit:
        return {
            "kill_id": "KILL-WEDGE-01",
            "status": "PENDING",
            "fired": False,
            "test_disposition": "Pending",
            "scientific_conclusion": "Inconclusive",
            "portfolio_action": "Continue",
            "fallback": None,
            "scope": RULE7_SCOPE,
            "triggers_fired": [],
            "reason": f"stale commit `{commit}` != `{expected_commit}`",
        }
    if artefact_digest is not None and not re.fullmatch(r"b3:[0-9a-f]{64}", artefact_digest):
        return {
            "kill_id": "KILL-WEDGE-01",
            "status": "PENDING",
            "fired": False,
            "test_disposition": "Pending",
            "scientific_conclusion": "Inconclusive",
            "portfolio_action": "Continue",
            "fallback": None,
            "scope": RULE7_SCOPE,
            "triggers_fired": [],
            "reason": f"invalid artefact_digest `{artefact_digest}`",
        }

    missing = []
    if build_s is None:
        missing.append("build_s")
    if drag_pct is None:
        missing.append("drag_pct")
    if conflict_wd is None:
        missing.append("conflict_wd")

    if missing:
        if at_deadline:
            return {
                "kill_id": "KILL-WEDGE-01",
                "status": "UNMEASURED-KILLED",
                "fired": True,
                "test_disposition": "Unavailable",
                "scientific_conclusion": "Inconclusive",
                "portfolio_action": "Stop",
                "fallback": AMENDED_FALLBACK,
                "scope": RULE7_SCOPE,
                "triggers_fired": [f"unmeasured:{m}" for m in missing],
                "reason": f"unmeasured at deadline (E036): {', '.join(missing)}",
            }
        return {
            "kill_id": "KILL-WEDGE-01",
            "status": "PENDING",
            "fired": False,
            "test_disposition": "Pending",
            "scientific_conclusion": "Inconclusive",
            "portfolio_action": "Continue",
            "fallback": None,
            "scope": RULE7_SCOPE,
            "triggers_fired": [],
            "reason": f"missing measurement(s): {', '.join(missing)}",
        }

    fired = []
    if build_s > BUILD_THRESHOLD_S:
        fired.append(f"build_s={build_s}>90")
    if drag_pct > DRAG_THRESHOLD_PCT:
        fired.append(f"drag_pct={drag_pct}>20")
    if conflict_wd > CONFLICT_THRESHOLD_WD:
        fired.append(f"conflict_wd={conflict_wd}>10")

    if fired:
        return {
            "kill_id": "KILL-WEDGE-01",
            "status": "MEASURED-MISS",
            "fired": True,
            "test_disposition": "CriterionNotMet",
            "scientific_conclusion": "Inconclusive",
            "portfolio_action": "Stop",
            "fallback": AMENDED_FALLBACK,
            "scope": RULE7_SCOPE,
            "triggers_fired": fired,
            "reason": "KILL-WEDGE-01 threshold exceeded: " + "; ".join(fired),
        }

    disp = "CriterionMet" if build_s <= 60.0 else "CriterionNotMet"
    return {
        "kill_id": "KILL-WEDGE-01",
        "status": "PASS" if build_s <= 60.0 else "TARGET-MISS",
        "fired": False,
        "test_disposition": disp,
        "scientific_conclusion": "Inconclusive",
        "portfolio_action": "Continue",
        "fallback": None,
        "scope": RULE7_SCOPE,
        "triggers_fired": [],
        "reason": "all KILL-WEDGE-01 triggers below kill thresholds",
    }


def verify_unmeasured_killed_preserved(prior_records: list[dict], current_records: list[dict]) -> tuple[bool, str]:
    """§54.0 rule 3 / R6: any week-2 UNMEASURED-KILLED record must remain unchanged (append-only)."""
    for idx, rec in enumerate(prior_records):
        if rec.get("status") == "UNMEASURED-KILLED":
            if idx >= len(current_records) or current_records[idx] != rec:
                return (False, f"week-2 UNMEASURED-KILLED record at index {idx} was altered or removed")
    return (True, "week-2 UNMEASURED-KILLED records preserved verbatim")


class Bd192UnitAndLivenessTests(unittest.TestCase):
    def test_working_days_excludes_weekends(self):
        # Friday 2026-12-04 -> Monday 2026-12-07 == 1 working day
        self.assertEqual(working_days_between(dt.date(2026, 12, 4), dt.date(2026, 12, 7)), 1)
        self.assertEqual(working_days_between(dt.date(2026, 12, 4), dt.date(2026, 12, 4)), 0)
        self.assertEqual(working_days_between(dt.date(2026, 12, 5), dt.date(2026, 12, 6)), 0)
        # Monday 2026-11-30 -> Monday 2026-12-07 == 5 working days
        self.assertEqual(working_days_between(dt.date(2026, 11, 30), dt.date(2026, 12, 7)), 5)

    def test_drag_fixture_missing_and_append_only(self):
        with tempfile.TemporaryDirectory() as td:
            p = pathlib.Path(td) / "hours.log.md"
            # Missing -> PENDING (never 0%)
            self.assertEqual(compute_drag(p)["status"], "PENDING")
            # Empty table -> PENDING
            p.write_text("# Header\n| Session | Date | Hours | Cause | Commits | Summary |\n|---|---|---:|---|---|---|\n")
            self.assertEqual(compute_drag(p)["status"], "PENDING")
            # Known fixture: 2h / 10h = 20%
            p.write_text(
                "| Session | Date | Hours | Cause | Commits | Summary |\n"
                "|---|---|---:|---|---|---|\n"
                "| S1 | 2026-12-01 | 2.0 | frankensim-consumption | abc | pin |\n"
                "| S2 | 2026-12-02 | 8.0 | other | def | core |\n"
            )
            res = compute_drag(p)
            self.assertEqual(res["status"], "MEASURED")
            self.assertAlmostEqual(res["drag_pct"], 20.0)
            _, before = parse_hours_log(p)
            # Appending passes
            p.write_text(p.read_text() + "| S3 | 2026-12-03 | 1.0 | other | ghi | more |\n")
            _, after_append = parse_hours_log(p)
            self.assertTrue(check_append_only(before, after_append)[0])
            # Rewriting row 0 fails append-only check
            tampered = list(after_append)
            tampered[0] = {**tampered[0], "hours": 1.0}
            self.assertFalse(check_append_only(before, tampered)[0])

    def test_conflict_without_open_date_pending(self):
        res = evaluate_conflicts([{"id": "C1", "component": "x"}], dt.date(2026, 12, 9))
        self.assertEqual(res["status"], "PENDING")
        res_ok = evaluate_conflicts([{"id": "C1", "open_date": "2026-12-04"}], dt.date(2026, 12, 7))
        self.assertEqual(res_ok["status"], "MEASURED")
        self.assertEqual(res_ok["max_working_days"], 1)

    def test_risk04_asupersync_counts_and_memberless_main(self):
        one = count_asupersync_in_metadata({
            "workspace_members": ["m1"],
            "packages": [{"name": "asupersync", "id": "asupersync#0.7.0"}],
        })
        self.assertEqual(one["count"], 1)
        self.assertFalse(one["past"])

        two = count_asupersync_in_metadata({
            "workspace_members": ["m1"],
            "packages": [
                {"name": "asupersync", "id": "asupersync#0.7.0"},
                {"name": "asupersync", "id": "asupersync#0.6.2"},
            ],
        })
        self.assertEqual(two["count"], 2)
        self.assertTrue(two["past"])

        unres = count_asupersync_in_metadata(None)
        self.assertEqual(unres["status"], "PENDING")

        memberless = count_asupersync_in_metadata({"workspace_members": [], "packages": []}, is_main_pre_bd017=True)
        self.assertEqual(memberless["status"], "NotApplicable")

    def test_risk04_shim_share(self):
        b20 = [{"id": f"B{i}", "role": "shim" if i < 2 else "product"} for i in range(10)]
        r20 = compute_shim_share(b20)
        self.assertAlmostEqual(r20["shim_pct"], 20.0)
        self.assertFalse(r20["past"])

        b30 = [{"id": f"B{i}", "role": "shim" if i < 3 else "product"} for i in range(10)]
        r30 = compute_shim_share(b30)
        self.assertAlmostEqual(r30["shim_pct"], 30.0)
        self.assertTrue(r30["past"])

        # Unclassified counts as shim
        b_unc = [{"id": "B0", "role": "shim"}, {"id": "B1", "role": "shim"}, {"id": "B2"}] + [
            {"id": f"B{i}", "role": "product"} for i in range(3, 10)
        ]
        r_unc = compute_shim_share(b_unc)
        self.assertEqual(r_unc["unclassified_as_shim"], 1)
        self.assertAlmostEqual(r_unc["shim_pct"], 30.0)
        self.assertTrue(r_unc["past"])

        # Empty -> PENDING
        self.assertEqual(compute_shim_share([])["status"], "PENDING")

    def test_classifier_boundaries_and_liveness_arms(self):
        # Exact boundaries: 90s / 20% / 10 wd do NOT fire; 91s / 20.1% / 11 wd DO fire
        at_bound = classify_kill_wedge_01(build_s=90.0, drag_pct=20.0, conflict_wd=10)
        self.assertFalse(at_bound["fired"])
        self.assertEqual(at_bound["portfolio_action"], "Continue")

        for label, kw in [
            ("planted-91s", {"build_s": 91.0, "drag_pct": 5.0, "conflict_wd": 0}),
            ("planted-20.1pct", {"build_s": 30.0, "drag_pct": 20.1, "conflict_wd": 0}),
            ("planted-21pct", {"build_s": 30.0, "drag_pct": 21.0, "conflict_wd": 0}),
            ("planted-11wd", {"build_s": 30.0, "drag_pct": 5.0, "conflict_wd": 11}),
        ]:
            res = classify_kill_wedge_01(**kw)
            self.assertTrue(res["fired"], label)
            self.assertEqual(res["status"], "MEASURED-MISS", label)
            self.assertEqual(res["test_disposition"], "CriterionNotMet", label)
            self.assertEqual(res["portfolio_action"], "Stop", label)
            self.assertEqual(res["fallback"], AMENDED_FALLBACK, label)
            self.assertEqual(set(res["scope"].keys()), set(RULE7_SCOPE.keys()))

        # Unmeasured at deadline -> UNMEASURED-KILLED + preservation check
        unm = classify_kill_wedge_01(build_s=None, drag_pct=5.0, conflict_wd=0, at_deadline=True)
        self.assertEqual(unm["status"], "UNMEASURED-KILLED")
        self.assertEqual(unm["test_disposition"], "Unavailable")
        self.assertEqual(unm["portfolio_action"], "Stop")
        self.assertEqual(unm["fallback"], AMENDED_FALLBACK)
        self.assertTrue(verify_unmeasured_killed_preserved([unm], [unm, at_bound])[0])
        self.assertFalse(verify_unmeasured_killed_preserved([unm], [at_bound])[0])

        # Stale commit / bad digest fails closed to PENDING
        stale = classify_kill_wedge_01(
            build_s=20.0, drag_pct=5.0, conflict_wd=0,
            commit="a" * 40, expected_commit="b" * 40,
        )
        self.assertEqual(stale["status"], "PENDING")
        bad_dig = classify_kill_wedge_01(
            build_s=20.0, drag_pct=5.0, conflict_wd=0,
            artefact_digest="not-a-b3",
        )
        self.assertEqual(bad_dig["status"], "PENDING")


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "--test":
        suite = unittest.defaultTestLoader.loadTestsFromTestCase(Bd192UnitAndLivenessTests)
        res = unittest.TextTestRunner(verbosity=2).run(suite)
        sys.exit(0 if res.wasSuccessful() else 1)
    # Default: evaluate live hours.log.md & conflicts.toml
    root = pathlib.Path(__file__).resolve().parents[3]
    drag = compute_drag(root / "docs/delivery/hours.log.md")
    conf_doc = tomllib.load((root / "docs/delivery/BD-192/conflicts.toml").open("rb"))
    conf = evaluate_conflicts(conf_doc.get("conflict", []), dt.date.fromisoformat(conf_doc["record_date"]))
    print(json.dumps({"drag": drag, "conflicts": conf}, indent=2))
