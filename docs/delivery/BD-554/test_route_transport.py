"""Independent face-flux updates and withheld pitch checks."""

import sys
import unittest
from concurrent.futures import ThreadPoolExecutor
from math import cos, exp, pi, sin
from pathlib import Path
from threading import Event
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import itertools

import route_transport as t
from test_route_pitch import NONCE, panel


class Transport(unittest.TestCase):
    def test_direct_flux_and_stefan(self):
        for mm in (2, 8):
            errors = []
            for n in t.GRID:
                a = t.slab(mm, cells=n)
                r = a["windows"]["60"]
                errors.append(abs(r["Q_analytic_J"] - r["Q_wall_J"]))
                self.assertLess(a["energy_residual_J"], 1e-10)
                self.assertLess(r["mass_residual_mol"], 1e-14)
                self.assertGreaterEqual(min(r["mobile_entropy_W_K"], r["wall_entropy_W_K"]), 0)
                x = [0.5 + 0.25 * cos(pi * (i + 0.5) / n) for i in range(n)]
                energy = wall = 0.0
                for time in ("6", "60"):
                    dt = a["windows"][time]["dt_s"]
                    size = mm / 2000 / n
                    for _ in range(round((1 if time == "6" else 54) / dt)):
                        flux = [0] + [1e-8 * (v - w) / size for v, w in itertools.pairwise(x)] + [0]
                        y = [v + (flux[i] - flux[i + 1]) * dt / size for i, v in enumerate(x)]
                        add = 120 * (x[0] - y[0]) / (0.25 * cos(pi / (2 * n)))
                        b = 1 / 19.25
                        new = exp(-b * dt) * energy + add * (1 - exp(-b * dt)) / (b * dt)
                        wall += add + energy - new
                        energy = new
                        x = y
                    self.assertAlmostEqual(wall, a["windows"][time]["Q_wall_J"], places=8)
                    self.assertAlmostEqual(sum(x), n / 2)
            self.assertLess(errors[2], errors[1])
            self.assertLess(errors[1], errors[0])
        errors = []
        for step in (0.1, 0.05, 0.025):
            v = t.slab(8, cells=32, step=step)["windows"]["60"]
            errors.append(abs(v["mode"] - exp(-4 * t.D * (32000 / 4) ** 2 * sin(pi / 64) ** 2 * 55)))
        self.assertLess(errors[2], errors[1])
        self.assertLess(errors[1], errors[0])

    def test_limits(self):
        a = t.slab(4, latent=False)
        self.assertLess(a["windows"]["60"]["mode"], 0.5)
        for p in (a, t.slab(4, d=0), t.slab(4, latent=False, d=0)):
            self.assertEqual(p["plateau_J"], 0)
            for v in p["windows"].values():
                self.assertEqual(v["Q_wall_J"], 0)
                self.assertEqual(v["front_m"], 0)
        self.assertAlmostEqual(t.analytic(0.02, 0.02, 50), 120 * (1 - 2 / exp(1)))
        self.assertEqual(t.slab(4, d=0)["windows"]["60"]["mode"], 1)

    def test_stops_and_logging(self):
        for arg, code in (
            ({"kind": "self"}, "DIFFUSION-KIND"),
            ({"curvature": -2}, "SPINODAL-UNREGULARIZED"),
            ({"strain": 0.1}, "TRANSPORT-KINEMATICS"),
        ):
            with self.assertRaises(t.DomainError) as ctx:
                t.mobility(t.D, **arg)
            self.assertEqual(ctx.exception.detail["refusal"], "FCHEM-RUNG-" + code)
        for arg in ({"contact": False}, {"d": -1e-9}, {"cells": 4}, {"step": 0.0001}):
            with self.assertRaises(t.DomainError):
                t.slab(2, **arg)
        v = t.slab(2, cells=32, step=1.0)
        self.assertTrue(v["rejected"])
        for row in v["rejected"]:
            self.assertGreater(row["r"], 0.45)
        self.assertLessEqual(v["rejected"][-1]["r"] / 2, 0.45)

    def test_comparison(self):
        r = t.compare()
        self.assertEqual(r["crossover_mm"], [4, 8])
        center = r["cases"]["4"]["paths"][5]["windows"]["60"]["Q_wall_J"]
        for control in ("wall_only", "thickness_only"):
            self.assertGreater(r[control]["paths"][5]["windows"]["60"]["Q_wall_J"], center)
        self.assertFalse(r["admitted"])

    def test_misdirected_and_partial_disclosure(self):
        for other in (NONCE + "-other", "invalid"):
            for embedded in (False, True):
                s = t.Rehearsal()
                release = panel("held")
                uid, row = release.popitem()
                release = {"wrong": row} if embedded else {uid: None}
                with self.assertRaises(t.DomainError):
                    s.reveal(other, {}, {}, release)
                with self.assertRaisesRegex(t.DomainError, "exposed"):
                    s.lock(NONCE, panel("train"))

    def test_training_disclosure_blocks_late_fit(self):
        train, held = panel("train"), panel("held")
        for nonce, packet in (
            (NONCE, {**train, **held}),
            (NONCE + "-other", held),
            ("invalid", [held]),
            (NONCE, {"unexpected": [{"trace": next(iter(held.values()))["trace"]}]}),
        ):
            s = t.Rehearsal()
            with self.assertRaises(t.DomainError):
                s.lock(nonce, packet)
            with (
                patch.object(t, "slab", side_effect=AssertionError("late solver")),
                self.assertRaisesRegex(t.DomainError, "exposed"),
            ):
                s.lock(NONCE, train)
            fresh = NONCE + "-fresh"
            self.assertEqual(len(s.lock(fresh, panel("train", session=fresh))["locks"]), 2)

    def test_misaddressed_answers_spend_labels_in_every_argument(self):
        other = NONCE + "-other"
        foreign = {"extra": (panel("held"),)}
        for field, attempt in (
            ("nonce", lambda s: s.lock(foreign, {})),
            ("timing", lambda s: s.timing_only(other, {}, foreign, {})),
            ("forecast", lambda s: s.reveal(other, {}, foreign, {})),
            ("request", lambda s: s.openings.compare(foreign, "bad", {})),
            ("commitment", lambda s: s.openings.compare({}, foreign, {})),
        ):
            with self.subTest(field=field):
                s = t.Rehearsal()
                with self.assertRaises(t.DomainError):
                    attempt(s)
                with (
                    patch.object(t, "slab", side_effect=AssertionError("late solve")),
                    self.assertRaisesRegex(t.DomainError, "exposed"),
                ):
                    s.lock(NONCE, panel("train"))

    def test_positional_swapped_and_unknown_field_disclosures_block_both_models(self):
        uid = next(iter(panel("held")))
        blank = "blank-" + uid
        loop = []
        loop.extend([loop, uid])
        for packet in (
            [uid, "0.5"],
            {"line": [blank, 42]},
            {"source": uid},
            {"blank": uid},
            {"unit": blank},
            loop,
            {(uid, 1): None},
        ):
            holder = t.Rehearsal()
            with self.assertRaises(t.DomainError):
                holder.lock("invalid", packet)
            with (
                patch.object(t, "slab", side_effect=AssertionError("late solve")),
                self.assertRaisesRegex(t.DomainError, "exposed"),
            ):
                holder.lock(NONCE, panel("train"))
        self.assertFalse(t.panel.enclosed_devices({"pilot": ["pitch36-ordinary", uid + "extra", 42]}))
        fresh = t.Rehearsal()
        self.assertEqual(len(fresh.lock(NONCE, panel("train"))["locks"]), 2)

    def test_no_second_solve_on_reveal(self):
        train, held = panel("train"), panel("held")
        for change in ("none", "forecast", "policy", "training", "nonfinite"):
            s = t.Rehearsal()
            lock = s.lock(NONCE, train)
            if change == "nonfinite":
                lock["tau_s"] = float("nan")
            if change == "forecast":
                lock["Q60_J"]["front"][next(iter(held))] += 1
            with patch.object(t, "slab", side_effect=AssertionError("post-reveal solver")), patch.dict(t.POLICY):
                if change == "policy":
                    t.POLICY["wall"] = True
                if change == "none":
                    report = s.reveal(NONCE, train, lock, held)
                    self.assertEqual(report["locked"], lock)
                else:
                    with self.assertRaisesRegex(t.DomainError, "changed"):
                        s.reveal(NONCE, panel("train", "both") if change == "training" else train, lock, held)

    def test_timing_and_transport_share_openings(self):
        for wrong in (True, False):
            s = t.Rehearsal()
            training = panel("train")
            locked = s.lock(NONCE, training)
            timing = t.Rehearsal(s.openings)
            if wrong:
                with self.assertRaisesRegex(t.DomainError, "changed forecast"):
                    timing.timing_only(NONCE, training, "wrong", panel("held"))
            else:
                timing.timing_only(NONCE, training, locked["timing"], panel("held"))
            with self.assertRaisesRegex(t.DomainError, "reused"):
                s.reveal(NONCE, training, locked, panel("held"))
            with (
                patch.object(t, "slab", side_effect=AssertionError("late solve")),
                self.assertRaisesRegex(t.DomainError, "exposed"),
            ):
                timing.lock(NONCE, training)

    def test_reveal_during_solve_prevents_lock(self):
        s = t.Rehearsal()
        train = panel("train")
        entered, finish = Event(), Event()
        solve = t.slab

        def pending(*args, **kwargs):
            entered.set()
            self.assertTrue(finish.wait(10))
            return solve(*args, **kwargs)

        with patch.object(t, "slab", pending), ThreadPoolExecutor(max_workers=1) as pool:
            attempt = pool.submit(s.lock, NONCE, train)
            try:
                self.assertTrue(entered.wait(10))
                with self.assertRaisesRegex(t.DomainError, "unlocked"):
                    s.reveal(NONCE, train, {}, panel("held"))
            finally:
                finish.set()
            with self.assertRaisesRegex(t.DomainError, "exposed"):
                attempt.result(timeout=10)
        self.assertEqual(s.locks, {})

    def test_double_lock_misses_and_exposure(self):
        s = t.Rehearsal()
        train = panel("train", "both")
        lock = s.lock(NONCE, train)
        self.assertEqual(len(set(lock["locks"].values())), 2)
        result = s.reveal(NONCE, train, lock, panel("held", "both"))
        self.assertEqual(result["timing"]["compatible"], ["diffusion", "wicking"])
        for model in result["residual_J"].values():
            self.assertEqual(len(model), 2)
            self.assertTrue(all(v[1] < 0 for v in model.values()))
        with self.assertRaisesRegex(t.DomainError, "exposed"):
            s.lock(NONCE, train)
        other = NONCE + "-fresh"
        s.lock(other, panel("train", session=other))
        lock["tau_s"] += 1
        for locked in (False, True):
            bad = t.Rehearsal()
            if locked:
                bad.lock(NONCE, train)
            with self.assertRaisesRegex(t.DomainError, "changed|unlocked"):
                bad.reveal(NONCE, train, lock, panel("held"))
            with self.assertRaisesRegex(t.DomainError, "exposed"):
                bad.lock(NONCE, train)


if __name__ == "__main__":
    unittest.main()
