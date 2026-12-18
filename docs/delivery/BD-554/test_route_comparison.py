"""Synthetic matched observations. All energy inputs below are joules."""

import json
import subprocess
import sys
import unittest
from concurrent.futures import ThreadPoolExecutor
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_comparison as c
from test_route_power import pilot
from test_route_trace import pulse


def design(mode="clear"):
    req = pilot()
    req.pop("protocol_sha256")
    req.update(attrition="0", headroom_J_g="2")
    if mode == "no_load":
        req["load"] = None
    dead = dict.fromkeys(c.ARMS, "30")
    if mode == "mass":
        dead["dry_binary"] = "14"
    # Generate the same synthetic specific energies on the frozen whole-device basis.
    for block in req["pilot"]:
        for arms in block["values"].values():
            for arm, (heat, mass) in arms.items():
                whole = 100 + F(dead[arm])
                arms[arm] = [str(F(heat) * whole / F(mass)), str(whole)]
    return {"design": req, "pitch": "half", "dead_g": dead}


def panel(lock, mode="clear"):
    release = {}
    for uid, assignment in lock["devices"].items():
        arm = assignment["arm"]
        bath = assignment["bath_K"]
        j = c.BATHS.index(bath)
        vertices = [120, 240, 360] if mode == "vertex" else ([120, 240, 360], [360, 120, 240], [240, 360, 120])[j]
        m, t, iso = vertices
        totals = {
            "all_M": m,
            "all_T": t,
            "isolated": iso,
            "candidate": iso,
            "issued": F(1588 * m + 11358 * t, 12946),
            "premixed": 0,
            "dry_binary": 160,
            "actuation_only": 0,
        }
        first = dict.fromkeys(c.ARMS, 60)
        if arm == "robust":
            doses = lock["protocol"]["specs"][bath]["robust"]["carrier"]["carrier_g"]
            grams = [F(doses[k]) for k in c.stack.heat.inventory.ARMS]
            totals[arm] = sum(g * v for g, v in zip(grams, vertices, strict=True)) / F("12.946")
            first[arm] = 200 if mode == "fast_robust" else 10
        first.update(candidate=150, premixed=0, actuation_only=0)
        if mode == "loser":
            first.update(issued=100, all_M=180)
        elif mode == "mass":
            first.update(dry_binary=140)
        elif mode == "late":
            totals["issued"] += 5
        elif mode == "tie":
            first.update(dry_binary=150)
        elif mode == "slow":
            first.update(candidate=15)
        elif mode == "background":
            first.update(actuation_only=5)
        elif mode in ("near", "short"):
            first.update(candidate=145 if mode == "near" else 144)
        hardware = assignment["hardware"]
        data = dict(
            pulse(dead=lock["protocol"]["dead_g"][arm]),
            device=uid,
            blank=assignment["blank"],
            hardware=hardware,
            blank_hardware=hardware,
        )
        data["samples_s_W_W"] = []
        for sec in (-10, -5, 0, 30, 60, 90, 120, 130):
            net = first[arm] if sec == 30 else totals[arm] - first[arm] if sec == 90 else 0
            ref = 5 if sec in (30, 90) else 0
            data["samples_s_W_W"].append([str(sec), str(F(net + ref, 30)), str(F(ref, 30))])
        state = "solid" if mode == "solid" and arm == "candidate" else "common_liquid"
        if mode == "censored" and arm == "isolated":
            state, data = "censored", None
        release[uid] = {"assignment": assignment.copy(), "state": state, "trace": data}
    return release


def example(mode="clear"):
    req = design(mode)
    lock = c.freeze(**req)
    return {"request": req, "commitment": lock["commitment"], "release": panel(lock, mode)}


def compare(mode):
    return c.Openings().compare(**example(mode))


class TestComparison(unittest.TestCase):
    def test_separate_tests(self):
        ok = compare("clear")
        self.assertTrue(ok["all_clear"])
        self.assertIsNone(ok["stop"])
        self.assertEqual((ok["attempted"], ok["observed"]), (72, 72))
        self.assertEqual(len(ok["comparisons"]), 24)
        for g in ok["groups"].values():
            self.assertEqual(g["diagnostics"]["D_60_J_active_g"], ["0", "0"])
            self.assertEqual(g["contrasts_J_device_g"]["absolute"], ["15/13"] * 2)
        lose = compare("loser")
        for g in lose["groups"].values():
            self.assertGreater(F(g["diagnostics"]["D_60_J_active_g"][0]), 0)
        self.assertFalse(lose["all_clear"])
        self.assertTrue(all(v["controls"] == ["all_M"] for v in lose["limiting"].values()))
        self.assertFalse(compare("tie")["all_clear"])
        mass = compare("mass")
        for g in mass["groups"].values():
            x = g["60_J_active_g"]
            self.assertGreater(F(x["candidate"][0]), F(x["dry_binary"][1]))
            self.assertLess(F(g["contrasts_J_device_g"]["dry_binary"][0]), 0)
        self.assertFalse(mass["all_clear"])

    def test_missing_late_or_inconsistent(self):
        for mode in ("late", "solid", "background"):
            result = compare(mode)
            self.assertTrue(result["gain_clear"])
            self.assertFalse(result["all_clear"])
            self.assertEqual(result["stop"]["fix"], c.LATE)
        censored = compare("censored")
        self.assertEqual(censored["observed"], 63)
        self.assertEqual(censored["counts"]["281.15/isolated"], {"attempted": 3, "observed": 0})
        self.assertEqual(censored["comparisons"], {})
        self.assertTrue(censored["stop"])
        lock = c.freeze(**design("no_load"))
        self.assertTrue(lock["unresolved"])
        self.assertFalse(lock["devices"])

    def test_pilot_must_match_each_device_mass(self):
        for name in ("candidate", "dry_binary", "actuation_only"):
            req = design("mass")
            row = req["design"]["pilot"][-1]["values"][c.BATHS[-1]][name]
            row[:] = [str(F(row[0]) / 2), str(F(row[1]) / 2)]
            with self.subTest(name=name), self.assertRaisesRegex(c.DomainError, "pilot whole mass"):
                c.freeze(**req)

    def test_lock_and_matched_hardware(self):
        for mode in ("mass", "arm", "work", "tail", "omit", "pitch", "reuse", "blank", "limit"):
            args = example()
            uid = next(iter(args["release"]))
            row = args["release"][uid]
            data = row["trace"]
            if mode == "mass":
                data["dead_g"] = ["29"] * 2
            elif mode == "arm":
                row["assignment"]["arm"] = "issued"
            elif mode == "work":
                data["budgets"]["60"]["work_in_J"] = ["1"] * 2
            elif mode == "tail":
                data["budgets"]["terminal"]["tail_device_J"] = None
            elif mode == "omit":
                args["release"].pop(uid)
            elif mode == "pitch":
                args["request"]["pitch"] = "coarse"
            elif mode == "reuse":
                data["device"] = "pitch36-" + uid[-24:]
            elif mode == "blank":
                data["blank"] = "foreign"
            else:
                args["request"]["design"]["load"]["fraction"] = "0.01"
            with self.subTest(mode=mode), self.assertRaises(c.DomainError):
                c.Openings().compare(**args)

    def test_release_and_exact_cli_replay(self):
        session = c.Openings()
        args = example()
        cli = subprocess.run(
            [sys.executable, "-IB", "-Werror", c.__file__],
            input=json.dumps(args).encode(),
            capture_output=True,
            check=True,
            timeout=20,
        )
        out = session.compare(**args)
        self.assertEqual(json.loads(cli.stdout), out)
        self.assertEqual(session.compare(**args), out)
        self.assertFalse(out["receipt"]["independent_reuse"])
        with self.assertRaises(c.DomainError):
            session.compare(**example("tie"))
        broken = example()
        broken["release"].popitem()
        session = c.Openings()
        with self.assertRaises(c.DomainError):
            session.compare(**broken)
        with self.assertRaises(c.DomainError):
            session.compare(**args)

    def test_failed_lock_and_foreign_units_remain_spent(self):
        for bad in ("request", "commitment"):
            args = example()
            session = c.Openings()
            with self.assertRaises(c.DomainError):
                session.compare(**dict(args, **{bad: None}))
            with self.assertRaisesRegex(c.DomainError, "reused open cohort"):
                session.compare(**args)
        session = c.Openings()
        session.claim({("device", "known")})
        with self.assertRaisesRegex(c.DomainError, "reused"):
            session.claim(c.identities({"known": {"trace": {"device": "other"}}}))
        with self.assertRaisesRegex(c.DomainError, "reused"):
            session.claim({("device", "other")})

    def test_nested_delivery_still_identifies_units(self):
        data = [{"moved": [{"pitch36-abc": {"trace": {"device": "other", "blank": "b"}}}]}]
        ids = c.identities(data)
        self.assertEqual(ids, {("device", "pitch36-abc"), ("device", "other"), ("blank", "b")})
        data.append(data)
        self.assertEqual(c.identities(data), ids)

    def test_nonfinite_received_before_digest_failure(self):
        args = example()
        row = next(iter(args["release"].values()))
        session = c.Openings()
        original = row["state"]
        row["state"] = float("nan")
        with self.assertRaisesRegex(c.DomainError, "unreadable disclosure"):
            session.compare(**args)
        row["state"] = original
        with self.assertRaisesRegex(c.DomainError, "reused"):
            session.compare(**args)

    def test_conflicting_concurrent_openings_consume_one_cohort(self):
        session = c.Openings()

        def opened(args):
            try:
                session.compare(**args)
            except c.DomainError as err:
                self.assertEqual(str(err), "reused open cohort")
                return False
            return True

        with ThreadPoolExecutor(max_workers=2) as pool:
            self.assertEqual(sum(pool.map(opened, [example("tie"), example()])), 1)

    def test_exact_margin_equality_fails(self):
        plan = c.freeze(**design())["design"]
        labels = [(b, k) for b in c.BATHS for k in ("absolute", *c.ARMS[1:])]
        plan["upper_variance"] = dict.fromkeys(plan["upper_variance"], "3/2000")
        # Radius sqrt(2*10*(3/2000)/3) = 1/10, identical to the required gain.
        values = dict.fromkeys(labels, [F(1, 5)] * 3)
        self.assertFalse(c.power.compare_samples(plan, values, 3)["all_clear"])
        values = dict.fromkeys(labels, [F(1, 5) + F(1, 10**15)] * 3)
        self.assertTrue(c.power.compare_samples(plan, values, 3)["all_clear"])


if __name__ == "__main__":
    unittest.main()
