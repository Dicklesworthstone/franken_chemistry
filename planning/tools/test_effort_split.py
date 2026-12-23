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

        # Deterministic lane growing by +4/day with certified -3 lower bound must fire on day 27.
        daily_grow = [(f"2026-12-{d:02d}", 7, 3) for d in range(1, 31)]
        res = es.run_betting_eprocess(daily_grow, daily_lower_bounds=[-3.0] * len(daily_grow))
        self.assertTrue(res.support_valid)
        self.assertTrue(res.alarmed)
        self.assertEqual(res.alarm_day, "2026-12-27")

        # Same favorable +4/day stream with NO certified lower bound MUST stay unsupported and OFF!
        res_no_bound = es.run_betting_eprocess(daily_grow)
        self.assertFalse(res_no_bound.support_valid)
        self.assertFalse(res_no_bound.alarmed)
        self.assertEqual(res_no_bound.alarm_status, "unsupported")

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

        # Verify latched alarm stays alarmed until explicit authorized owner ruling; bare string alone is REFUSED!
        latched = {"alpha": es.ALARM_ALPHA, "bet_fraction": es.ALARM_BET_FRACTION, "scale": es.ALARM_SCALE,
                   "e_value": 25.0, "max_e_value": 25.0, "alarmed": True, "alarm_day": "2026-12-10",
                   "first_valid_crossing_day": "2026-12-10", "support_valid": True}
        still_alarmed = es.run_betting_eprocess([("2026-12-15", 0, 5)], prior_state=latched, daily_lower_bounds=[-10.0])
        self.assertTrue(still_alarmed.alarmed)
        with self.assertRaises(ValueError):
            es.run_betting_eprocess(
                [("2026-12-15", 0, 5)], prior_state=latched, reset_decision="ADR-125-bare-string-unverified", daily_lower_bounds=[-10.0]
            )
        ruling = {
            "decision_id": "ADR-125-owner-reset",
            "authorized_by": "owner",
            "scope": "m0-exit-alarm-reset",
            "effective_day": "2026-12-15",
            "reason": "verified cohort baseline reset",
        }
        cleared = es.run_betting_eprocess(
            [("2026-12-15", 0, 5)],
            prior_state=latched,
            reset_decision="ADR-125-owner-reset",
            reset_ruling=ruling,
            daily_lower_bounds=[-10.0],
        )
        self.assertFalse(cleared.alarmed)
        self.assertEqual(cleared.reset_decision, "ADR-125-owner-reset")
        self.assertIsNotNone(cleared.reset_ruling_digest)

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

    def test_fw_79_16_18_sparse_ready_join_and_owner_vs_contributor_supply(self) -> None:
        ep_bd561 = _issue("fc-bd-561-pma", issue_type="epic", status="open", external_ref="BD-561", closed_at=None)
        ep_fw76 = _issue("ep-fw76", issue_type="epic", status="open", external_ref="FW-76", closed_at=None)
        full_owner = _issue(
            "fc-bd-561-pma.5",
            title="BD-561.05 Data-availability requests",
            external_ref="BD-561.05",
            labels=["group:data", "kind:data", "phase:M0", "wp:WP-34"],
            parent="fc-bd-561-pma",
            status="open",
            closed_at=None,
        )
        full_eng = _issue(
            "b-fw76-2",
            external_ref="FW-76.02",
            labels=["kind:code"],
            parent="ep-fw76",
            status="open",
            closed_at=None,
        )
        full_res = _issue("fc-bd-001-res9", title="Research check", status="open", closed_at=None)
        tracker = [ep_bd561, ep_fw76, full_owner, full_eng, full_res]

        # Sparse rows matching real `br ready --json` (omits external_ref and dependencies).
        def strip_sparse(row: dict) -> dict:
            return {k: v for k, v in row.items() if k not in ("external_ref", "dependencies")}

        sparse_only_owner = [strip_sparse(full_owner), strip_sparse(full_res)]
        full_only_owner = [full_owner, full_res]
        s_sparse = es.compute_ready_supply(sparse_only_owner, tracker, owner_ids=frozenset())
        s_full = es.compute_ready_supply(full_only_owner, tracker, owner_ids=frozenset())
        self.assertEqual(json.dumps(s_sparse, sort_keys=True), json.dumps(s_full, sort_keys=True))
        # BD-561.05 must classify under m0-exit (NOT data), literal supply=True, contributor=False!
        self.assertEqual(s_sparse["counts"]["m0-exit"], 1)
        self.assertEqual(s_sparse["counts"]["data"], 0)
        self.assertTrue(s_sparse["literal_supply_ok"])
        self.assertEqual(s_sparse["operational_engineering_ready"], 0)
        self.assertFalse(s_sparse["contributor_can_start"])
        self.assertEqual([x["external_ref"] for x in s_sparse["owner_only_items"]], ["BD-561.05"])
        self.assertEqual(s_sparse["exit_code"], 0)
        self.assertIn("WARN no contributor-startable", s_sparse["message"])

        # Strict contributor mode exits 1 when only owner-only exit/product items are ready.
        s_strict = es.compute_ready_supply(sparse_only_owner, tracker, owner_ids=frozenset(), strict_contributor=True)
        self.assertEqual(s_strict["exit_code"], 1)

        # Adding a contributor-startable product task turns contributor_can_start True AND preserves BD-561.05!
        s_both_sparse = es.compute_ready_supply(
            [strip_sparse(full_owner), strip_sparse(full_eng), strip_sparse(full_res)],
            tracker,
            owner_ids=frozenset(),
        )
        s_both_full = es.compute_ready_supply([full_owner, full_eng, full_res], tracker, owner_ids=frozenset())
        self.assertEqual(json.dumps(s_both_sparse, sort_keys=True), json.dumps(s_both_full, sort_keys=True))
        self.assertTrue(s_both_sparse["contributor_can_start"])
        self.assertEqual(s_both_sparse["operational_engineering_ready"], 1)
        self.assertEqual(s_both_sparse["contributor_counts"]["product"], 1)
        self.assertEqual(s_both_sparse["contributor_counts"]["m0-exit"], 0)
        self.assertEqual([x["external_ref"] for x in s_both_sparse["owner_only_items"]], ["BD-561.05"])

        # Property: duplicate identical rows and title edits leave supply unchanged.
        dup_owner = [strip_sparse(full_owner), strip_sparse(full_owner), dict(strip_sparse(full_res), title="product fchem CLI")]
        s_dup = es.compute_ready_supply(dup_owner, tracker, owner_ids=frozenset())
        self.assertEqual(json.dumps(s_dup, sort_keys=True), json.dumps(s_full, sort_keys=True))

        # Planted defects (FW-79.16):
        # (a) False product external_ref on owner row -> structural conflict, exit 2, zero contributor supply!
        spoofed_owner = dict(strip_sparse(full_owner), external_ref="FW-76.99")
        s_spoof = es.compute_ready_supply([spoofed_owner], tracker, owner_ids=frozenset())
        self.assertFalse(s_spoof["snapshot_valid"])
        self.assertEqual(s_spoof["exit_code"], 2)
        self.assertEqual(s_spoof["operational_engineering_ready"], 0)
        self.assertFalse(s_spoof["contributor_can_start"])
        self.assertGreater(len(s_spoof["structural_conflicts"]), 0)

        # (b) Unknown ID labelled product -> rejected, exit 2, zero contributor supply!
        fake_unknown = _issue("unknown-prod-99", external_ref="FW-76.99", labels=["track:staged-cli"], status="open", closed_at=None)
        s_unk = es.compute_ready_supply([strip_sparse(full_owner), fake_unknown], tracker, owner_ids=frozenset())
        self.assertFalse(s_unk["snapshot_valid"])
        self.assertEqual(s_unk["exit_code"], 2)
        self.assertEqual(s_unk["unknown_ready_ids"], ["unknown-prod-99"])
        self.assertEqual(s_unk["operational_engineering_ready"], 0)

        # (c) Conflicting duplicate ready rows -> rejected!
        s_conf_dup = es.compute_ready_supply([strip_sparse(full_owner), dict(strip_sparse(full_owner), priority=0)], tracker, owner_ids=frozenset())
        self.assertFalse(s_conf_dup["snapshot_valid"])
        self.assertEqual(s_conf_dup["exit_code"], 2)

        # (d) Unavailable owner estimates source is never concealed!
        s_no_est = es.compute_ready_supply(
            sparse_only_owner, tracker, estimates_path=Path("/nonexistent/fw80/ESTIMATES.tsv")
        )
        self.assertFalse(s_no_est["owner_estimates_source"]["available"])
        self.assertIn("UNAVAILABLE", s_no_est["message"])

    def test_fw_79_17_alarm_chunk_continuation_support_restriction_and_nine_parent_series(self) -> None:
        # 1. Exact chunk continuation (Reality Check case 1): 27 days of +4/day with certified -3 bound,
        # tested across EVERY single split k = 1..26 (including day 14)!
        daily_27 = [(f"2026-12-{d:02d}", 7, 3) for d in range(1, 28)]
        lb_27 = [-3.0] * 27
        full = es.run_betting_eprocess(daily_27, daily_lower_bounds=lb_27)
        self.assertTrue(full.support_valid)
        self.assertTrue(full.alarmed)
        self.assertEqual(full.alarm_day, "2026-12-27")
        self.assertEqual(full.first_valid_crossing_day, "2026-12-27")

        for cut in range(1, 27):
            p1 = es.run_betting_eprocess(daily_27[:cut], daily_lower_bounds=lb_27[:cut])
            self.assertFalse(p1.alarmed, f"should not cross before day 27 at cut={cut}")
            prior = {
                "schema": es.ALARM_STATE_SCHEMA,
                "policy": p1.policy,
                "alpha": p1.alpha,
                "bet_fraction": p1.bet_fraction,
                "scale": p1.scale,
                "population": p1.population,
                "origin_since": p1.origin_since,
                "prefix_digest": p1.prefix_digest,
                "daily_digests": dict(p1.daily_digests),
                "e_value": p1.e_value,
                "e_value_exact": p1.e_value,
                "e_value_rational": p1.e_value_rational,
                "max_e_value": p1.max_e_value,
                "max_e_value_exact": p1.max_e_value,
                "max_e_value_rational": p1.max_e_value_rational,
                "alarmed": p1.alarmed,
                "alarm_day": p1.alarm_day,
                "first_valid_crossing_day": p1.first_valid_crossing_day,
                "last_accepted_day": p1.last_accepted_day,
                "support_valid": p1.support_valid,
                "support_violations": list(p1.support_violations),
                "last_window": {"since": daily_27[0][0], "until": daily_27[cut - 1][0], "days": cut},
            }
            p2 = es.run_betting_eprocess(daily_27[cut:], daily_lower_bounds=lb_27[cut:], prior_state=prior)
            self.assertTrue(p2.alarmed, f"split at cut={cut} failed to cross")
            self.assertEqual(p2.alarm_day, "2026-12-27")
            self.assertEqual(p2.prefix_digest, full.prefix_digest, f"chunk-invariant digest diverged at cut={cut}")
            self.assertEqual(p2.e_value_rational, full.e_value_rational)
            self.assertAlmostEqual(p2.e_value, full.e_value, places=9)
            self.assertAlmostEqual(p2.max_e_value, full.max_e_value, places=9)

        # Boundary probes: -33 allowed (1 + 0.03*(-33) = 0.01 > 0); -34 rejected (factor -0.02 < 0)!
        ok_33 = es.run_betting_eprocess([("2026-12-01", 0, 33)], daily_lower_bounds=[-33.0])
        self.assertTrue(ok_33.support_valid)
        self.assertAlmostEqual(ok_33.e_value, 0.01, places=9)
        bad_34 = es.run_betting_eprocess([("2026-12-01", 0, 34)], daily_lower_bounds=[-34.0])
        self.assertFalse(bad_34.support_valid)
        self.assertFalse(bad_34.alarmed)
        self.assertEqual(bad_34.alarm_status, "unsupported")

        # Contradicted lower bound (stated -3, observed -5) -> unsupported!
        contra = es.run_betting_eprocess([("2026-12-01", 0, 5)], daily_lower_bounds=[-3.0])
        self.assertFalse(contra.support_valid)
        self.assertEqual(contra.alarm_status, "unsupported")

        # Overlapping, gap, duplicate, out-of-order, population-switch, and corrupt prior_state are all refused!
        p14 = es.run_betting_eprocess(daily_27[:14], daily_lower_bounds=lb_27[:14])
        prior14 = {
            "alpha": p14.alpha, "bet_fraction": p14.bet_fraction, "scale": p14.scale,
            "population": p14.population, "e_value_exact": p14.e_value, "max_e_value_exact": p14.max_e_value,
            "alarmed": False, "alarm_day": None, "support_valid": True,
            "last_accepted_day": "2026-12-14",
        }
        with self.assertRaises(ValueError):
            es.run_betting_eprocess(daily_27[13:], daily_lower_bounds=lb_27[13:], prior_state=prior14)  # overlap
        with self.assertRaises(ValueError):
            es.run_betting_eprocess(daily_27[15:], daily_lower_bounds=lb_27[15:], prior_state=prior14)  # gap day 15
        with self.assertRaises(ValueError):
            es.run_betting_eprocess([("2026-12-02", 1, 0), ("2026-12-01", 1, 0)], daily_lower_bounds=[-3.0, -3.0])
        with self.assertRaises(ValueError):
            es.run_betting_eprocess(daily_27[14:], daily_lower_bounds=lb_27[14:], prior_state=prior14, population="nine-parent")
        with self.assertRaises(ValueError):
            es.run_betting_eprocess(
                daily_27[14:], daily_lower_bounds=lb_27[14:],
                prior_state=dict(prior14, alarmed=True, alarm_day=None),
            )

        # Earlier valid crossing stays distinct from a later unsupported update!
        valid_crossed = {
            "alpha": full.alpha, "bet_fraction": full.bet_fraction, "scale": full.scale,
            "population": full.population, "e_value_exact": full.e_value, "max_e_value_exact": full.max_e_value,
            "alarmed": True, "alarm_day": "2026-12-27", "first_valid_crossing_day": "2026-12-27",
            "support_valid": True, "last_accepted_day": "2026-12-27",
        }
        later_unsup = es.run_betting_eprocess(
            [("2026-12-28", 5, 0)], daily_lower_bounds=[-50.0], prior_state=valid_crossed
        )
        self.assertTrue(later_unsup.alarmed)
        self.assertEqual(later_unsup.first_valid_crossing_day, "2026-12-27")
        self.assertFalse(later_unsup.support_valid)
        self.assertEqual(later_unsup.alarm_status, "latched_prior_valid_now_unsupported")

        # 2. Support restriction (Reality Check case 2): 82 open items -> predictable lower bound -82 < -33.3333.
        # Six consecutive +25 days would cross 20 (1.75^6 = 28.72), but alarm MUST stay OFF!
        six_plus25 = [(f"2026-12-{d:02d}", 25, 0) for d in range(1, 7)]
        lbs = [-(82.0 + 25.0 * i) for i in range(6)]
        unsup = es.run_betting_eprocess(six_plus25, daily_lower_bounds=lbs)
        self.assertFalse(unsup.support_valid)
        self.assertFalse(unsup.alarmed)
        self.assertEqual(unsup.alarm_status, "unsupported")
        self.assertGreater(len(unsup.support_violations), 0)

        # Observed x_t = -75 (raw factor = -1.25 < 0) also invalidates support even without daily_lower_bounds.
        obs_viol = es.run_betting_eprocess([("2026-12-01", 0, 75), *[("2026-12-0" + str(d), 25, 0) for d in range(2, 9)]])
        self.assertFalse(obs_viol.support_valid)
        self.assertFalse(obs_viol.alarmed)
        self.assertEqual(obs_viol.alarm_status, "unsupported")

        # 3. Tracker-level chunked vs one-window additivity, --days 7, and 9-parent vs forward-only series.
        ep_m0 = _issue("ep-bd027", issue_type="epic", status="open", external_ref="BD-027", closed_at=None)
        ep_fw75 = _issue("ep-fw75", issue_type="epic", status="open", external_ref="FW-75", closed_at=None)
        tracker = [
            ep_m0,
            ep_fw75,
            _issue("m0-a", external_ref="BD-027.01", parent="ep-bd027", status="closed", created_at="2026-12-16T01:00:00Z", closed_at="2026-12-17T01:00:00Z"),
            _issue("m0-b", external_ref="BD-027.02", parent="ep-bd027", status="open", created_at="2026-12-20T01:00:00Z", closed_at=None),
            _issue("fw-a", external_ref="FW-75.01", parent="ep-fw75", status="open", created_at="2026-12-21T01:00:00Z", closed_at=None),
        ]
        rep_all = es.compute_effort_report(tracker, since=date(2026, 12, 16), until=date(2026, 12, 22), owner_ids=frozenset())
        rep_c1 = es.compute_effort_report(tracker, since=date(2026, 12, 16), until=date(2026, 12, 19), owner_ids=frozenset())
        st_c1 = dict(rep_c1["m0_exit_alarm"], last_window=rep_c1["window"])
        rep_c2 = es.compute_effort_report(tracker, since=date(2026, 12, 20), until=date(2026, 12, 22), prior_state=st_c1, owner_ids=frozenset())

        self.assertEqual(rep_all["window"]["days"], 7)
        for lane in es.LANES:
            r_all = next(x for x in rep_all["lanes"] if x["lane"] == lane)
            r_1 = next(x for x in rep_c1["lanes"] if x["lane"] == lane)
            r_2 = next(x for x in rep_c2["lanes"] if x["lane"] == lane)
            self.assertEqual(r_all["arrivals"], r_1["arrivals"] + r_2["arrivals"])
            self.assertEqual(r_all["closures"], r_1["closures"] + r_2["closures"])
            self.assertEqual(r_all["net_flow"], r_1["net_flow"] + r_2["net_flow"])
        self.assertTrue(rep_all["m0_exit_alarm"]["support_valid"])
        self.assertAlmostEqual(rep_c2["m0_exit_alarm"]["e_value_exact"], rep_all["m0_exit_alarm"]["e_value_exact"], places=9)

        # Nine-parent baseline stays separate from FW-75 forward child.
        self.assertEqual(rep_all["m0_exit_series"]["nine_parent"]["arrivals"], 2)
        self.assertEqual(rep_all["m0_exit_series"]["nine_parent"]["closures"], 1)
        self.assertEqual(rep_all["m0_exit_series"]["forward_only"]["arrivals"], 1)
        self.assertEqual(rep_all["m0_exit_series"]["forward_only"]["closures"], 0)

        # CLI --days 7 --until 2026-12-22 produces exact 7 inclusive UTC days 2026-12-16..2026-12-22.
        with tempfile.TemporaryDirectory() as tmp:
            issues_path = Path(tmp) / "issues.jsonl"
            issues_path.write_text("\n".join(json.dumps(r) for r in tracker) + "\n", encoding="utf-8")
            p = subprocess.run(
                [sys.executable, "-I", str(HERE / "effort_split.py"), "--days", "7", "--until", "2026-12-22", "--issues", str(issues_path), "--json"],
                capture_output=True, text=True,
            )
            self.assertEqual(p.returncode, 0, p.stderr)
            got = json.loads(p.stdout)
            self.assertEqual(got["window"], {"since": "2026-12-16", "until": "2026-12-22", "days": 7})

        # Tracker with 40 open m0-exit items (> 33.33) marks alarm unsupported and off.
        big_tracker = [ep_m0] + [
            _issue(f"m0-old-{i}", external_ref=f"BD-027.{i+10:02d}", parent="ep-bd027", status="open", created_at="2026-12-01T00:00:00Z", closed_at=None)
            for i in range(40)
        ]
        rep_big = es.compute_effort_report(big_tracker, since=date(2026, 12, 16), until=date(2026, 12, 22), owner_ids=frozenset())
        self.assertFalse(rep_big["m0_exit_alarm"]["support_valid"])
        self.assertFalse(rep_big["m0_exit_alarm"]["alarmed"])
        self.assertEqual(rep_big["m0_exit_alarm"]["alarm_status"], "unsupported")

    def test_fw_79_19_counterexample_20_71_vs_10_9_prefix_reconstruction_and_chunk_invariance(self) -> None:
        ep_m0 = _issue("ep-bd027", issue_type="epic", status="open", external_ref="BD-027", created_at="2026-11-01T00:00:00Z", closed_at=None)
        ep_data = _issue("ep-fw78", issue_type="epic", status="open", external_ref="FW-78", created_at="2026-11-01T00:00:00Z", closed_at=None)

        # Build the exact 20.71 vs 10.9 counterexample:
        # 0 opening tasks; day 1 (2026-12-01) adds 30 under BD-027; day 2 (2026-12-02) adds 330 under BD-027.
        day1_items = [
            _issue(f"d1-{i:03d}", external_ref=f"BD-027.{i+1:02d}", parent="ep-bd027", status="open", created_at="2026-12-01T08:00:00Z", closed_at=None)
            for i in range(30)
        ]
        day2_items = [
            _issue(f"d2-{i:03d}", external_ref=f"BD-027.{i+101:03d}", parent="ep-bd027", status="open", created_at="2026-12-02T08:00:00Z", closed_at=None)
            for i in range(330)
        ]
        orig_tracker = [ep_m0, ep_data, *day1_items, *day2_items]

        # 1. Full replay on original tracker -> exact 19/10 * 109/10 = 2071/100 = 20.71 (valid crossing day 2!).
        rep_full = es.compute_effort_report(orig_tracker, since=date(2026, 12, 1), until=date(2026, 12, 2), owner_ids=frozenset())
        al_full = rep_full["m0_exit_alarm"]
        self.assertTrue(al_full["support_valid"])
        self.assertTrue(al_full["alarmed"])
        self.assertEqual(al_full["alarm_day"], "2026-12-02")
        self.assertEqual(al_full["e_value_rational"], "2071/100")
        self.assertEqual(al_full["daily"][1]["opening_count"], 30)
        self.assertEqual(al_full["daily"][1]["lower_bound_rational"], "-30")

        # 2. Legitimate split (day 1 saved, then day 2 on unchanged tracker) -> BIT-IDENTICAL digest & 2071/100!
        rep_d1 = es.compute_effort_report(orig_tracker, since=date(2026, 12, 1), until=date(2026, 12, 1), owner_ids=frozenset())
        saved_d1 = dict(rep_d1["m0_exit_alarm"], last_window=rep_d1["window"])
        self.assertEqual(saved_d1["e_value_rational"], "19/10")
        self.assertFalse(saved_d1["alarmed"])

        rep_d2_ok = es.compute_effort_report(
            orig_tracker, since=date(2026, 12, 2), until=date(2026, 12, 2), prior_state=saved_d1, owner_ids=frozenset()
        )
        al_d2_ok = rep_d2_ok["m0_exit_alarm"]
        self.assertTrue(al_d2_ok["history_verified"])
        self.assertEqual(al_d2_ok["history_status"], "verified")
        self.assertTrue(al_d2_ok["alarmed"])
        self.assertEqual(al_d2_ok["alarm_day"], "2026-12-02")
        self.assertEqual(al_d2_ok["e_value_rational"], "2071/100")
        self.assertEqual(al_d2_ok["prefix_digest"], al_full["prefix_digest"])
        self.assertEqual(al_d2_ok["daily_digests"], al_full["daily_digests"])

        # 3. Reparent day 1's 30 children to FW-78 while keeping every single ID identical!
        reparented_day1 = [
            _issue(f"d1-{i:03d}", external_ref=f"FW-78.{i+1:02d}", parent="ep-fw78", status="open", created_at="2026-12-01T08:00:00Z", closed_at=None)
            for i in range(30)
        ]
        reparented_tracker = [ep_m0, ep_data, *reparented_day1, *day2_items]

        # Full replay on reparented tracker -> exact 109/10 = 10.9 (NO crossing!).
        rep_repar_full = es.compute_effort_report(reparented_tracker, since=date(2026, 12, 1), until=date(2026, 12, 2), owner_ids=frozenset())
        self.assertTrue(rep_repar_full["m0_exit_alarm"]["support_valid"])
        self.assertFalse(rep_repar_full["m0_exit_alarm"]["alarmed"])
        self.assertEqual(rep_repar_full["m0_exit_alarm"]["e_value_rational"], "109/10")
        self.assertEqual(rep_repar_full["m0_exit_alarm"]["daily"][1]["opening_count"], 0)

        # Stale continuation from saved_d1 onto reparented tracker MUST detect 2026-12-01 & suppress alarm!
        rep_stale = es.compute_effort_report(
            reparented_tracker, since=date(2026, 12, 2), until=date(2026, 12, 2), prior_state=saved_d1, owner_ids=frozenset()
        )
        al_stale = rep_stale["m0_exit_alarm"]
        self.assertFalse(al_stale["history_verified"])
        self.assertEqual(al_stale["history_status"], "history_mismatch")
        self.assertEqual(al_stale["alarm_status"], "unavailable_history_mismatch")
        self.assertFalse(al_stale["alarm_available"])
        self.assertFalse(al_stale["alarmed"])
        self.assertFalse(al_stale["state_should_persist"])
        self.assertEqual(al_stale["first_affected_day"], "2026-12-01")
        self.assertEqual(al_stale["affected_days"], ["2026-12-01"])
        self.assertEqual(al_stale["prior_report_scope"], "refers_to_different_snapshot")
        self.assertIsNotNone(al_stale["recovery_route"])
        self.assertNotEqual(al_stale["prior_prefix_digest"], al_stale["reconstructed_prefix_digest"])
        # Raw day-2 counts remain fully visible!
        self.assertEqual(al_stale["daily"][0]["arrivals"], 330)
        self.assertEqual(al_stale["daily"][0]["closures"], 0)

        # 4. Identical totals (30 on day 1) with 1 substituted member ID -> MUST still be detected!
        sub_day1 = list(day1_items[:-1]) + [
            _issue("d1-SUBSTITUTED", external_ref="BD-027.99", parent="ep-bd027", status="open", created_at="2026-12-01T08:00:00Z", closed_at=None)
        ]
        rep_sub = es.compute_effort_report(
            [ep_m0, ep_data, *sub_day1, *day2_items],
            since=date(2026, 12, 2), until=date(2026, 12, 2), prior_state=saved_d1, owner_ids=frozenset(),
        )
        self.assertEqual(rep_sub["m0_exit_alarm"]["history_status"], "history_mismatch")
        self.assertEqual(rep_sub["m0_exit_alarm"]["first_affected_day"], "2026-12-01")
        self.assertFalse(rep_sub["m0_exit_alarm"]["alarmed"])

        # 5. Legitimate later closure on day 2 MUST NOT invalidate verified day-1 prefix,
        #    while retroactive closure on day 1 MUST invalidate day 1!
        later_closed = list(day1_items)
        later_closed[0] = _issue(
            "d1-000", external_ref="BD-027.01", parent="ep-bd027", status="closed",
            created_at="2026-12-01T08:00:00Z", closed_at="2026-12-02T12:00:00Z",
        )
        rep_later_clo = es.compute_effort_report(
            [ep_m0, ep_data, *later_closed, *day2_items],
            since=date(2026, 12, 2), until=date(2026, 12, 2), prior_state=saved_d1, owner_ids=frozenset(),
        )
        self.assertTrue(rep_later_clo["m0_exit_alarm"]["history_verified"])
        self.assertEqual(rep_later_clo["m0_exit_alarm"]["daily"][0]["closures"], 1)

        retro_closed = list(day1_items)
        retro_closed[0] = _issue(
            "d1-000", external_ref="BD-027.01", parent="ep-bd027", status="closed",
            created_at="2026-12-01T08:00:00Z", closed_at="2026-12-01T18:00:00Z",
        )
        rep_retro_clo = es.compute_effort_report(
            [ep_m0, ep_data, *retro_closed, *day2_items],
            since=date(2026, 12, 2), until=date(2026, 12, 2), prior_state=saved_d1, owner_ids=frozenset(),
        )
        self.assertEqual(rep_retro_clo["m0_exit_alarm"]["history_status"], "history_mismatch")
        self.assertEqual(rep_retro_clo["m0_exit_alarm"]["first_affected_day"], "2026-12-01")
        self.assertFalse(rep_retro_clo["m0_exit_alarm"]["alarmed"])

        # 6. Support boundary: 33 vs 34 opening items + zero-increment day!
        open_33 = [ep_m0] + [
            _issue(f"o-{i}", external_ref=f"BD-027.{i+1:02d}", parent="ep-bd027", status="open", created_at="2026-11-20T00:00:00Z", closed_at=None)
            for i in range(33)
        ]
        rep_33 = es.compute_effort_report(open_33, since=date(2026, 12, 1), until=date(2026, 12, 1), owner_ids=frozenset())
        self.assertTrue(rep_33["m0_exit_alarm"]["support_valid"])
        self.assertEqual(rep_33["m0_exit_alarm"]["e_value_rational"], "1")
        self.assertEqual(rep_33["m0_exit_alarm"]["daily"][0]["lower_bound_rational"], "-33")

        open_34 = open_33 + [
            _issue("o-33", external_ref="BD-027.34", parent="ep-bd027", status="open", created_at="2026-11-20T00:00:00Z", closed_at=None)
        ]
        rep_34 = es.compute_effort_report(open_34, since=date(2026, 12, 1), until=date(2026, 12, 1), owner_ids=frozenset())
        self.assertFalse(rep_34["m0_exit_alarm"]["support_valid"])
        self.assertEqual(rep_34["m0_exit_alarm"]["alarm_status"], "unsupported")
        self.assertEqual(rep_34["m0_exit_alarm"]["daily"][0]["lower_bound_rational"], "-34")

        # 7. Legacy v1 state, truncated v2 state, changed clock, changed/empty policy!
        legacy_v1 = {
            "alpha": 0.05, "bet_fraction": 0.75, "scale": 25.0,
            "e_value": 1.9, "max_e_value": 1.9, "alarmed": False, "alarm_day": None,
            "last_window": {"since": "2026-12-01", "until": "2026-12-01", "days": 1},
        }
        rep_legacy = es.compute_effort_report(
            orig_tracker, since=date(2026, 12, 2), until=date(2026, 12, 2), prior_state=legacy_v1, owner_ids=frozenset()
        )
        self.assertEqual(rep_legacy["m0_exit_alarm"]["alarm_status"], "unavailable_legacy_state")
        self.assertFalse(rep_legacy["m0_exit_alarm"]["alarm_available"])
        self.assertFalse(rep_legacy["m0_exit_alarm"]["state_should_persist"])
        self.assertIsNotNone(rep_legacy["m0_exit_alarm"]["recovery_route"])

        trunc_v2 = dict(saved_d1)
        trunc_v2["daily_digests"] = {}
        rep_trunc = es.compute_effort_report(
            orig_tracker, since=date(2026, 12, 2), until=date(2026, 12, 2), prior_state=trunc_v2, owner_ids=frozenset()
        )
        self.assertEqual(rep_trunc["m0_exit_alarm"]["alarm_status"], "unavailable_truncated_state")
        self.assertFalse(rep_trunc["m0_exit_alarm"]["alarm_available"])
        self.assertFalse(rep_trunc["m0_exit_alarm"]["state_should_persist"])

        bad_clock = dict(saved_d1, policy=dict(saved_d1["policy"], clock_tz="America/New_York"))
        with self.assertRaises(ValueError):
            es.compute_effort_report(orig_tracker, since=date(2026, 12, 2), until=date(2026, 12, 2), prior_state=bad_clock, owner_ids=frozenset())

        empty_policy = dict(saved_d1, policy={})
        with self.assertRaises(ValueError):
            es.compute_effort_report(orig_tracker, since=date(2026, 12, 2), until=date(2026, 12, 2), prior_state=empty_policy, owner_ids=frozenset())

        # 8. Prior valid crossing on changed snapshot is preserved in prior_result with explicit scope,
        #    while fresh continuation is suppressed!
        saved_d2_crossed = dict(al_full, last_window=rep_full["window"])
        rep_d3_changed = es.compute_effort_report(
            reparented_tracker, since=date(2026, 12, 3), until=date(2026, 12, 3), prior_state=saved_d2_crossed, owner_ids=frozenset()
        )
        al_d3 = rep_d3_changed["m0_exit_alarm"]
        self.assertEqual(al_d3["alarm_status"], "unavailable_history_mismatch")
        self.assertFalse(al_d3["alarmed"])
        self.assertEqual(al_d3["prior_result"]["first_valid_crossing_day"], "2026-12-02")
        self.assertEqual(al_d3["prior_result"]["crossing_scope"], "valid_on_prior_snapshot_only")

        # 9. Reordering JSONL lines preserves canonical daily digests identically,
        #    and in-process BLAKE3 matches `b3sum` (`vi.b3_bytes`) bit-for-bit.
        self.assertEqual(es._b3_inproc(b"fw79-19-check"), es.vi.b3_bytes(b"fw79-19-check"))
        rng = random.Random(7919)
        shuffled = list(orig_tracker)
        rng.shuffle(shuffled)
        rep_shuf = es.compute_effort_report(shuffled, since=date(2026, 12, 1), until=date(2026, 12, 2), owner_ids=frozenset())
        self.assertEqual(rep_shuf["m0_exit_alarm"]["prefix_digest"], al_full["prefix_digest"])
        self.assertEqual(rep_shuf["m0_exit_alarm"]["daily_digests"], al_full["daily_digests"])


def emit_fw79_19_evidence(log_out: Path, fixture_out: Path) -> str:
    """Run real CLI E2E cases for FW-79.19 (full, split, corrected, legacy, reset, truncated, unsupported)
    over isolated synthetic snapshots and the frozen c2fe160a 16-22 Dec reference, emit versioned state
    fixture + §56.0 JSONL log, and return the BLAKE3 digest of the log.
    """
    from datetime import datetime, timezone
    import time

    t0 = time.monotonic()
    root = HERE.parents[1]
    script = HERE / "effort_split.py"
    ref_rev = "c2fe160ab97b2c9269f9cd597e2097f9c2371da0"

    def run_cli(*args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [sys.executable, "-IB", str(script), *args],
            capture_output=True, text=True, timeout=60, check=False,
        )

    ep_m0 = _issue("ep-bd027", issue_type="epic", status="open", external_ref="BD-027", created_at="2026-11-01T00:00:00Z", closed_at=None)
    ep_fw78 = _issue("ep-fw78", issue_type="epic", status="open", external_ref="FW-78", created_at="2026-11-01T00:00:00Z", closed_at=None)
    d1_orig = [
        _issue(f"d1-{i:03d}", external_ref=f"BD-027.{i+1:02d}", parent="ep-bd027", status="open", created_at="2026-12-01T08:00:00Z", closed_at=None)
        for i in range(30)
    ]
    d1_repar = [
        _issue(f"d1-{i:03d}", external_ref=f"FW-78.{i+1:02d}", parent="ep-fw78", status="open", created_at="2026-12-01T08:00:00Z", closed_at=None)
        for i in range(30)
    ]
    d2_items = [
        _issue(f"d2-{i:03d}", external_ref=f"BD-027.{i+101:03d}", parent="ep-bd027", status="open", created_at="2026-12-02T08:00:00Z", closed_at=None)
        for i in range(330)
    ]
    orig_rows = [ep_m0, ep_fw78, *d1_orig, *d2_items]
    repar_rows = [ep_m0, ep_fw78, *d1_repar, *d2_items]
    ref_raw = subprocess.check_output(["git", "-C", str(root), "show", f"{ref_rev}:.beads/issues.jsonl"], timeout=30)

    cases: list[dict] = []
    with tempfile.TemporaryDirectory() as td:
        tmp = Path(td)
        f_orig = tmp / "orig.jsonl"
        f_repar = tmp / "repar.jsonl"
        f_ref = tmp / "c2fe160a.jsonl"
        f_orig.write_text("\n".join(json.dumps(r) for r in orig_rows) + "\n", encoding="utf-8")
        f_repar.write_text("\n".join(json.dumps(r) for r in repar_rows) + "\n", encoding="utf-8")
        f_ref.write_bytes(ref_raw)

        # 1. Full single run (2026-12-01..02) -> 2071/100 alarmed!
        st_full = tmp / "st_full.json"
        p_full = run_cli("--since", "2026-12-01", "--until", "2026-12-02", "--issues", str(f_orig), "--state", str(st_full), "--json")
        r_full = json.loads(p_full.stdout)
        al_full = r_full["m0_exit_alarm"]
        # Save versioned v2 state fixture from real CLI output!
        fixture_out.parent.mkdir(parents=True, exist_ok=True)
        fixture_out.write_text(st_full.read_text(encoding="utf-8"), encoding="utf-8")
        cases.append({
            "stage": "FW-79.19/full-single-run-20_71",
            "ok": p_full.returncode == 0 and al_full["alarmed"] and al_full["e_value_rational"] == "2071/100",
            "fixture_digest": es.vi.b3_file(f_orig),
            "prefix_interval": "2026-12-01..2026-12-02",
            "prior_digest": None,
            "result_digest": al_full["prefix_digest"],
            "first_affected_day": None,
            "command": "effort_split.py --since 2026-12-01 --until 2026-12-02 --issues orig.jsonl --state st_full.json --json",
            "expected": "exit=0, alarmed=True, e_value_rational=2071/100",
            "actual": f"exit={p_full.returncode}, alarmed={al_full['alarmed']}, e={al_full['e_value_rational']}, status={al_full['alarm_status']}",
            "first_diff": None,
            "exit_code": p_full.returncode,
        })

        # 2. Split verified continuation (day 1 then day 2) -> bit-identical digest & 2071/100!
        st_split = tmp / "st_split.json"
        p_s1 = run_cli("--since", "2026-12-01", "--until", "2026-12-01", "--issues", str(f_orig), "--state", str(st_split), "--json")
        st_d1_bytes = st_split.read_bytes()
        p_s2 = run_cli("--since", "2026-12-02", "--until", "2026-12-02", "--issues", str(f_orig), "--state", str(st_split), "--json")
        r_s2 = json.loads(p_s2.stdout)
        al_s2 = r_s2["m0_exit_alarm"]
        cases.append({
            "stage": "FW-79.19/split-verified-continuation",
            "ok": p_s1.returncode == 0 and p_s2.returncode == 0 and al_s2["history_verified"] and al_s2["prefix_digest"] == al_full["prefix_digest"] and al_s2["e_value_rational"] == "2071/100",
            "fixture_digest": es.vi.b3_file(f_orig),
            "prefix_interval": "2026-12-01..2026-12-02",
            "prior_digest": al_s2["prior_prefix_digest"],
            "result_digest": al_s2["prefix_digest"],
            "first_affected_day": al_s2["first_affected_day"],
            "command": "effort_split.py --since 2026-12-01..01 && --since 2026-12-02..02 --state st_split.json --json",
            "expected": f"history_verified=True, e=2071/100, digest={al_full['prefix_digest']}",
            "actual": f"history_verified={al_s2['history_verified']}, e={al_s2['e_value_rational']}, digest={al_s2['prefix_digest']}",
            "first_diff": None,
            "exit_code": p_s2.returncode,
        })

        # 3. Corrected (reparented day-1 children to FW-78): stale continuation suppressed, state untouched, full replay = 109/10!
        st_stale = tmp / "st_stale.json"
        st_stale.write_bytes(st_d1_bytes)
        p_stale = run_cli("--since", "2026-12-02", "--until", "2026-12-02", "--issues", str(f_repar), "--state", str(st_stale), "--json")
        r_stale = json.loads(p_stale.stdout)
        al_stale = r_stale["m0_exit_alarm"]
        p_repar_full = run_cli("--since", "2026-12-01", "--until", "2026-12-02", "--issues", str(f_repar), "--json")
        r_rf = json.loads(p_repar_full.stdout)
        cases.append({
            "stage": "FW-79.19/corrected-reparented-stale-suppressed-vs-10_9-replay",
            "ok": (
                p_stale.returncode == 0
                and al_stale["alarm_status"] == "unavailable_history_mismatch"
                and (not al_stale["alarmed"])
                and (not al_stale["alarm_available"])
                and al_stale["first_affected_day"] == "2026-12-01"
                and st_stale.read_bytes() == st_d1_bytes
                and r_rf["m0_exit_alarm"]["e_value_rational"] == "109/10"
                and (not r_rf["m0_exit_alarm"]["alarmed"])
            ),
            "fixture_digest": es.vi.b3_file(f_repar),
            "prefix_interval": "2026-12-01..2026-12-01",
            "prior_digest": al_stale["prior_prefix_digest"],
            "result_digest": al_stale["reconstructed_prefix_digest"],
            "first_affected_day": al_stale["first_affected_day"],
            "command": "effort_split.py --since 2026-12-02 --until 2026-12-02 --issues repar.jsonl --state st_stale.json --json",
            "expected": "status=unavailable_history_mismatch, first_affected_day=2026-12-01, alarmed=False, full_replay=109/10",
            "actual": f"status={al_stale['alarm_status']}, first_affected={al_stale['first_affected_day']}, alarmed={al_stale['alarmed']}, full_replay={r_rf['m0_exit_alarm']['e_value_rational']}",
            "first_diff": None,
            "exit_code": p_stale.returncode,
        })

        # 4. Legacy v1 state file (real docs/delivery/FW-79/alarm_state.json shape) -> unavailable_legacy_state, untouched!
        st_legacy = tmp / "st_legacy.json"
        leg_bytes = (root / "docs/delivery/FW-79/alarm_state.json").read_bytes()
        st_legacy.write_bytes(leg_bytes)
        p_leg = run_cli("--since", "2026-12-23", "--until", "2026-12-23", "--issues", str(f_ref), "--state", str(st_legacy), "--json")
        r_leg = json.loads(p_leg.stdout)
        al_leg = r_leg["m0_exit_alarm"]
        cases.append({
            "stage": "FW-79.19/legacy-v1-state-unavailable",
            "ok": p_leg.returncode == 0 and al_leg["alarm_status"] == "unavailable_legacy_state" and (not al_leg["alarm_available"]) and st_legacy.read_bytes() == leg_bytes,
            "fixture_digest": es.vi.b3_file(st_legacy),
            "prefix_interval": "2026-12-15..2026-12-22",
            "prior_digest": None,
            "result_digest": None,
            "first_affected_day": None,
            "command": "effort_split.py --since 2026-12-23 --until 2026-12-23 --issues c2fe160a.jsonl --state st_legacy.json --json",
            "expected": "status=unavailable_legacy_state, alarm_available=False, state_unchanged=True",
            "actual": f"status={al_leg['alarm_status']}, available={al_leg['alarm_available']}, unchanged={st_legacy.read_bytes() == leg_bytes}",
            "first_diff": None,
            "exit_code": p_leg.returncode,
        })

        # 5. Unauthorized bare reset string refused (exit 2) vs verified --reset-ruling-file accepted (exit 0)!
        st_rst = tmp / "st_reset.json"
        st_rst.write_bytes(st_full.read_bytes())
        p_unauth = run_cli("--since", "2026-12-03", "--until", "2026-12-03", "--issues", str(f_orig), "--state", str(st_rst), "--reset-decision", "ADR-FAKE", "--json")
        ruling_file = tmp / "ruling.json"
        ruling_file.write_text(
            json.dumps({"decision_id": "ADR-125-owner-reset", "authorized_by": "owner", "scope": "m0-exit-alarm-reset", "effective_day": "2026-12-03", "reason": "verified synthetic reset"}),
            encoding="utf-8",
        )
        p_auth = run_cli(
            "--since", "2026-12-03", "--until", "2026-12-03", "--issues", str(f_orig), "--state", str(st_rst),
            "--reset-decision", "ADR-125-owner-reset", "--reset-ruling-file", str(ruling_file), "--json",
        )
        r_auth = json.loads(p_auth.stdout)
        cases.append({
            "stage": "FW-79.19/reset-unauthorized-refused-and-verified-ruling-accepted",
            "ok": p_unauth.returncode == 2 and p_auth.returncode == 0 and r_auth["m0_exit_alarm"]["history_status"] == "reset" and (not r_auth["m0_exit_alarm"]["alarmed"]),
            "fixture_digest": es.vi.b3_file(ruling_file),
            "prefix_interval": "2026-12-03..2026-12-03",
            "prior_digest": None,
            "result_digest": r_auth["m0_exit_alarm"]["prefix_digest"],
            "first_affected_day": None,
            "command": "effort_split.py --reset-decision ... [--reset-ruling-file ruling.json] --json",
            "expected": "bare_reset_exit=2, verified_reset_exit=0, history_status=reset, alarmed=False",
            "actual": f"bare_reset_exit={p_unauth.returncode}, verified_reset_exit={p_auth.returncode}, history_status={r_auth['m0_exit_alarm']['history_status']}",
            "first_diff": None,
            "exit_code": p_auth.returncode,
        })

        # 6. Interrupted / truncated v2 state (missing daily_digests & truncated JSON) -> suppressed / refused!
        st_trunc = tmp / "st_trunc.json"
        trunc_obj = json.loads(st_d1_bytes.decode("utf-8"))
        trunc_obj["daily_digests"] = {}
        st_trunc.write_text(json.dumps(trunc_obj), encoding="utf-8")
        p_trunc = run_cli("--since", "2026-12-02", "--until", "2026-12-02", "--issues", str(f_orig), "--state", str(st_trunc), "--json")
        r_trunc = json.loads(p_trunc.stdout)
        st_cut_json = tmp / "st_cut_json.json"
        st_cut_json.write_text('{"schema": "fchem-fw79-19-alarm-state-v2", ', encoding="utf-8")
        p_cut = run_cli("--since", "2026-12-02", "--until", "2026-12-02", "--issues", str(f_orig), "--state", str(st_cut_json), "--json")
        cases.append({
            "stage": "FW-79.19/interrupted-truncated-state",
            "ok": p_trunc.returncode == 0 and r_trunc["m0_exit_alarm"]["alarm_status"] == "unavailable_truncated_state" and p_cut.returncode == 2,
            "fixture_digest": es.vi.b3_file(st_trunc),
            "prefix_interval": "2026-12-01..2026-12-01",
            "prior_digest": trunc_obj["prefix_digest"],
            "result_digest": None,
            "first_affected_day": r_trunc["m0_exit_alarm"]["first_affected_day"],
            "command": "effort_split.py --since 2026-12-02 --until 2026-12-02 --state st_trunc.json / st_cut_json.json",
            "expected": "missing_digests=unavailable_truncated_state, malformed_json_exit=2",
            "actual": f"missing_digests={r_trunc['m0_exit_alarm']['alarm_status']}, malformed_json_exit={p_cut.returncode}",
            "first_diff": None,
            "exit_code": p_trunc.returncode,
        })

        # 7. Reference export 16-22 December at c2fe160a -> unsupported (open > 33), counts intact!
        p_ref = run_cli("--days", "7", "--until", "2026-12-22", "--issues", str(f_ref), "--json")
        r_ref = json.loads(p_ref.stdout)
        al_ref = r_ref["m0_exit_alarm"]
        cases.append({
            "stage": "FW-79.19/reference-c2fe160a-16-22-dec-unsupported",
            "ok": p_ref.returncode == 0 and al_ref["alarm_status"] == "unsupported" and (not al_ref["alarmed"]) and r_ref["totals"]["arrivals"] == 526 and r_ref["totals"]["closures"] == 620,
            "fixture_digest": es.vi.b3_file(f_ref),
            "prefix_interval": "2026-12-16..2026-12-22",
            "prior_digest": None,
            "result_digest": al_ref["prefix_digest"],
            "first_affected_day": None,
            "command": "effort_split.py --days 7 --until 2026-12-22 --issues c2fe160a.jsonl --json",
            "expected": "status=unsupported, alarmed=False, arrivals=526, closures=620",
            "actual": f"status={al_ref['alarm_status']}, alarmed={al_ref['alarmed']}, arrivals={r_ref['totals']['arrivals']}, closures={r_ref['totals']['closures']}",
            "first_diff": None,
            "exit_code": p_ref.returncode,
        })

    ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    rev = es.current_git_rev()
    elapsed = max(1, round(1000 * (time.monotonic() - t0)))
    script_b3 = es.vi.b3_file(script)
    test_b3 = es.vi.b3_file(Path(__file__).resolve())
    policy_b3 = es._b3_inproc(es._canonical_json_bytes(es.build_alarm_policy("m0-exit")))
    log_out.parent.mkdir(parents=True, exist_ok=True)
    lines = []
    for c in cases:
        rec = {
            "ts": ts,
            "run": f"fw79-19-history-reconcile-{rev[:12]}",
            "bead": "BD-001",
            "fw_bead": "FW-79.19",
            "journey": None,
            "stage": c["stage"],
            "crate": None,
            "git_rev": rev,
            "inputs": {
                "effort_split": script_b3,
                "test_effort_split": test_b3,
                "fixture": c["fixture_digest"],
                "policy_digest": policy_b3,
            },
            "outcome": "PASS" if c["ok"] else "FAIL",
            "refusal": None,
            "colour": None,
            "grants": [],
            "policy": None,
            "budget": {"wall_s": 60, "rss_mib": 256, "cores": 1},
            "elapsed_ms": elapsed,
            "prefix_interval": c["prefix_interval"],
            "alarm_policy": es.build_alarm_policy("m0-exit"),
            "prior_prefix_digest": c["prior_digest"],
            "result_prefix_digest": c["result_digest"],
            "first_affected_day": c["first_affected_day"],
            "command": c["command"],
            "expected": c["expected"],
            "actual": c["actual"],
            "first_diff": c["first_diff"],
            "exit_code": c["exit_code"],
            "skipped_cases": [],
        }
        lines.append(json.dumps(rec, sort_keys=True))
    log_out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return es.vi.b3_file(log_out)


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "--emit-fw79-19":
        dig = emit_fw79_19_evidence(Path(sys.argv[2]), Path(sys.argv[3]))
        print(f"wrote {sys.argv[2]} ({dig}) and {sys.argv[3]}")
        sys.exit(0)
    unittest.main(verbosity=2)
