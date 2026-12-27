"""Independent synthetic cold-bath controls, holdout and closure failures."""

import sys
import unittest
from copy import deepcopy
from fractions import Fraction as F
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_decision as d
from test_route_endpoint import matched_controls
from test_route_support import groups


def case(packet, phase="below_detection", *, bath=d.BATH, watts=None):
    nonce = "synthetic-early-decision"
    plan = d.history.schedule(bath, nonce)
    data = d.endpoint.example(packet, plan, d.STRESS, phase)
    region = d.endpoint.region_for(packet, bath, d.STRESS)
    controls = d.heat.panel_for(packet, region, [0] * 3)
    for anchor in controls["anchors"]:
        anchor.pop("q_J_g")
        anchor.pop("error_J_g")
        anchor["dry_form"] = anchor["wet_form"] = {"M": "form-M", "T": "form-T"}
    return {
        "nonce": nonce,
        "screen": data,
        "controls": controls,
        "traces": matched_controls(plan, data, watts),
        "carrier_readings": [
            {"g": "1.588", "effects_g": {"transfer": "0.001"}},
            {"g": "11.358", "effects_g": {"transfer": "-0.001"}},
            {"g": "0", "effects_g": {}},
        ],
    }


def held(request, lock, energy="72912/32365"):
    bath = lock["forecast"]["bath_K"]
    # Prescribed synthetic triangle, independent of the forecast value.
    ids = lock["forecast"]["held"]
    key = d.history.schedule(bath, request["nonce"])["private"]["key"]
    old = next(
        k
        for k, v in key.items()
        if v["arm"] == "issued" and v["control"] == "unseeded" and v["history"] == "warm_to_cold"
    )
    screen = request["screen"]
    row = deepcopy(next(r for r in screen["history"]["records"] if r["unit"] == old))
    row.update(unit=ids["device"], preparation=ids["preparation"])
    for item in row["samples"]:
        item["heat_J_g"] = [energy if item["seconds"] else "0"] * 2
    data = deepcopy(next(iter(request["traces"].values())))
    data.update(device=ids["device"], blank=ids["blank"])
    for sample in data["samples_s_W_W"]:
        sample[1] = str(F(energy) * 100 / 60) if sample[0] == "60" else "0"
    return {"trace": data, "history": row, "initial": deepcopy(screen["initial"][old]), "origin": "synthetic"}


class TestDecision(unittest.TestCase):
    def setUp(self):
        study = patch.object(d.endpoint.support.score, "study", return_value=groups())
        study.start()
        self.addCleanup(study.stop)
        self.packet = d.endpoint.support.replay()

    def test_stops_before_touching_heat(self):
        for phase in ("3:2", "1:3", "liquid_split"):
            req = case(self.packet, phase)
            req["traces"] = {"unusable": 10**8}
            out = d.freeze(self.packet, req)
            self.assertEqual(out["phase"]["single_liquid"], "rejected")
            self.assertIsNone(out["forecast"])
            self.assertTrue(out["stop"]["fix"])
        req = case(self.packet)
        req["screen"]["history"]["records"][0]["samples"][-1]["censored"] = True
        self.assertIn("inconclusive", d.freeze(self.packet, req)["stop"]["cause"])
        for k in ("screen", "traces", "controls", "carrier_readings"):
            self.assertIsNone(d.freeze(self.packet, dict(case(self.packet), **{k: None}))["forecast"])

    def test_signed_closure_with_mass_transfer_and_held_protocol(self):
        req = case(self.packet)
        lock = d.freeze(self.packet, req)
        expected = [(x * F(6, 5) + (12946 - x) * F(12, 5)) / 12946 for x in (1589, 1587)]
        self.assertEqual(lock["forecast"]["q_J_g"], list(map(str, expected)))
        self.assertEqual(lock["forecast"]["reserved_pitch"], "quarter")
        self.assertEqual(lock["decision_to_test"]["rate"], "sealed")
        self.assertFalse(lock["admitted"])
        outcome = d.compare(self.packet, req, lock["commitment"], held(req, lock))
        self.assertTrue(outcome["compatible"])
        self.assertEqual(outcome["residual_J_g"], ["-3/32365", "3/32365"])
        large = d.compare(self.packet, req, lock["commitment"], held(req, lock, "7"))
        self.assertFalse(large["compatible"])
        self.assertGreater(F(large["residual_J_g"][0]), 4)
        self.assertEqual(large["decision_to_test"]["next"], "repeat_assays")
        self.assertTrue(large["physical_use"]["fix"])

    def test_scorer_is_bound_to_the_exact_assessed_input(self):
        req = case(self.packet)
        lock, score = d._prepare(self.packet, req, bath=d.BATH)
        public = held(req, lock)
        self.assertEqual(lock, d.freeze(self.packet, req))
        result = score(req, lock["commitment"], public)
        self.assertEqual(result, d.compare(self.packet, req, lock["commitment"], public))
        for malformed in (None, 0, {}, "?", "é"):
            with self.assertRaisesRegex(d.DomainError, "changed forecast"):
                score(req, malformed, public)
        changed = deepcopy(req)
        changed["screen"]["history"]["records"][0]["samples"][-1]["censored"] = True
        with self.assertRaisesRegex(d.DomainError, "changed forecast"):
            score(changed, lock["commitment"], public)
        with self.assertRaisesRegex(d.DomainError, "changed forecast"):
            d.compare(self.packet, changed, lock["commitment"], public)
        self.assertEqual(score(req, lock["commitment"], public), result)

    def test_masked_scrambled_and_leaked_targets(self):
        req = case(self.packet)
        lock = d.freeze(self.packet, req)
        frozen = d.trial.encode(lock["forecast"])
        envelope = {"request": req, "release": None}
        for value in (None, "1", "19", "-10"):
            envelope["release"] = held(req, lock, value) if value else None
            self.assertEqual(d.trial.encode(d.freeze(self.packet, envelope["request"])["forecast"]), frozen)
            with self.assertRaisesRegex(d.DomainError, "unexpected"):
                d.freeze(self.packet, envelope)
        for extra in ({"margin_J_g": "0.2"}, {"split_heat": "1000"}, {"quarter": {}}):
            with self.assertRaises(d.DomainError):
                d.freeze(self.packet, dict(req, **extra))
        wrong = dict(req["traces"], issued=held(req, lock)["trace"])
        with self.assertRaisesRegex(d.DomainError, "only unseeded"):
            d.freeze(self.packet, dict(req, traces=wrong))
        req["traces"].popitem()
        with self.assertRaisesRegex(d.DomainError, "only unseeded"):
            d.freeze(self.packet, req)

    def test_overlap_without_precision_or_carrier_balance(self):
        req = case(self.packet)
        lock = d.freeze(self.packet, req)
        broad = held(req, lock)
        broad["trace"]["budgets"]["terminal"]["tail_device_J"] = "100"
        outcome = d.compare(self.packet, req, lock["commitment"], broad)
        self.assertTrue(outcome["compatible"])
        self.assertEqual(outcome["stop"]["cause"], "insufficient resolution")
        self.assertEqual(outcome["decision_to_test"]["next"], "repeat_assays")
        req["carrier_readings"][0]["g"] = "1.608"
        req["carrier_readings"][1]["g"] = "11.338"
        with self.assertRaisesRegex(d.DomainError, "issued split"):
            d.freeze(self.packet, req)

    def test_device_label_cannot_hide_unmatched_mass(self):
        req = case(self.packet)
        lock = d.freeze(self.packet, req)
        for key, bounds in (("active_g", ["99", "101"]), ("dead_g", ["0", "999"]), ("dead_g", ["11", "11"])):
            response = held(req, lock)
            response["trace"][key] = bounds
            with self.subTest(key=key), self.assertRaises(d.DomainError):
                d.compare(self.packet, req, lock["commitment"], response)

    def test_release_replay_and_phase_conflict(self):
        req = case(self.packet)
        lock = d.freeze(self.packet, req)
        for bad in ("identity", "phase", "assay", "blank", "model"):
            release = held(req, lock)
            commitment = lock["commitment"]
            if bad == "identity":
                release["history"]["preparation"] = req["screen"]["history"]["records"][0]["preparation"]
            elif bad == "phase":
                release["history"]["samples"][-1]["microscopy"] = "solid"
            elif bad == "assay":
                release["initial"]["beds"]["M"]["polymorph"] = "unexpected"
            elif bad == "blank":
                release["trace"]["blank"] = "changed"
            else:
                commitment = "other"
            with self.subTest(bad=bad), self.assertRaises(d.DomainError):
                d.compare(self.packet, req, commitment, release)
        changed = deepcopy(req)
        changed["carrier_readings"][0]["effects_g"] = {"transfer": "0.002"}
        changed["carrier_readings"][1]["effects_g"] = {"transfer": "-0.002"}
        with self.assertRaisesRegex(d.DomainError, "changed"):
            d.compare(self.packet, changed, lock["commitment"], held(req, lock))


if __name__ == "__main__":
    unittest.main()
