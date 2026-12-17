"""Synthetic paired blocks, load profiles and exact multiplicity counterexamples."""

import json
import subprocess
import sys
import unittest
from fractions import Fraction as F
from pathlib import Path
from statistics import NormalDist, variance

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_power as p


def reserve(i):
    return {"lot": "reserve" + str(i), "prep": "rep" + str(i), "instrument": "meter" + str(i % 2)}


def pilot():
    blocks = []
    for i in range(32):
        # The shared fluctuation must cancel in the paired differences.
        # Candidate and control masses deliberately differ.
        sign = 1 if i % 2 else -1
        values = {
            bath: {
                a: [str(200 + 10 * sign), "100"] if a == "candidate" else [str(120 + 24 * sign), "120"]
                for a in p.ARMS
            }
            for bath in p.BATHS
        }
        blocks.append(
            {
                "instrument": "meter" + str(i % 2),
                "lot": "pilot" + str(i),
                "prep": "prep" + str(i),
                "values": values,
            }
        )
    return {
        "model": p.MODEL,
        "origin": "synthetic",
        "protocol_sha256": p.sha256(b"synthetic paired 60 s device trial").hexdigest(),
        "pilot": blocks,
        "power": "0.8",
        "risk": "0.05",
        "load": {
            "profile_s_W": [["0", "1"], ["60", "3"]],
            "source": "synthetic-load",
            "reference_g": "120",
            "fraction": "0.1",
        },
        "headroom_J_g": "0.5",
        "attrition": "0.1",
        "reserve": [reserve(i) for i in range(24)],
        "nonce": "illustrative-private-seed",
    }


def release(lock, delta="0.6", baseline=1):
    values = {}
    for k, v in lock["private"].items():
        readings = {
            uid: [str((baseline + F(delta)) * 100), "100"] if arm == "candidate" else [str(baseline * 120), "120"]
            for uid, (_, arm) in v["allocation"].items()
        }
        values[k] = dict(v["reserved"], readings=readings)
    return values


class TestPower(unittest.TestCase):
    def test_load_variance_counts_and_release(self):
        req = pilot()
        lock = p.plan(req)
        d = lock["design"]
        self.assertIsNone(lock["unresolved"])
        self.assertEqual((d["load_J"], d["margin_J_g"]), ("120", "1/10"))
        self.assertEqual(d["family_size"], 24)
        self.assertEqual((d["complete_blocks"], d["scheduled_blocks"], d["max_lost"]), (12, 14, 1))
        self.assertEqual(len(lock["masked"]), 14)
        self.assertEqual(len({code for ids in lock["masked"].values() for code in ids}), 336)
        differences = [F(9, 10), F(11, 10)] * 16
        u = 4 * variance(differences)
        self.assertEqual(set(d["upper_variance"].values()), {str(u)})
        a = NormalDist().inv_cdf(1 - 0.05 / 48)
        b = NormalDist().inv_cdf(1 - 0.2 / 48)
        self.assertLessEqual(float(u) * (a + b) ** 2 / 0.5**2, d["complete_blocks"])
        out = p.analyze(req, lock["commitment"], release(lock))
        self.assertTrue(out["all_clear"])
        self.assertFalse(out["admitted"])
        self.assertEqual(out["grants"], [])

    def test_joint_margin_and_absolute_uptake(self):
        req = pilot()
        lock = p.plan(req)
        u = F(next(iter(lock["design"]["upper_variance"].values())))
        self.assertLess(2 * 6 * u / 14, F("0.21") ** 2)
        result = p.analyze(req, lock["commitment"], release(lock, "0.31"))
        self.assertFalse(result["all_clear"])
        self.assertTrue(result["comparisons"]["281.15/absolute"]["clears"])
        self.assertFalse(result["comparisons"]["281.15/issued"]["clears"])
        cold = p.analyze(req, lock["commitment"], release(lock, "1", -2))
        self.assertTrue(cold["comparisons"]["281.15/issued"]["clears"])
        self.assertFalse(cold["all_clear"])

    def test_no_promotion_without_load_or_precision(self):
        for req in (dict(pilot(), load=None), dict(pilot(), reserve=[]), dict(pilot(), reserve=[reserve(1)])):
            lock = p.plan(req)
            self.assertTrue(lock["unresolved"]["fix"])
            self.assertEqual(len(lock["design"]["sensitivity"]), 3)
            self.assertFalse(lock["masked"])
            with self.assertRaises(p.DomainError):
                p.analyze(req, lock["commitment"], {})
        for issue in ("short", "reuse", "repeat", "zero", "censored", "omitted", "instrument"):
            req = pilot()
            blocks = req["pilot"]
            if issue == "short":
                req["pilot"] = blocks[:4]
            elif issue == "reuse":
                req["reserve"][0]["prep"] = blocks[-1]["prep"]
            elif issue == "repeat":
                blocks[-1]["lot"] = blocks[0]["lot"]
            elif issue == "zero":
                for b in blocks:
                    b["values"]["281.15"]["candidate"] = ["200", "100"]
            elif issue == "censored":
                blocks[-1]["values"]["281.15"]["issued"][0] = None
            elif issue == "omitted":
                blocks[-1]["values"]["281.15"].pop("premixed")
            else:
                req["reserve"][0]["instrument"] = ""
            with self.subTest(issue=issue), self.assertRaises(p.DomainError):
                p.plan(req)

    def test_fixed_stop_and_reserved_identities(self):
        req = pilot()
        lock = p.plan(req)
        results = release(lock)
        ids = list(results)
        results[ids[0]] = "lost_before_measurement"
        self.assertEqual(p.analyze(req, lock["commitment"], results)["complete"], 13)
        results[ids[1]] = "lost_before_measurement"
        with self.assertRaisesRegex(p.DomainError, "attrition"):
            p.analyze(req, lock["commitment"], results)
        for field in ("lot", "prep", "instrument"):
            r = release(lock)
            r[ids[0]][field] = "substitute"
            with self.assertRaises(p.DomainError):
                p.analyze(req, lock["commitment"], r)
        req["load"]["fraction"] = "0.05"
        with self.assertRaisesRegex(p.DomainError, "lock"):
            p.analyze(req, lock["commitment"], release(lock))

    def test_exact_radius_and_protocol(self):
        self.assertEqual(p.root_upper(F(1, 4)), F(1, 2))
        req = pilot()
        lock = p.plan(req)
        result = p.analyze(req, lock["commitment"], release(lock))
        self.assertEqual(result["comparisons"]["281.15/actuation_only"]["required_J_g"], "0")
        self.assertNotIn("actuation_only", lock["design"]["controls"])
        req["protocol_sha256"] = p.sha256(b"changed stack").hexdigest()
        with self.assertRaisesRegex(p.DomainError, "lock"):
            p.analyze(req, lock["commitment"], release(lock))

    def test_strict_boundary_nearer_than_printed_precision(self):
        req = dict(pilot(), reserve=[reserve(i) for i in range(310)], attrition="0", headroom_J_g="0.098")
        lock = p.plan(req)
        self.assertEqual(lock["design"]["scheduled_blocks"], 310)
        edge = F(1, 10) + F(16, 310)
        for gain, clear in [(edge, False), (edge + F(1, 10**14), True)]:
            result = p.analyze(req, lock["commitment"], release(lock, gain))
            self.assertEqual(result["comparisons"]["281.15/issued"]["clears"], clear)

    def test_cli(self):
        def run(body, *args):
            out = subprocess.run(
                [sys.executable, "-IB", "-Werror", p.__file__, *args],
                input=json.dumps(body).encode(),
                capture_output=True,
                check=False,
                timeout=15,
            )
            self.assertEqual(out.returncode, 0, out.stderr)
            return json.loads(out.stdout)

        req = pilot()
        lock = run(req)
        sheet = run(req, "--masked")
        self.assertEqual(sheet["masked"], lock["masked"])
        self.assertEqual(sheet["commitment"], lock["commitment"])
        for word in ("private", "candidate", "meter", "reserve", req["nonce"], "281.15"):
            self.assertNotIn(word, json.dumps(sheet))
        result = run({"request": req, "commitment": lock["commitment"], "release": release(lock)})
        self.assertTrue(result["all_clear"])
        self.assertEqual(result["complete"], 14)


if __name__ == "__main__":
    unittest.main()
