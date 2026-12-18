"""Check path orientation, control identity and correlated calorimeter effects."""

import json
import subprocess
import sys
import unittest
from copy import deepcopy
from fractions import Fraction as F
from itertools import pairwise
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_reference as r
from test_route_trace import pulse

MASSES = ["51.412", "35.642", "12.946"]


def scalar(value, **effects):
    return {"value": str(value), "effects": {k: str(x) for k, x in effects.items()}}


def isothermal(reg, energy, error="0"):
    data = dict(pulse(F(energy, 120), dead=30), **{k: reg[k] for k in ("blank", "device", "hardware")})
    data["blank_hardware"] = reg["hardware"]
    data["budgets"]["terminal"]["tail_device_J"] = error
    return {
        "states": reg["states"].copy(),
        "bath_K": reg["bath_K"],
        "pressure_kPa": "101",
        "equilibrated": True,
        "trace": data,
        "MTC_g": MASSES.copy(),
        "recovered_g": "100",
    }


def cycle(ref="303.15", latent=True):
    inv = r.inventory.inventory()
    knots = sorted((*r.BATHS, ref), key=F)
    paths = {}
    for role, cp in zip(r.ROLES, (180, 200), strict=True):
        nodes = []
        for i, k in enumerate(knots):
            phase = "single_liquid" if role == "pooled" else "beta" if latent and F(k) > 290 else "alpha"
            nodes.append({"K": k, "id": role + str(i), "role": role, "equilibrated": True, "phase": phase})
        scans = []
        for i, (a, b) in enumerate(pairwise(nodes)):
            events = []
            if a["phase"] != b["phase"]:
                events = [
                    {
                        "event": "conversion",
                        "K": "290",
                        "kind": "solid_conversion",
                        "before": a["phase"],
                        "after": b["phase"],
                        "heat_J": scalar(160),
                    }
                ]
            scans.append(
                {
                    "event": "scan-" + role + str(i),
                    "from": a["id"],
                    "to": b["id"],
                    "basis": "sensible_only",
                    "baseline": "blank_and_tilt_corrected",
                    "response": "lag_corrected",
                    "sensible_J_K": [
                        [scalar(cp, shared=2), scalar(cp, shared=2)] for _ in range(len(events) + 1)
                    ],
                    "transitions": events,
                    "work_in_J": scalar(0),
                }
            )
        paths[role] = {
            "specimen": role,
            "MTC_g": MASSES.copy(),
            "recovered_g": "100",
            "states": nodes,
            "scans": scans,
        }

    def register(k, prefix):
        return {
            "bath_K": k,
            "states": [role + str(knots.index(k)) for role in r.ROLES],
            "device": prefix,
            "blank": prefix + "-blank",
            "hardware": "matched-frame",
            "terminal_s": "120",
        }

    return {
        "origin": "synthetic",
        "pressure_kPa": "101",
        "formulation": inv["formulation_id"],
        "MTC_g": MASSES.copy(),
        "ref_K": ref,
        "paths": paths,
        "reference": isothermal(register(ref, "anchor"), 300, "1"),
        "held": register(r.BATHS[0], "independent"),
        "device_work_J": dict.fromkeys(r.BATHS, scalar(0)),
    }


def run(payload):
    completed = subprocess.run(
        [sys.executable, "-IB", "-Werror", r.__file__],
        input=json.dumps(payload).encode(),
        capture_output=True,
        check=True,
        timeout=15,
    )
    return json.loads(completed.stdout)


class TestReference(unittest.TestCase):
    def test_smooth_and_latent_both_directions(self):
        for ref in ("303.15", "275.15", "289.15"):
            for latent in (True, False):
                result = r.freeze(cycle(ref, latent))
                self.assertTrue(result["direct"]["fix"])
                for k, line in result["forecasts"].items():
                    # Independent state functions use a common origin and a step.
                    def state(t, latent=latent):
                        return 20 * F(t) - 160 * int(latent and F(t) > 290)

                    expected = (300 + state(k) - state(ref)) / 100
                    h = line["delta_H_J_active_g"]
                    self.assertEqual(F(h["center"]), expected)
                    self.assertEqual(h["effects"], {"@reference": "1/100"})
                    self.assertEqual(F(line["corrected_J_device_g"]["center"]), expected * F(10, 13))
                for difference in result["differences_J_active_g"].values():
                    self.assertEqual(difference["effects"], {})

    def test_linear_baseline_and_partial_cancellation(self):
        req = cycle()
        seg = req["paths"]["separate"]["scans"][0]
        seg["sensible_J_K"][0][1] = scalar(190, shared=3)
        seg["work_in_J"] = scalar(-2, work=1)
        q = r.freeze(req)["forecasts"]
        self.assertEqual(
            q[r.BATHS[0]]["delta_H_J_active_g"]["effects"],
            {"shared": "1/50", "work": "1/100", "@reference": "1/100"},
        )
        self.assertEqual(q[r.BATHS[0]]["delta_H_J_active_g"]["center"], "19/50")
        self.assertEqual(q[r.BATHS[1]]["delta_H_J_active_g"]["center"], "1")

    def test_device_sign_and_work(self):
        req = cycle()
        for work, sign in ((0, "positive"), (20, "unresolved"), (22, "negative")):
            req["device_work_J"][r.BATHS[0]] = scalar(work)
            row = r.freeze(req)["forecasts"][r.BATHS[0]]
            self.assertEqual(row["corrected_J_device_g"]["sign"], sign)
            self.assertEqual(row["sign_refusal"] is not None, sign == "unresolved")
        with self.assertRaises(r.DomainError):
            r.compare(req, r.freeze(req)["commitment"], isothermal(req["held"], 20))

    def test_solid_transitions_require_a_solid(self):
        req = cycle()
        row = req["paths"]["pooled"]["scans"][0]
        row["transitions"] = [
            {"event": "t1", "K": "282", "before": "single_liquid", "after": "solid", "kind": "solid_conversion", "heat_J": scalar(20)},
            {"event": "t2", "K": "283", "before": "solid", "after": "single_liquid", "kind": "fusion", "heat_J": scalar(21)},
        ]
        row["sensible_J_K"] *= 3
        with self.assertRaisesRegex(r.DomainError, "transition"):
            r.freeze(req)
        req = cycle()
        path = req["paths"]["separate"]
        for node in path["states"][2:]:
            node["phase"] = "single_liquid"
        step = path["scans"][1]["transitions"][0]
        step["after"] = "single_liquid"
        with self.assertRaisesRegex(r.DomainError, "transition"):
            r.freeze(req)
        step["kind"] = "fusion"
        self.assertTrue(r.freeze(req)["commitment"])

    def test_invalid_paths(self):
        for mutation in (
            "duplicate",
            "omitted",
            "baseline",
            "lag",
            "peak",
            "branch",
            "equilibrium",
            "reversed",
            "reused",
            "mass",
            "loss",
            "average",
            "late",
            "held",
        ):
            req = cycle()
            path = req["paths"]["separate"]
            row = path["scans"][1]
            if mutation == "duplicate":
                row["transitions"] *= 2
                row["sensible_J_K"].append(deepcopy(row["sensible_J_K"][0]))
            elif mutation == "omitted":
                row["transitions"] = []
                row["sensible_J_K"].pop()
            elif mutation == "baseline":
                row["baseline"] = "tilted"
            elif mutation == "lag":
                row["response"] = "lagged"
            elif mutation == "peak":
                row["basis"] = "apparent_Cp_including_peaks"
            elif mutation == "branch":
                req["paths"]["pooled"]["states"][0]["phase"] = "two_liquids"
            elif mutation == "equilibrium":
                req["reference"]["equilibrated"] = False
            elif mutation == "reversed":
                row["from"], row["to"] = row["to"], row["from"]
            elif mutation == "reused":
                req["held"]["device"] = req["reference"]["trace"]["device"]
            elif mutation == "mass":
                path["MTC_g"][0] = "51"
            elif mutation == "loss":
                path["recovered_g"] = "99.999"
            elif mutation == "average":
                req["activity_average"] = "1.4"
            elif mutation == "late":
                req["reference"]["trace"]["budgets"]["terminal"]["tail_device_J"] = None
            else:
                req["held"]["answer"] = 20
            with self.subTest(mutation=mutation), self.assertRaises(r.DomainError):
                r.freeze(req)

    def test_isothermal_state_includes_bath_pressure_and_cutoff(self):
        req = cycle()
        lock = r.freeze(req)
        for field, value in (("bath_K", "293.15"), ("pressure_kPa", "101.1"), ("terminal_s", "121")):
            direct = isothermal(req["held"], 20)
            target = direct["trace"] if field == "terminal_s" else direct
            target[field] = value
            with self.subTest(field=field), self.assertRaises(r.DomainError):
                r.compare(req, lock["commitment"], direct)
        req["held"]["states"].reverse()
        self.assertNotEqual(req["held"]["states"], lock["control"]["states"])

    def test_cli_freeze_reveal_and_mutations(self):
        req = cycle()
        frozen = run(req)
        lock = frozen["commitment"]
        for value, error, valid in ((20, "0", True), (10, "0", False), (20, "10", False)):
            observed = isothermal(req["held"], value, error)
            result = run({"request": req, "commitment": lock, "release": observed})
            self.assertEqual(result["stop"] is None, valid)
            self.assertFalse(result["admitted"])
            self.assertEqual(result["independent_validation"], "pending")
        observed["states"].reverse()
        with self.assertRaises(r.DomainError):
            r.compare(req, lock, observed)
        req["paths"]["separate"]["scans"][0]["work_in_J"] = scalar(-1)
        with self.assertRaises(r.DomainError):
            r.compare(req, lock, isothermal(req["held"], 20))


if __name__ == "__main__":
    unittest.main()
