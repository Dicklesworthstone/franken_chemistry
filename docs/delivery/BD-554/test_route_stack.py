"""A synthetic fixed-mass stack panel. The reserved pitch never has a response here."""

import json
import subprocess
import sys
import unittest
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_stack as s
from test_route_trace import pulse

NONCE = "synthetic-geometry-only"


def example(bath="281.15", case="early"):
    lock = s.schedule(bath, NONCE)
    records = {}
    for uid, row in lock["private"].items():
        arm = row["arm"]
        code = lock["arms"][arm]["design_sha256"]
        # Independent triangular device and matched blank pulses at 30 and 90 s. Energies in J.
        first = 90 if arm in s.STACKS and case != "tie" else 60
        total = 120
        blank = 60
        if arm in (s.BLANK, "premixed"):
            first = total = 0
        elif arm in s.STACKS:
            if case == "artifact":
                first = total = 0
                blank = 240
            elif case == "reversal":
                total = 100
        data = dict(pulse(dead=30), device=uid, blank=row["blank"], hardware=code, blank_hardware=code)
        data["samples_s_W_W"] = []
        for sec in (-10, -5, 0, 30, 60, 90, 120, 130):
            energy = first if sec == 30 else total - first if sec == 90 else 0
            ref = blank if sec in (30, 90) else 0
            data["samples_s_W_W"].append([str(sec), str(F(energy + ref, 30)), str(F(ref, 30))])
        records[uid] = {
            "design_sha256": code,
            "terminal_state": "common_liquid",
            "history": "bath_equilibrated",
            "lot": "synthetic-common",
            "front": "wetted_unblocked_no_advection",
            "trace": data,
        }
    return {"bath": bath, "nonce": NONCE, "commitment": lock["commitment"], "records": records}


def run(args, *flags):
    out = subprocess.run(
        [sys.executable, "-IB", "-Werror", s.__file__, *flags],
        capture_output=True,
        input=json.dumps(args).encode(),
        check=False,
        timeout=20,
    )
    if out.returncode or out.stderr:
        raise AssertionError((out.stdout[:200], out.stderr[:200]))
    return json.loads(out.stdout)


class TestStack(unittest.TestCase):
    def test_geometry_mass_and_holdout(self):
        lock = s.schedule("281.15", NONCE)
        self.assertEqual(len(lock["arms"]), 10)
        self.assertEqual(len(lock["masked"]), 9)
        self.assertEqual(len({r["design_sha256"] for r in lock["arms"].values()}), 10)
        self.assertNotIn("quarter", [v["arm"] for v in lock["private"].values()])
        for arm, row in lock["arms"].items():
            self.assertEqual(sum(map(F, row["dose_MTC_inert_g"])), 100)
            if arm in s.STACKS:
                r = row["layout"]
                pitch = F(r["pitch_mm"])
                self.assertEqual(pitch * r["repeats"], 160)
                self.assertEqual(F(r["wall_g"]) + F(r["ballast_g"]), 16)
                self.assertEqual(
                    F(r["diffusion_time_ratio"]), {"coarse": 1, "half": F(1, 4), "quarter": F(1, 16)}[arm]
                )
                filled = sum(map(F, r["lane_MCTC_mm"])) * r["repeats"]  # 200 x 5 mm² = 10 cm²
                self.assertEqual(filled + F(r["wall_g"]) + F(r["headspace_cm3"]), 160)
                self.assertEqual(F(r["channel_capacity_cm3"]) - F("0.5"), F("12.946") / F("0.8"))
                self.assertEqual(row["carrier"]["carrier_fraction"]["isolated"], "1")
        for kwargs in ({"gauge": F("0.06")}, {"particle": F("0.2")}, {"void": F("0.4")}):
            with self.assertRaises(s.DomainError):
                s.layout(s.heat.inventory.inventory(), 2, **kwargs)

    def test_mask_and_protocol(self):
        req = {"bath": "285.15", "nonce": NONCE}
        lock = run(req)
        sheet = run(req, "--masked")
        self.assertEqual(sheet["masked"], lock["masked"])
        self.assertEqual(sheet["commitment"], lock["commitment"])
        for text in (*s.STACKS, "premixed", NONCE, "private"):
            self.assertNotIn(text, json.dumps(sheet))
        self.assertIsNone(lock["policy"]["minimum_gain_J_device_g"])

    def test_baths_and_reversal(self):
        for bath in s.power.BATHS:
            for case in ("early", "tie", "reversal", "artifact"):
                result = run(example(bath, case))
                self.assertFalse(result["admitted"])
                self.assertTrue(result["physical_use"]["fix"])
                self.assertEqual(result["D_60_J_active_g"], ["0"] * 2)
                for arm, r in result["comparisons"].items():
                    self.assertEqual(r["positive_early_contrast"], case == "early")
                    if case == "early":
                        self.assertEqual(r["gain_J_device_g"], ["3/13"] * 2)
                        self.assertEqual(r["gain_J_active_g"], ["3/10"] * 2)
                    if case == "reversal":
                        self.assertEqual(r["terminal_minus_isolated_J_active_g"], ["-1/5"] * 2)
                        self.assertFalse(r["terminal_compatible"])
                    if case == "artifact":
                        w = result["results"][arm]["windows"]["60"]
                        self.assertEqual(w["device_J"], ["240"] * 2)
                        self.assertEqual(w["corrected_heat_J"], ["0"] * 2)

    def test_mismatched_hardware_work_and_front(self):
        args = example()
        row = next(iter(args["records"].values()))
        for k, v in (
            ("active_g", ["99"] * 2),
            ("dead_g", ["31"] * 2),
            ("hardware", "other"),
            ("origin", "observed"),
        ):
            prior = row["trace"][k]
            row["trace"][k] = v
            with self.assertRaises(s.DomainError):
                s.replay(**args)
            row["trace"][k] = prior
        row["trace"]["budgets"]["60"]["work_in_J"] = ["1"] * 2
        with self.assertRaises(s.DomainError):
            s.replay(**args)
        row["trace"]["budgets"]["60"]["work_in_J"] = ["0"] * 2
        for bad in ("advection", "dry", "clogged"):
            row["front"] = bad
            with self.assertRaises(s.DomainError):
                s.replay(**args)
        args["records"].popitem()
        with self.assertRaisesRegex(s.DomainError, "missing"):
            s.replay(**args)

    def test_resolution_on_terminal_and_actuation_controls(self):
        lock = s.schedule("281.15", NONCE)
        for arm, window in (("coarse", "terminal"), ("issued", "terminal"), (s.BLANK, "60"), (s.BLANK, "terminal")):
            args = example()
            uid = next(k for k, v in lock["private"].items() if v["arm"] == arm)
            budget = args["records"][uid]["trace"]["budgets"][window]
            budget["wall_storage_J"] = ["-10000", "10000"]
            out = s.replay(**args)
            with self.subTest(arm=arm, window=window):
                self.assertFalse(out["comparisons"]["coarse"]["positive_early_contrast"])
                self.assertEqual(out["comparisons"]["half"]["positive_early_contrast"], arm == "coarse")
                self.assertEqual(out["blank_compatible"], arm != s.BLANK)
        self.assertTrue(s.closure((F("-0.025"), F("0.025"))))
        self.assertFalse(s.closure((F("-0.025"), F("0.02501"))))

    def test_uncertainty_and_phase_veto(self):
        args = example()
        lock = s.schedule(args["bath"], NONCE)
        uid = next(k for k, v in lock["private"].items() if v["arm"] == "coarse")
        row = args["records"][uid]
        row["terminal_state"] = "solid"
        compared = s.replay(**args)["comparisons"]
        self.assertFalse(compared["coarse"]["positive_early_contrast"])
        self.assertTrue(compared["half"]["positive_early_contrast"])
        row["terminal_state"] = "common_liquid"
        row["trace"]["activation_s"] = ["0", "10"]
        result = s.replay(**args)
        self.assertNotEqual(*result["comparisons"]["coarse"]["gain_J_device_g"])
        row["trace"]["budgets"]["60"]["wall_storage_J"] = ["0", "31"]
        self.assertFalse(s.replay(**args)["comparisons"]["coarse"]["positive_early_contrast"])


if __name__ == "__main__":
    unittest.main()
