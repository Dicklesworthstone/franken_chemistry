"""Three-bath decision with independent synthetic splits, timing devices and confirmation."""

import sys
import unittest
from copy import deepcopy
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_selection as s
import test_route_comparison as devices
import test_route_decision as split
import test_route_pitch as timing

LEVELS = ((2, 3, 4), (4, 2, 3), (3, 4, 2))


def request(mode="clear"):
    packet = s.split.endpoint.support.illustration()
    screens = {}
    for b, values in zip(s.BATHS, LEVELS, strict=True):
        phase = "3:2" if mode == "crystal" and b == s.BATHS[0] else "below_detection"
        screens[b] = split.case(packet, phase, bath=b, watts=dict(zip(s.VERTICES, values, strict=True)))
    perf = devices.design(mode)
    perf["dead_g"]["robust"] = "30"
    for block in perf["design"]["pilot"]:
        for arms in block["values"].values():
            arms["robust"] = arms["issued"].copy()
    return {
        "screens": screens,
        "timing": {"nonce": timing.NONCE, "training": timing.panel("train")},
        "performance": perf,
    }


def release(req, f, mode="clear"):
    records = {}
    for b, (m, t, _) in zip(s.BATHS, LEVELS, strict=True):
        energy = F(120 * ((m - 1) * 1588 + (t - 1) * 11358), 100 * 12946)
        records[b] = split.held(req["screens"][b], f["splits"][b], str(energy))
    return {
        "splits": records,
        "timing": timing.panel("held"),
        "performance": devices.panel(f["performance"], mode),
    }


class TestSelection(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.req = request()
        cls.lock = s.freeze(cls.req)

    def run_case(self, mode):
        return s.decide(self.req, self.lock["commitment"], release(self.req, self.lock, mode))

    def test_ranking_and_accounting(self):
        out = self.run_case("clear")
        self.assertEqual(out["decision"], "research-candidate")
        self.assertEqual(out["pitch"], "half")
        self.assertEqual(out["equilibrium"]["optimal_vertices"], [["1/3"] * 3])
        self.assertEqual(out["equilibrium"]["grid"]["first"], [4315, 4315, 4316])
        self.assertEqual(out["equilibrium"]["grid"]["maximizers"], 3)
        self.assertEqual(out["timing"]["compatible"], ["diffusion"])
        self.assertEqual(len(out["candidates"]), 9)
        self.assertEqual(len(out["performance"]["comparisons"]), 27)
        self.assertEqual(out["performance"]["observed"], 81)
        self.assertEqual(out["terminal_mismatches"], [])
        self.assertEqual(out["candidates"]["robust"]["baths"]["281.15"]["q60_device_J_g"][0], ["1/13"] * 2)
        self.assertIsNone(out["candidates"]["dry_binary"]["equilibrium_J_active_g"])
        self.assertFalse(out["admitted"])
        self.assertEqual(out["grants"], [])

    def test_dominance_and_unresolved(self):
        for mode, status in (
            ("fast_robust", "no-build"),
            ("solid", "no-build"),
            ("tie", "no-build"),
            ("late", "unresolved"),
            ("slow", "no-build"),
            ("censored", "unresolved"),
        ):
            with self.subTest(mode=mode):
                out = self.run_case(mode)
                self.assertEqual(out["decision"], status)
                self.assertTrue(out["stop"]["fix"])
                if mode == "fast_robust":
                    self.assertEqual(out["performance"]["limiting"]["281.15"]["controls"], ["robust"])
                if mode == "solid":
                    self.assertTrue(out["performance"]["gain_clear"])

    def test_early_stop_and_changed_selection(self):
        self.assertEqual(s.freeze(request("crystal"))["decision"], "no-build")
        self.assertEqual(s.freeze(request("no_load"))["stop"]["fix"], s.panel.power.LOAD)
        req = deepcopy(self.req)
        req["performance"]["pitch"] = "coarse"
        with self.assertRaises(s.DomainError):
            s.decide(req, self.lock["commitment"], {})
        req = deepcopy(self.req)
        req["performance"]["design"]["reserve"][0]["lot"] = "illustrative"
        with self.assertRaises(s.DomainError):
            s.freeze(req)
        req = deepcopy(self.req)
        req["timing"]["training"].update(timing.panel("held"))
        with self.assertRaises(s.DomainError):
            s.freeze(req)

    def test_control_transfer_is_independent_of_residual(self):
        r = release(self.req, self.lock)
        for record in r["performance"].values():
            if record["assignment"]["arm"] in (*s.VERTICES, "candidate", "issued", "robust"):
                tail = record["trace"]["samples_s_W_W"][5]
                self.assertEqual(tail[0], "90")
                tail[1] = str(F(tail[1]) + 1)
        outcome = s.decide(self.req, self.lock["commitment"], r)
        self.assertTrue(outcome["performance"]["all_clear"])
        self.assertEqual(len(outcome["terminal_mismatches"]), 54)
        self.assertEqual(outcome["decision"], "unresolved")


if __name__ == "__main__":
    unittest.main()
