#!/usr/bin/env python3
"""Unit, property, metamorphic, and planted-defect tests for FW-79.05 (`effort_split.py`).

Run with: python3 -I planning/tools/test_effort_split.py
"""
from __future__ import annotations

from datetime import date
import json
import math
from pathlib import Path
import random
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE)]
import effort_split as es  # noqa: E402


def _issue(
    iid: str,
    *,
    title: str = "generic item",
    issue_type: str = "task",
    status: str = "closed",
    external_ref: str | None = None,
    labels: list[str] | None = None,
    parent: str | None = None,
    blocks: list[str] | None = None,
    created_at: str = "2026-12-16T10:00:00Z",
    closed_at: str | None = "2026-12-18T10:00:00Z",
) -> dict:
    deps = []
    if parent:
        deps.append({"depends_on_id": parent, "type": "parent-child"})
    for b in blocks or ():
        deps.append({"depends_on_id": b, "type": "blocks"})
    obj = {
        "id": iid,
        "title": title,
        "issue_type": issue_type,
        "status": status,
        "labels": labels or [],
        "dependencies": deps,
        "created_at": created_at,
    }
    if external_ref is not None:
        obj["external_ref"] = external_ref
    if closed_at is not None:
        obj["closed_at"] = closed_at
    return obj


def _fixture_20_issues() -> list[dict]:
    """20-issue fixture tracker covering every lane, ancestry rule, ready/blocked state, and edge case."""
    return [
        # 6 epics (including 1 unmapped epic to prove it is reported, not dropped):
        _issue("ep-m0", issue_type="epic", status="open", external_ref="BD-027", closed_at=None),
        _issue("ep-prod", issue_type="epic", status="open", external_ref="FW-76", closed_at=None),
        _issue("ep-data", issue_type="epic", status="open", external_ref="FW-78", closed_at=None),
        _issue("ep-res", issue_type="epic", status="open", external_ref="FW-73", labels=["phase:research"], closed_at=None),
        _issue("ep-site", issue_type="epic", status="open", external_ref="FW-60", labels=["track:rigor"], closed_at=None),
        _issue("ep-steer", issue_type="epic", status="open", external_ref="FW-79", labels=["track:steering"], closed_at=None),
        _issue("ep-unmapped", issue_type="epic", status="open", external_ref="BD-018", labels=["phase:M0"], closed_at=None),
        # 13 non-epic issues across all 7 lanes:
        # 1-2: m0-exit (1 closed, 1 open ready)
        _issue("m0-1", external_ref="BD-027.01", parent="ep-m0", status="closed"),
        _issue("m0-2", external_ref="BD-027.02", parent="ep-m0", status="open", closed_at=None),
        # 3-4: product (1 closed under FW-76, 1 open blocked by m0-2 under M1 product crate label)
        _issue("pr-1", external_ref="FW-76.01", parent="ep-prod", status="closed"),
        _issue(
            "pr-2", external_ref="BD-107.01", status="open", closed_at=None,
            labels=["phase:M1", "crate:fchem-cli"], blocks=["m0-2"],
        ),
        # 5-6: data (1 under FW-78, 1 kind:data outside M0 chain)
        _issue("da-1", external_ref="FW-78.01", parent="ep-data", status="closed"),
        _issue("da-2", external_ref="BD-122.01", labels=["kind:data", "phase:M1"], status="closed"),
        # 7-9: research (planted title "fchem CLI cleanup" under research epic, plus track:research, plus loose Track-B task)
        _issue("re-1", title="fchem CLI cleanup", external_ref="FW-73.01", parent="ep-res", status="closed"),
        _issue("re-2", labels=["track:research"], status="closed"),
        _issue("fc-bd-001-xyz1", title="Loose lab check", status="closed"),
        # 10: site (under FW-60)
        _issue("si-1", external_ref="FW-60.03", parent="ep-site", status="closed"),
        # 11: steering (under FW-79)
        _issue("st-1", external_ref="FW-79.05", parent="ep-steer", status="closed"),
        # 12: other (under unmapped M0 epic BD-018)
        _issue("ot-1", external_ref="BD-018.01", parent="ep-unmapped", status="closed"),
        # 13: closed outside window (must not change Dec 15-22 counts)
        _issue("old-1", external_ref="FW-76.99", parent="ep-prod", status="closed", created_at="2026-12-01T00:00:00Z", closed_at="2026-12-05T00:00:00Z"),
    ]


def _poisson(rng: random.Random, lam: float) -> int:
    """Knuth algorithm for exact Poisson(lam) using stdlib random only."""
    limit = math.exp(-lam)
    k = 0
    p = 1.0
    while True:
        k += 1
        p *= rng.random()
        if p <= limit:
            return k - 1


class TestFW7905EffortSplit(unittest.TestCase):
    def test_unit_20_issue_fixture_covers_every_lane_and_unmapped_epic(self) -> None:
        fixture = _fixture_20_issues()
        self.assertEqual(len(fixture), 20)
        rep = es.compute_effort_report(fixture, since=date(2026, 12, 15), until=date(2026, 12, 22))
        by_lane = {r["lane"]: r for r in rep["lanes"]}
        self.assertEqual(tuple(r["lane"] for r in rep["lanes"]), es.LANES)

        # Exact expected closures per lane in Dec 15-22:
        self.assertEqual(by_lane["m0-exit"]["closures"], 1)
        self.assertEqual(by_lane["m0-exit"]["open"], 1)
        self.assertEqual(by_lane["m0-exit"]["ready"], 1)

        self.assertEqual(by_lane["product"]["closures"], 1)  # old-1 excluded!
        self.assertEqual(by_lane["product"]["open"], 1)
        self.assertEqual(by_lane["product"]["ready"], 0)  # pr-2 is blocked by open m0-2!

        self.assertEqual(by_lane["data"]["closures"], 2)
        # Planted defect #1: "fchem CLI cleanup" under research epic MUST count as research!
        self.assertEqual(by_lane["research"]["closures"], 3)
        self.assertEqual(by_lane["site"]["closures"], 1)
        self.assertEqual(by_lane["steering"]["closures"], 1)
        self.assertEqual(by_lane["other"]["closures"], 1)

        # Unmapped epic BD-018 is reported, never silently dropped.
        self.assertEqual([e["external_ref"] for e in rep["unmapped_epics"]], ["BD-018"])
        self.assertEqual(rep["missing_closed_at"], [])

    def test_property_reordering_jsonl_and_out_of_window_invariance(self) -> None:
        fixture = _fixture_20_issues()
        base = es.compute_effort_report(fixture, since=date(2026, 12, 15), until=date(2026, 12, 22))

        rng = random.Random(7905)
        for _ in range(10):
            shuffled = list(fixture)
            rng.shuffle(shuffled)
            got = es.compute_effort_report(shuffled, since=date(2026, 12, 15), until=date(2026, 12, 22))
            self.assertEqual(json.dumps(got, sort_keys=True), json.dumps(base, sort_keys=True))

        # Adding a closed issue completely outside [since, until] changes zero window counts.
        extra = fixture + [
            _issue(
                "out-win-1", external_ref="BD-027.99", parent="ep-m0", status="closed",
                created_at="2026-12-01T00:00:00Z", closed_at="2026-12-10T00:00:00Z",
            )
        ]
        got_extra = es.compute_effort_report(extra, since=date(2026, 12, 15), until=date(2026, 12, 22))
        self.assertEqual(got_extra["lanes"], base["lanes"])
        self.assertEqual(got_extra["m0_exit_alarm"], base["m0_exit_alarm"])

    def test_property_eprocess_ville_10000_null_lanes_and_growing_lane_detection(self) -> None:
        # 10,000 simulated non-growing lanes (mean x_t = 0, Poisson(3) arrivals - Poisson(3) closures over 60 days).
        rng = random.Random(790501)
        n_trials = 10_000
        horizon_days = 60
        false_alarms = 0
        slope = es.ALARM_BET_FRACTION / es.ALARM_SCALE
        threshold = es.ALARM_THRESHOLD
        for _ in range(n_trials):
            e_val = 1.0
            for _d in range(horizon_days):
                x = _poisson(rng, 3.0) - _poisson(rng, 3.0)
                e_val *= max(0.0, 1.0 + slope * x)
                if e_val >= threshold:
                    false_alarms += 1
                    break
        rate = false_alarms / n_trials
        # Ville's inequality guarantees P_H0(sup E_t >= 20) <= 0.05; allow 3*SE Monte Carlo margin (0.0065).
        se = math.sqrt(es.ALARM_ALPHA * (1.0 - es.ALARM_ALPHA) / n_trials)
        self.assertLessEqual(
            rate,
            es.ALARM_ALPHA + 3.0 * se,
            f"false alarm rate {rate:.4f} exceeded alpha={es.ALARM_ALPHA} + 3*SE",
        )

        # Deterministic lane growing by +4/day must fire within 30 days (exact analytical day: 27).
        daily_grow = [(f"2026-12-{d:02d}", 7, 3) for d in range(1, 31)]
        res = es.run_betting_eprocess(daily_grow)
        self.assertTrue(res.alarmed)
        self.assertEqual(res.alarm_day, "2026-12-27")

        # Noisy lane growing by mean +4/day (Poisson(7) - Poisson(3)) fires within 60 days in >= 99% of runs.
        detected = 0
        for _ in range(500):
            e_val = 1.0
            for _d in range(60):
                x = _poisson(rng, 7.0) - _poisson(rng, 3.0)
                e_val *= max(0.0, 1.0 + slope * x)
                if e_val >= threshold:
                    detected += 1
                    break
        self.assertGreaterEqual(detected / 500.0, 0.99)

    def test_planted_defects_missing_closed_at_and_alarm_parameter_tamper_and_reset(self) -> None:
        fixture = _fixture_20_issues()
        # Planted defect #2: closed bead with no closed_at must be reported, not silently dropped.
        fixture_missing = fixture + [
            _issue("closed-no-ts", external_ref="FW-76.50", parent="ep-prod", status="closed", closed_at=None)
        ]
        rep = es.compute_effort_report(fixture_missing, since=date(2026, 12, 15), until=date(2026, 12, 22))
        self.assertEqual(len(rep["missing_closed_at"]), 1)
        self.assertEqual(rep["missing_closed_at"][0]["id"], "closed-no-ts")
        self.assertEqual(rep["missing_closed_at"][0]["lane"], "product")

        # Planted defect #3: changing alpha or bet_fraction between runs must be refused!
        with tempfile.TemporaryDirectory() as tmp:
            tmp_dir = Path(tmp)
            issues_file = tmp_dir / "issues.jsonl"
            issues_file.write_text("\n".join(json.dumps(r) for r in fixture) + "\n", encoding="utf-8")
            state_file = tmp_dir / "alarm_state.json"

            # First honest run writes locked state.
            p1 = subprocess.run(
                [
                    sys.executable, "-I", str(HERE / "effort_split.py"),
                    "--since", "2026-12-15", "--until", "2026-12-22",
                    "--issues", str(issues_file), "--state", str(state_file), "--json",
                ],
                capture_output=True, text=True,
            )
            self.assertEqual(p1.returncode, 0, p1.stderr)

            # Attempt changing --alpha between runs -> refused (exit 2).
            p_alpha = subprocess.run(
                [
                    sys.executable, "-I", str(HERE / "effort_split.py"),
                    "--since", "2026-12-15", "--until", "2026-12-22",
                    "--issues", str(issues_file), "--state", str(state_file), "--alpha", "0.10",
                ],
                capture_output=True, text=True,
            )
            self.assertNotEqual(p_alpha.returncode, 0)
            self.assertIn("refused alarm parameter change", p_alpha.stderr)

            # Attempt changing --bet-fraction between runs -> refused (exit 2).
            p_bet = subprocess.run(
                [
                    sys.executable, "-I", str(HERE / "effort_split.py"),
                    "--since", "2026-12-15", "--until", "2026-12-22",
                    "--issues", str(issues_file), "--state", str(state_file), "--bet-fraction", "0.50",
                ],
                capture_output=True, text=True,
            )
            self.assertNotEqual(p_bet.returncode, 0)
            self.assertIn("refused alarm parameter change", p_bet.stderr)

            # Also verify a tampered prior state file with modified alpha is refused!
            st = json.loads(state_file.read_text(encoding="utf-8"))
            st["alpha"] = 0.01
            state_file.write_text(json.dumps(st), encoding="utf-8")
            p_state = subprocess.run(
                [
                    sys.executable, "-I", str(HERE / "effort_split.py"),
                    "--since", "2026-12-15", "--until", "2026-12-22",
                    "--issues", str(issues_file), "--state", str(state_file),
                ],
                capture_output=True, text=True,
            )
            self.assertNotEqual(p_state.returncode, 0)
            self.assertIn("refused alarm parameter change", p_state.stderr)

        # Verify latched alarm stays alarmed until explicit owner reset decision.
        latched = {"alpha": es.ALARM_ALPHA, "bet_fraction": es.ALARM_BET_FRACTION, "scale": es.ALARM_SCALE,
                   "e_value": 25.0, "max_e_value": 25.0, "alarmed": True, "alarm_day": "2026-12-10"}
        still_alarmed = es.run_betting_eprocess([("2026-12-15", 0, 5)], prior_state=latched)
        self.assertTrue(still_alarmed.alarmed)
        cleared = es.run_betting_eprocess([("2026-12-15", 0, 5)], prior_state=latched, reset_decision="ADR-125-owner-reset")
        self.assertFalse(cleared.alarmed)
        self.assertEqual(cleared.reset_decision, "ADR-125-owner-reset")

    def test_fw_79_06_ready_supply_unit_order_invariance_and_all_four_planted_defects(self) -> None:
        ep_prod = _issue("ep-fw76", issue_type="epic", status="open", external_ref="FW-76", closed_at=None)
        ep_res = _issue("ep-fw73", issue_type="epic", status="open", external_ref="FW-73", labels=["phase:research"], closed_at=None)
        ep_site = _issue("ep-fw60", issue_type="epic", status="open", external_ref="FW-60", labels=["track:rigor"], closed_at=None)
        ep_steer = _issue("ep-fw79", issue_type="epic", status="open", external_ref="FW-79", labels=["track:steering"], closed_at=None)
        ep_unmapped = _issue("ep-mystery", issue_type="epic", status="open", external_ref="XX-99", title="Unmapped epic", closed_at=None)
        tracker = [ep_prod, ep_res, ep_site, ep_steer, ep_unmapped]

        b_prod = _issue("b-fw76-1", external_ref="FW-76.01", parent="ep-fw76", status="open", closed_at=None)
        b_res = _issue("b-fw73-1", external_ref="FW-73.01", parent="ep-fw73", status="open", closed_at=None)
        b_site = _issue("b-fw60-1", external_ref="FW-60.03", parent="ep-fw60", status="open", closed_at=None)
        b_steer = _issue("b-fw79-1", external_ref="FW-79.02", parent="ep-fw79", status="open", closed_at=None)
        b_unmapped = _issue("b-xx-1", external_ref="XX-99.01", parent="ep-mystery", status="open", closed_at=None)

        with tempfile.TemporaryDirectory() as tmp:
            tmp_dir = Path(tmp)
            issues_path = tmp_dir / "issues.jsonl"
            issues_path.write_text("\n".join(json.dumps(r) for r in tracker) + "\n", encoding="utf-8")

            def run_ready(items: list[dict], jsonl: Path | None = None) -> subprocess.CompletedProcess[str]:
                rf = tmp_dir / "ready.json"
                rf.write_text(json.dumps(items), encoding="utf-8")
                cmd = [
                    sys.executable, "-I", str(HERE / "effort_split.py"),
                    "--ready", "--ready-file", str(rf), "--issues", str(issues_path),
                ]
                if jsonl is not None:
                    cmd.extend(["--jsonl", str(jsonl)])
                return subprocess.run(cmd, capture_output=True, text=True)

            # Honest control: one FW-76 bead -> exit 0!
            log_ok = tmp_dir / "ready_ok.jsonl"
            p_ok = run_ready([b_prod], jsonl=log_ok)
            self.assertEqual(p_ok.returncode, 0, p_ok.stdout + p_ok.stderr)
            self.assertIn("product=1", p_ok.stdout)
            row = json.loads(log_ok.read_text(encoding="utf-8").strip())
            self.assertEqual(row["stage"], "FW-79.06/ready-supply")
            self.assertEqual(row["outcome"], "PASS")

            # Planted defect 1: ready list with only research beads -> exit 1!
            p_res = run_ready([b_res])
            self.assertEqual(p_res.returncode, 1)
            self.assertIn("research=1", p_res.stdout)

            # Planted defect 2: ready list with only site and steering beads -> exit 1!
            p_ss = run_ready([b_site, b_steer])
            self.assertEqual(p_ss.returncode, 1)
            self.assertIn("site=1", p_ss.stdout)
            self.assertIn("steering=1", p_ss.stdout)

            # Planted defect 3: ready bead under unmapped epic -> reported by name, counted as `other`!
            p_un = run_ready([b_unmapped])
            self.assertEqual(p_un.returncode, 1)
            self.assertIn("other=1", p_un.stdout)
            self.assertIn("XX-99", p_un.stdout)

            # Planted defect 4: empty ready list -> exit 1 with "ready queue empty", not a crash!
            p_empty = run_ready([])
            self.assertEqual(p_empty.returncode, 1)
            self.assertIn("ready queue empty", p_empty.stdout)

            # Property: order of the ready list does not matter.
            s1 = es.compute_ready_supply([b_prod, b_res, b_site, b_steer, b_unmapped], tracker)
            s2 = es.compute_ready_supply([b_unmapped, b_steer, b_site, b_res, b_prod], tracker)
            self.assertEqual(json.dumps(s1, sort_keys=True), json.dumps(s2, sort_keys=True))


if __name__ == "__main__":
    unittest.main(verbosity=2)
