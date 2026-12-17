"""Analytic pulse families on six disjoint synthetic devices. No experimental data."""

import json
import secrets
import subprocess
import sys
import unittest
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_pitch as p
from test_route_trace import pulse

NONCE = "pitch-rehearsal-241"


def camera(t):
    return [["0", "0"], [str(t - F(1, 20)), "0.49"], [str(t + F(1, 20)), "0.51"], ["240", "1"]]


def panel(stage, mode="diffusion", shifts=(0, 0), *, session=NONCE):
    units = p.protocol(session)["units"]
    result = {}
    for uid, spec in units.items():
        if spec["stage"] != stage:
            continue
        g = int(spec["conductance_ratio"])
        i = ["coarse", "half", "quarter"].index(spec["pitch"])
        delay = F({"storage": [20, 40, 80][i], "through": 20, "delay": 3}.get(mode, [64, 16, 4][i]))
        if mode in ("through", "storage"):
            delay /= g
        delay += shifts[g - 1]
        # Unit area of a symmetric tent is its half-width. Put 120 J in every device.
        points = [[-10, 0], [-5, 0], [0, 0], [5, 0], [5 + delay, 120 / delay], [5 + 2 * delay, 0], [240, 0]]
        data = dict(
            pulse(dead=30),
            device=uid,
            blank=spec["blank"],
            hardware=spec["hardware"],
            blank_hardware=spec["hardware"],
            terminal_s="240",
            max_gap_s="240",
        )
        data["samples_s_W_W"] = [[str(t), str(y), "0"] for t, y in points]
        result[uid] = {
            "opened_s": "5",
            "trace": data,
            "tracer": camera(5 + delay if mode != "wicking" else 6),
            "front": camera(5 + delay if mode != "diffusion" else 6),
        }
    return result


def cli(**args):
    out = subprocess.run(
        [sys.executable, "-IB", "-Werror", p.__file__],
        input=json.dumps(args).encode(),
        timeout=20,
        check=False,
        capture_output=True,
    )
    if out.returncode or out.stderr:
        raise AssertionError((out.returncode, out.stdout[:250], out.stderr[:250]))
    return json.loads(out.stdout)


class TestPitch(unittest.TestCase):
    def test_same_heat_distinct_images_and_ambiguity(self):
        predictions = []
        # Use a fresh assignment for the CLI and require rejection of other rehearsal IDs.
        session = secrets.token_hex(24)
        for mode in ("diffusion", "wicking", "both"):
            training = panel("train", mode, session=session)
            lock = cli(nonce=session, training=training)
            with self.assertRaisesRegex(p.DomainError, "unassigned"):
                p.score(session, training, lock["commitment"], panel("held", mode))
            self.assertEqual(lock["predicted_s"]["diffusion"], lock["predicted_s"]["wicking"])
            predictions.append(lock["predicted_s"])
            for a, b in lock["predicted_s"]["diffusion"].values():
                self.assertTrue(5 + 64 / 16 >= F(a) and F(b) >= 5 + 64 / 16)
            out = cli(
                nonce=session,
                training=training,
                commitment=lock["commitment"],
                release=panel("held", mode, session=session),
            )
            self.assertEqual(out["heat_only"], ["diffusion", "wicking"])
            self.assertEqual(out["compatible"], [mode] if mode != "both" else out["heat_only"])
            self.assertEqual(bool(out["unresolved"]), mode == "both")
            for obs in out["observed"].values():
                self.assertEqual(obs["Q60_J"], ["120"] * 2)
                self.assertLess(F(obs["heat_s"][0]), 9)
                self.assertGreater(F(obs["heat_s"][1]), 9)
            self.assertFalse(out["admitted"])
            self.assertTrue(out["physical_use"]["fix"])
        self.assertEqual(predictions, [predictions[0]] * 3)

    def test_precision_fixed_offset_and_lateral_scaling(self):
        train = panel("train")
        for row in train.values():
            row["trace"]["calibration"]["common_gain"] = "0.01"
        lock = p.freeze(NONCE, train)
        units = p.protocol(NONCE)["units"]
        coarse = next(uid for uid, v in units.items() if v["pitch"] == "coarse")
        first = lock["features"][coarse]
        self.assertLess(F(first["heat_s"][0]), 69)
        self.assertGreater(F(first["heat_s"][1]), 69)
        exact = F(120 * 55 * 55, 2 * 64 * 64)
        self.assertEqual(list(map(F, first["Q60_J"])), [exact * F(99, 100), exact * F(101, 100)])
        self.assertIsNone(lock["predicted_s"]["fixed_delay"])

    def test_wall_reversal_and_constant_actuation(self):
        for case, model in [
            ("storage", "partition_storage"),
            ("delay", "fixed_delay"),
            ("through", "through_wall"),
        ]:
            train = panel("train", case)
            frozen = p.freeze(NONCE, train)
            release = panel("held", case)
            out = p.score(NONCE, train, frozen["commitment"], release)
            self.assertEqual(out["heat_only"], [model])
            units = p.protocol(NONCE)["units"]
            cells = [
                out["observed"][uid]
                for uid in sorted(out["observed"], key=lambda k: units[k]["conductance_ratio"])
            ]
            if case == "storage":
                self.assertLess(F(cells[0]["Q60_J"][1]), 120)
                self.assertGreater(F(cells[0]["heat_s"][0]), 84)
                self.assertLess(F(cells[1]["heat_s"][1]), 46)
            if case == "delay":
                self.assertEqual(cells[0]["heat_s"], cells[1]["heat_s"])

    def test_two_separate_overlaps_cannot_require_different_scales(self):
        train = panel("train")
        frozen = p.freeze(NONCE, train)
        shift = F(104, 1000)
        out = p.score(NONCE, train, frozen["commitment"], panel("held", shifts=(shift, -shift)))
        for uid, obs in out["observed"].items():
            a, b = map(F, obs["heat_s"])
            left, right = map(F, frozen["predicted_s"]["diffusion"][uid])
            self.assertTrue(a <= right and b >= left)
        self.assertEqual(out["heat_only"], [])

    def test_unobserved_front_and_censored_heat(self):
        train = panel("train", "both")
        held = panel("held", "both")
        first = next(iter(held.values()))
        first["front"] = [["0", "0"], ["240", "0.49"]]
        lock = p.freeze(NONCE, train)
        out = p.score(NONCE, train, lock["commitment"], held)
        self.assertTrue(out["unresolved"])
        self.assertEqual(out["missing_or_censored"], ["wicking"])
        for bad in (None, "1", "-1"):
            first["trace"]["samples_s_W_W"][-1][1] = bad
            with self.assertRaises(p.DomainError):
                p.score(NONCE, train, lock["commitment"], held)

    def test_opaque_ids_survive_serialization_and_energy_mismatch_stops(self):
        train, release = panel("train"), panel("held")
        frozen = p.freeze(NONCE, train)
        shuffled = dict(reversed(list(train.items())))
        rebuilt = p.freeze(NONCE, shuffled)
        self.assertEqual(rebuilt["commitment"], frozen["commitment"])
        lock = json.loads(json.dumps(frozen, sort_keys=True))
        out = p.score(NONCE, shuffled, lock["commitment"], dict(reversed(list(release.items()))))
        self.assertEqual(out["compatible"], ["diffusion"])
        next(iter(release.values()))["trace"]["samples_s_W_W"][4][1] = "1"
        with self.assertRaisesRegex(p.DomainError, "terminal heat"):
            p.score(NONCE, train, lock["commitment"], release)

    def test_leakage_and_changes(self):
        train = panel("train")
        held = panel("held")
        lock = p.freeze(NONCE, train)
        self.assertFalse(train.keys() & held.keys())
        with self.assertRaises(p.DomainError):
            p.freeze(NONCE, dict(train, **held))
        for field in ("t50", "front_speed", "predicted"):
            extra = panel("train")
            next(iter(extra.values()))[field] = "0.5"
            with self.assertRaises(p.DomainError):
                p.freeze(NONCE, extra)
        row = next(iter(train.values()))
        row["front"] = None
        with self.assertRaisesRegex(p.DomainError, "changed forecast"):
            p.score(NONCE, train, lock["commitment"], held)
        row["trace"]["budgets"]["terminal"]["tail_device_J"] = "1"
        with self.assertRaisesRegex(p.DomainError, "tail"):
            p.freeze(NONCE, train)


if __name__ == "__main__":
    unittest.main()
