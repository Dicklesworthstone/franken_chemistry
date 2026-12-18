"""Cross-check inference boundaries and the finite-time thermal ceiling."""

import json
import subprocess
import sys
import unittest
from math import exp, pi, sqrt
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_audit as a


class Audit(unittest.TestCase):
    def test_exact_sign_change(self):
        sign = a.crossover(0.0)
        for bound, d in zip(sign["crossover_mm"], (9e-9, 1.1e-8), strict=True):
            self.assertAlmostEqual(bound, 2000 * pi * sqrt(d / 0.018), places=11)
        effective = a.crossover(0.1)
        self.assertLess(effective["crossover_mm"][0], 4)
        self.assertGreater(effective["crossover_mm"][1], 4)
        self.assertIsNone(a.crossover(0.1, wall=1.0)["crossover_mm"])
        self.assertIsNone(a.crossover(0.1, plateau=60.0)["crossover_mm"])
        for invalid in (None, True, -1, float("inf")):
            with self.assertRaises(a.DomainError):
                a.crossover(invalid)

    def test_independent_rate_root(self):
        for mass in (114.0, 130.0, 160.0):
            r = a.crossover(0.1, mass=mass)
            k = r["rate_per_s"][0]
            # Explicit exponential convolution for a separate pair of rates.
            b = 1 / 19.25
            q = 120 * (1 - (b * exp(-55 * k) - k * exp(-55 * b)) / (b - k))
            self.assertAlmostEqual(q, r["required_J"], places=9)
        self.assertGreater(
            a.crossover(0.1, mass=114.0)["crossover_mm"][0], a.crossover(0.1, mass=160.0)["crossover_mm"][0]
        )

    def test_reject_changed_sources(self):
        # No private bytes and no expensive subprocess needed to exercise the end-of-run check.
        with (
            patch.object(sys, "argv", ["route_audit.py"]),
            patch.object(a, "sources", side_effect=[{"file": "before"}, {"file": "after"}]),
            patch.object(
                a,
                "subprocess_report",
                return_value=({"cases": {}, "diagnostics": {"rejections": []}, "exposed_reports": {}}, "digest"),
            ),
            patch.object(a, "early", return_value={"receipt": {"thresholds": {"margin_J_g": "1/10"}}}),
            patch.object(a, "models", return_value={}),
            self.assertRaisesRegex(a.DomainError, "sources changed"),
        ):
            a.run()

    def test_order_receipt_rejects_missing_and_substituted_panels(self):
        pin = "a" * 64
        data = {
            "forecast_sha256": pin,
            "original_pass": False,
            "full": 158,
            "floor_only": 32,
            "by_dx": {"0.001": [], "0.01": []},
        }
        with self.assertRaisesRegex(a.DomainError, "incomplete crystal"):
            a.order_summary(data, pin)
        with self.assertRaisesRegex(a.DomainError, "changed order"):
            a.order_summary(data, "b" * 64)

    def test_strict_report_parser_and_full_order_lock(self):
        for invalid in (b"{}{}", b'{"x":1,"x":1}', b'{"x":NaN}', b'{"x":1e400}', b"[]"):
            with self.assertRaisesRegex(a.DomainError, "invalid replay"):
                a.read_object(invalid)
        report = a.report(
            chains=[[0, 1]],
            rows=2,
            minimum_misses=1,
            code_sha256={name: a.sha256((a.HERE / name).read_bytes()).hexdigest() for name in a.ORDER_SOURCES},
        )
        raw = json.dumps(report).encode()

        def pin(value):
            return patch.dict(a.suite.REPORT_HASHES, {"clearing-order": a.sha256(value).hexdigest()})

        with pin(raw):
            self.assertEqual(a.verify_order(raw), report)
            with self.assertRaisesRegex(a.DomainError, "changed clearing order"):
                a.verify_order(json.dumps(dict(report, chains=[[1, 0]])).encode())
        for mapping in ({}, {"../unexpected": "a" * 64}):
            altered = json.dumps(dict(report, code_sha256=mapping)).encode()
            with pin(altered), self.assertRaisesRegex(a.DomainError, "changed order implementation"):
                a.verify_order(altered)

    def test_all_private_reports_bind_details_and_require_success(self):
        valid = json.dumps(a.report(count=190, weight="1/2")).encode()
        for filename, name in a.ARCHIVE_REPORTS.items():
            self.assertEqual(a.suite.REPLAYS[name], a.HERE / filename)
            with self.subTest(name=name), patch.dict(a.suite.REPORT_HASHES, {name: a.sha256(valid).hexdigest()}):
                for rc, payload in [(0, valid.replace(b"1/2", b"1/3")), (1, valid)]:
                    proc = subprocess.CompletedProcess([], rc, payload, b"")
                    with patch.object(a.subprocess, "run", return_value=proc), self.assertRaises(a.DomainError):
                        a.subprocess_report(filename)

    def test_split_constraints_extend_the_same_liquid_comparisons(self):
        def receipt():
            return {
                "by_dx": {
                    dx: {
                        key: {"sha256": "b" * 64, "inequalities": 15} for key in ("core", "without_5", "complete")
                    }
                    for dx in ("0.001", "0.01")
                }
            }

        a.verify_split_inputs(receipt(), receipt())
        for dx in ("0.001", "0.01"):
            for key in ("core", "without_5", "complete"):
                forged = receipt()
                forged["by_dx"][dx][key]["sha256"] = "e" * 64
                with self.assertRaises(a.DomainError):
                    a.verify_split_inputs(receipt(), forged)
        with self.assertRaises(a.DomainError):
            a.verify_split_inputs(receipt(), {"by_dx": {}})

    def test_heat_subset_and_stability_comparisons_are_preserved(self):
        core = {"sha256": "a" * 64, "inequalities": 2290}
        dxs = ("0.001", "0.01")
        paired = {"by_dx": {dx: {"core": core} for dx in dxs}}
        split = {"by_dx": {dx: {"complete": {"simultaneous": {"radius_J_mol": "2"}}} for dx in dxs}}
        heat = {
            "by_dx": {dx: dict(core, panels=dict.fromkeys(range(15))) for dx in dxs},
            "complete_with_grid": {dx: {"radius_J_mol": "5/2"} for dx in dxs},
        }
        a.verify_heat_inputs(paired, split, heat)
        for alteration in ({"sha256": "b" * 64}, {"inequalities": 2000}, {"panels": {}}):
            with patch.dict(heat["by_dx"]["0.01"], alteration), self.assertRaises(a.DomainError):
                a.verify_heat_inputs(paired, split, heat)
        heat["complete_with_grid"]["0.001"]["radius_J_mol"] = "3/2"
        with self.assertRaises(a.DomainError):
            a.verify_heat_inputs(paired, split, heat)

    def test_no_propagated_claim(self):
        out = a.models(0.1)
        self.assertEqual(out["isolated_minus_issued_J_active_g"]["null"], ["0", "0"])
        self.assertEqual(sum(x["attempted"] for x in out["17"]["histories"].values()), 576)
        self.assertEqual(len({x["forecast"] for x in out["19"]["cases"].values()}), 1)
        self.assertEqual(len(a.dispositions()), 4)
        for row in a.dispositions().values():
            self.assertEqual(row["independent_units"], 0)
            self.assertEqual(row["status"], "unranked")
            self.assertTrue(row["stop"]["fix"])


if __name__ == "__main__":
    unittest.main()
