"""Three-bath decision with independent synthetic splits, timing devices and confirmation."""

import sys
import unittest
from copy import deepcopy
from fractions import Fraction as F
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_selection as s
import route_transport as transport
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
        history = s.split.history
        with patch.object(history, "analyze", wraps=history.analyze) as analyze:
            out = self.run_case("clear")
            self.assertEqual([call.args[0]["private"]["bath_K"] for call in analyze.call_args_list], list(s.BATHS))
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

    def test_one_holder_for_all_panels(self):
        holder = s.panel.Openings()
        answers = release(self.req, self.lock)
        args = self.req, self.lock["commitment"], answers
        first = s.decide(*args, openings=holder)
        self.assertEqual(first, s.decide(*args, openings=holder))
        with self.assertRaisesRegex(s.DomainError, "reused"):
            s.decide(*args[:2], release(self.req, self.lock, "tie"), openings=holder)
        with self.assertRaisesRegex(s.DomainError, "exposed"):
            transport.Rehearsal(holder).lock(**self.req["timing"])

    def test_training_envelope_cannot_return_holdout(self):
        for phase in ("freeze", "decide", "extra", "wrapped", "blank"):
            holder = s.panel.Openings()
            req = deepcopy(self.req)
            held = timing.panel("held")
            if phase == "extra":
                req["timing"]["release"] = held
            elif phase == "wrapped":
                req = {"misdirected": [held]}
            elif phase == "blank":
                req["other"] = {"blank-" + next(iter(held)): None}
            else:
                req["timing"]["training"].update(held)
            with self.subTest(phase=phase):
                with self.assertRaises(s.DomainError):
                    if phase != "decide":
                        s.freeze(req, openings=holder)
                    else:
                        s.decide(req, "bad-pin", {}, openings=holder)
                with self.assertRaisesRegex(s.DomainError, "exposed"):
                    s.freeze(self.req, openings=holder)
                with self.assertRaisesRegex(s.DomainError, "exposed"):
                    transport.Rehearsal(holder).lock(**self.req["timing"])

    def test_positional_performance_identifier_prevents_confirmation(self):
        uid = next(iter(self.lock["performance"]["devices"]))
        for name in (uid, "blank-" + uid):
            holder = s.panel.Openings()
            with self.assertRaises(s.DomainError):
                s.freeze({"measurements": [[name, 0]]}, openings=holder)
            with self.assertRaisesRegex(s.DomainError, "exposed"):
                s.freeze(self.req, openings=holder)

    def test_other_cohort_in_commitment_is_disclosed_even_when_vetoed(self):
        holder = s.panel.Openings()
        other = timing.NONCE + "-elsewhere"
        wrong = {"unexpected": [timing.panel("held", session=other)]}
        with self.assertRaises(s.DomainError):
            s.decide(request("crystal"), wrong, {}, openings=holder)
        with self.assertRaisesRegex(s.DomainError, "exposed"):
            transport.Rehearsal(holder).lock(other, timing.panel("train", session=other))

    def test_nonfinite_payload_consumes_all_delivered_panels(self):
        holder = s.panel.Openings()
        answers = release(self.req, self.lock)
        answers["splits"][s.BATHS[0]]["origin"] = float("inf")
        with self.assertRaisesRegex(s.DomainError, "unreadable disclosure"):
            s.decide(self.req, self.lock["commitment"], answers, openings=holder)
        with self.assertRaisesRegex(s.DomainError, "exposed"):
            transport.Rehearsal(holder).lock(**self.req["timing"])
        with self.assertRaisesRegex(s.DomainError, "reused"):
            holder.claim(s.panel.identities(self.lock["performance"]["devices"]))

    def test_failed_decision_cannot_return_enclosed_units(self):
        for fault in ("missing split", "bad pin", "incomplete timing"):
            holder = s.panel.Openings()
            answers = release(self.req, self.lock)
            pin = self.lock["commitment"]
            if fault == "missing split":
                answers["splits"].pop(s.BATHS[0])
            elif fault == "bad pin":
                pin = "0" * 64
            else:
                answers["timing"] = {}
            with self.subTest(fault=fault):
                with self.assertRaises(s.DomainError):
                    s.decide(self.req, pin, answers, openings=holder)
                with self.assertRaisesRegex(s.DomainError, "exposed"):
                    transport.Rehearsal(holder).lock(**self.req["timing"])
                with self.assertRaisesRegex(s.DomainError, "reused"):
                    holder.claim(s.panel.identities(self.lock["performance"]["devices"]))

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
        for record in r["performance"].values():
            if record["assignment"]["arm"] == "candidate":
                samples = record["trace"]["samples_s_W_W"]
                samples[3][1] = str(F(samples[3][1]) - 2)
                samples[5][1] = str(F(samples[5][1]) + 2)
        outcome = s.decide(self.req, self.lock["commitment"], r)
        self.assertEqual(outcome["performance"]["stop_stage"], "gain")
        self.assertEqual(outcome["decision"], "unresolved")
        self.assertEqual(outcome["stop"]["cause"], "terminal control transfer failed")


if __name__ == "__main__":
    unittest.main()
