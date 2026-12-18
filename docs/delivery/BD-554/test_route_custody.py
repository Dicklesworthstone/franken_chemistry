"""Synthetic study groups only. No specimen files, study bytes or real release."""

import json
import subprocess
import sys
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_custody as r


def roster():
    return [r.group("A"), r.group("B")]


def start(spent=None):
    return r.Custody(roster(), set() if spent is None else spent)


def locked(spent=None):
    study = start(spent)
    study.open_grid("holder", study.pregrid(), r.synthetic_grid())
    study.lock()
    return study


class TestCustody(unittest.TestCase):
    def refusal(self, code, fn, *args):
        with self.assertRaises(r.DomainError) as error:
            fn(*args)
        detail = error.exception.detail
        self.assertEqual(detail["refusal"], code)
        self.assertTrue(detail["fix"])
        self.assertEqual(
            (detail["colour"], detail["admitted"], detail["grants"]),
            ("Estimated", False, []),
        )

    def test_reused_publication_family_lot_preparation_unit_and_aliases(self):
        for field in r.group("A"):
            rows = roster()
            rows[0][field] = rows[1][field]
            with self.subTest(field=field):
                self.refusal(r.REUSE, r.Custody, rows, set())
        for name in ("pilot", "pitch-28"):
            rows = roster()
            rows[0]["lot"] = r.group(name)["lot"]
            self.refusal(r.REUSE, r.Custody, rows, set())
        for field in ("row_alias", "device_alias"):
            a, b = roster()
            a[field], b[field] = b[field], a[field]
            self.refusal(r.EXPOSED, r.Custody, [a, b], set())

    def test_archived_studies_and_locks_cannot_reenter(self):
        history = r.exposures()
        blocked = [
            r.first.SOURCE,
            r.second.SOURCE,
            r.first.FORECAST,
            r.second.MINIMA,
            r.second.CURVES,
            "https://doi.org/" + r.first.DOI.upper(),
            r.second.DOI,
            "thermal-memory/primary",
            history["thermal_sources"]["transfer"]["pressure"],
            *history["notebook"].values(),
        ]
        for old in blocked:
            rows = roster()
            rows[0]["source_sha256"] = old
            self.refusal(r.EXPOSED, r.eligible, rows, history, set())
        with patch.object(r.second, "MINIMA", "0" * 64):
            self.refusal(r.CHANGE, r.exposures)

    def test_damaged_exposure_inventory_is_a_typed_refusal(self):
        for damaged in (b'{', b'{}', b'{"prediction":"a","prediction":"b"}'):
            with patch.object(Path, "read_bytes", return_value=damaged):
                self.refusal(r.CHANGE, r.exposures)
        with patch.object(Path, "read_text", side_effect=OSError):
            self.refusal(r.CHANGE, r.exposures)

    def test_intake_is_rechecked_before_lock(self):
        study = start()
        study.roster[0]["preparation"] = study.roster[1]["preparation"]
        self.refusal(r.REUSE, study.pregrid)
        study = start()
        study.history["prior_units"] = []
        self.refusal(r.CHANGE, study.pregrid)
        rows = roster()
        rows[0]["phase_hint"] = "A"
        self.refusal(r.LEAK, r.Custody, rows, set())

    def test_no_grid_before_minima_and_no_outcomes_before_all_forecasts(self):
        s = start()
        self.refusal(r.ORDER, s.open_grid, "holder", "", r.synthetic_grid())
        self.refusal(r.ORDER, s.lock)
        pre = s.pregrid()
        self.assertEqual(len(s.plan["minima"]), 2)
        self.refusal(r.ORDER, s.open_grid, "predictor", pre, r.synthetic_grid())
        for wrong in ("0" * 64, "é" * 64, None, pre.encode()):
            self.refusal(r.CHANGE, s.open_grid, "holder", wrong, r.synthetic_grid())
        s.open_grid("holder", pre, r.synthetic_grid())
        self.refusal(r.ORDER, s.release, "holder", pre, {})
        self.refusal(r.ORDER, s.pregrid)
        self.refusal(r.ORDER, s.lock)
        self.refusal(r.REUSE, start, s.spent)
        s = locked()
        self.refusal(r.ORDER, s.manifest)
        self.refusal(r.ORDER, s.release, "predictor", s.blind, {})
        self.refusal(r.REUSE, start, s.spent)
        s = locked()
        self.refusal(r.CHANGE, s.release, "holder", pre, {})
        self.refusal(r.REUSE, start, s.spent)

    def test_redacted_order_independent_forecasts_and_distinct_commits(self):
        base = locked()
        with patch.object(r, "synthetic_outcomes", side_effect=AssertionError):
            study = r.Custody(roster()[::-1], set())
            study.open_grid("holder", study.pregrid(), r.synthetic_grid()[::-1])
            study.lock()
            self.assertEqual(study.blind, base.blind)
            self.assertEqual(r.encode(study.panel), r.encode(base.panel))
            with patch.object(r, "OUTCOMES", r.digest({"redacted": True})):
                changed = locked()
                self.assertNotEqual(changed.pre, base.pre)
                self.assertNotEqual(changed.blind, base.blind)
                self.assertEqual(r.encode(changed.panel), r.encode(base.panel))
        with (
            patch.object(r, "synthetic_grid", side_effect=AssertionError),
            patch.object(sys, "argv", ["", "--pre-grid"]),
        ):
            self.assertEqual(r.main()["pre_grid_sha256"], base.pre)

    def test_leaks_repeated_coordinates_and_substitution(self):
        for key in ("phase", "branch", "order", "minimum", "answer_range", "abstract"):
            grid = r.synthetic_grid()
            grid[0][key] = "concealed"
            s = start()
            self.refusal(r.LEAK, s.open_grid, "holder", s.pregrid(), grid)
        for x, code in ((50, r.REUSE), (15, r.CHANGE), (True, r.LEAK), (None, r.LEAK)):
            grid = r.synthetic_grid()
            grid[0]["x_A_mol_pct"] = x
            s = start()
            self.refusal(code, s.open_grid, "holder", s.pregrid(), grid)

    def test_changed_private_pins_and_thresholds(self):
        for name in ("GRID", "OUTCOMES"):
            s = start()
            lock = s.pregrid()
            with patch.object(r, name, "f" * 64):
                self.refusal(r.CHANGE, s.open_grid, "holder", lock, r.synthetic_grid())
        for edit in ("margin", "minima", "code", "subset", "panel"):
            s = locked()
            if edit == "margin":
                s.plan["margin"]["liquidus_K"] = 50
            elif edit == "minima":
                s.plan["minima"][0]["ideal"]["K"] = 280
            elif edit == "code":
                s.plan["prediction_code_sha256"] = "0" * 64
            elif edit == "subset":
                s.panel[0]["x1"]["high_disagreement"] = True
            else:
                s.panel[0]["x2"]["phase"]["majority"] = "A"
            self.refusal(r.CHANGE, s.release, "holder", s.blind, r.synthetic_outcomes())

    def test_live_method_and_exposure_drift(self):
        def swapped(protocol, coordinates):
            return []

        s = start()
        s.open_grid("holder", s.pregrid(), r.synthetic_grid())
        with patch.object(r, "forecast", swapped):
            self.refusal(r.CHANGE, s.lock)
        s.lock()
        updated = r.exposures()
        updated["notebook"]["additional"] = "f" * 64
        with patch.object(r, "exposures", return_value=updated):
            self.refusal(r.CHANGE, s.release, "holder", s.blind, r.synthetic_outcomes())
        self.refusal(r.REUSE, start, s.spent)
        s = locked()
        s.release("holder", s.blind, r.synthetic_outcomes())
        with patch.object(r, "score", swapped):
            self.refusal(r.CHANGE, s.manifest)

    def test_mutable_roster_cannot_redirect_exposure(self):
        s = locked()
        s.roster[0]["lot"] = "other"
        self.refusal(r.CHANGE, s.release, "holder", s.blind, r.synthetic_outcomes())
        self.assertEqual(s.spent, {v for row in roster() for v in row.values()})
        for invalid in (None, {}, "AB"):
            self.refusal(r.LEAK, r.Custody, invalid, set())

    def test_concurrent_release_and_score_once(self):
        s = locked()

        def attempt(op):
            try:
                op()
            except r.DomainError as err:
                self.assertEqual(err.detail["refusal"], r.ORDER)
                return False
            return True

        with ThreadPoolExecutor(max_workers=2) as pool:
            def submit():
                s.release("holder", s.blind, r.synthetic_outcomes())

            self.assertEqual(sum(pool.map(attempt, [submit, submit])), 1)
            self.assertEqual(sum(pool.map(attempt, [s.manifest, s.manifest])), 1)

    def test_spent_across_sessions_and_device_renaming(self):
        spent = set()
        intake, other, early = start(spent), locked(spent), locked(spent)
        early.release("holder", early.blind, r.synthetic_outcomes())
        self.refusal(r.REUSE, intake.pregrid)
        self.refusal(
            r.REUSE, other.release, "holder", other.blind, r.synthetic_outcomes()
        )
        renamed = roster()
        renamed[0].update(row_alias="new-row", device_alias="new-device")
        self.refusal(r.REUSE, r.Custody, renamed, spent)
        self.refusal(
            r.ORDER, early.release, "holder", early.blind, r.synthetic_outcomes()
        )
        early.manifest()
        self.refusal(r.ORDER, early.manifest)

    def test_wrong_or_partial_reveal_consumes_cohort(self):
        s = locked()
        wrong = r.synthetic_outcomes()
        wrong["synthetic-unit-A"]["x3"] = {}
        self.refusal(r.CHANGE, s.release, "holder", s.blind, wrong)
        self.refusal(r.ORDER, s.manifest)
        self.refusal(r.REUSE, start, s.spent)
        s = locked()
        s.release("holder", s.blind, r.synthetic_outcomes())
        s.answers["synthetic-unit-A"]["x2"]["phase"] = "B"
        self.refusal(r.CHANGE, s.manifest)

    def test_true_tie_never_awards_a_phase_win_by_label_order(self):
        plan = r.design()
        pred = r.predict([[300, 10000], [300, 10000]], 50, plan)
        self.assertEqual(pred["phase"], dict.fromkeys(("majority", "ideal", "regular")))
        actual = [{"x1": {"phase": "B", "liquidus_K": 256}}]
        result = r.score([{"x1": pred}], actual, plan["margin"])
        for group in result["full"][0]["phase"].values():
            self.assertEqual((group["attempted"], group["scored"]), (1, 0))
            self.assertEqual(group["unavailable"], {"x1": "abstained"})

    def test_strata_and_denominators(self):
        s = locked()
        s.release("holder", s.blind, r.synthetic_outcomes())
        result = s.manifest()
        self.assertEqual(result["forecasts"][0]["x2"]["phase"]["majority"], "B")
        a, b = result["grouped"]["full"]
        for method in ("regular", "linear", "ideal"):
            count = a["liquidus_K"][method]
            self.assertEqual((count["attempted"], count["scored"]), (3, 2))
            self.assertEqual(count["unavailable"], {"x3": "censored"})
        self.assertEqual(a["liquidus_K"]["linear"]["loss_sum"], 16)
        self.assertEqual(b["phase"]["majority"]["unavailable"], {"x3": "failed"})
        self.assertEqual(b["q60_J_g"]["pooled"]["scored"], 0)
        self.assertEqual(b["qeq_J_g"]["pooled"]["misses"], ["heat"])
        a, b = result["grouped"]["high_disagreement"]
        self.assertEqual([g["phase"]["ideal"]["attempted"] for g in (a, b)], [1, 2])
        self.assertEqual(b["phase"]["majority"]["misses"], ["x2"])
        self.assertEqual(b["phase"]["ideal"]["misses"], [])

    def test_cli_round_trip_redaction_tamper_and_no_custody(self):
        def run(*args, data=b"", code=0):
            p = subprocess.run(
                [sys.executable, "-IB", "-Werror", r.__file__, *args],
                input=data,
                capture_output=True,
                timeout=15,
                check=False,
            )
            self.assertEqual((p.returncode, p.stderr), (code, b""), p.stdout[:300])
            return json.loads(p.stdout)

        public, private = run(), run("--private")
        self.assertEqual(
            set(public),
            {
                "colour",
                "grants",
                "admitted",
                "scope",
                "pre_grid_sha256",
                "response_blind_sha256",
                "real_scoring",
            },
        )
        self.assertEqual(
            public["pre_grid_sha256"], run("--pre-grid")["pre_grid_sha256"]
        )
        self.assertEqual(public, run("--verify", data=r.encode(private)))
        self.assertNotIn(r.OUTCOMES, str(public))
        for key in ("pre_grid_sha256", "response_blind_sha256"):
            self.assertEqual(public[key], private[key])
        private["protocol"]["spread_K"] = 999
        self.assertEqual(
            run("--verify", data=r.encode(private), code=2)["refusal"], r.CHANGE
        )
        real = run("--real", code=2)
        self.assertEqual(real["refusal"], r.NO_HOLDER)
        self.assertEqual(real["real_scoring"], "pending")
        self.assertTrue(real["fix"])


if __name__ == "__main__":
    unittest.main()
