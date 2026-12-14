"""Deterministic tests of conditional estimates, independent of quarantined research inputs."""
import itertools
import json
from math import cos, exp, log, pi, sin
from pathlib import Path
import subprocess
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from thermal import estimate, scan_cycle
import thermal_estimates as m
import thermal_history as h


def chain(n):
    return "C"*n + "(=O)O"


def material(key):
    _, n, mass = m.structure(key)
    heat = 3000*n + 4000
    return m.Solid(mass, heat/(6*n + 55), heat)


A, B = chain(12), "C"*14 + "O"
CARDS = [m.Solid(m.structure(A)[2], 318., 34000.), m.Solid(m.structure(B)[2], 311., 43500.)]
GRAMS = [[4., 46.], [40., 10.]]
OPTICS = dict(full_solid_T=.12, threshold=.7, error=.03)


def trial(**changes):
    params = dict(hot_K=321, hot_s=60, exchange_g_s=0., cold_K=288, cold_s=120, read_K=305,
                  read_s=60, hazards_per_s=[.02, .02], growth_s=30, melt_s=10, source="test", optics=OPTICS)
    return h.history(CARDS, GRAMS, **(params | changes))


class Phase(unittest.TestCase):
    def test_no_self_or_family_leakage(self):
        lib = {chain(n): material(chain(n)) for n in [8, 10, 14, 16]}
        r = m.chain_card(A, lib)
        self.assertEqual(m.chain_card(A, lib | {A: None, B: None}), r)
        self.assertAlmostEqual(r["card"]["tm_K"], material(A).tm_K)
        self.assertAlmostEqual(sum(r["weights"]), 1)
        self.assertEqual(r["nearest_n"], 10)
        self.assertFalse(r["admitted"])
        self.assertTrue(m.chain_card(chain(18), lib)["extrapolated"])
        for key in (chain(20), chain(11), "CC(C)CCCCCCO", "C1CCCCCCC1O", "C"*22+"O"):
            with self.assertRaises(m.DomainError):
                m.chain_card(key, lib)

    def test_invariant_tie_and_swap(self):
        t, x = m.invariant(CARDS)
        self.assertAlmostEqual(t, m.binary(CARDS, x))
        self.assertAlmostEqual(t, m.binary(CARDS[::-1], 1-x))
        self.assertGreater(m.binary(CARDS, x+.01), t)
        self.assertGreater(m.binary(CARDS, x-.01), t)

    def test_calorimetry_preserves_phase_and_holds_out_target(self):
        keys = (chain(10), A, "C"*14+"O", chain(14))
        library = {k: material(k) for k in keys}
        scan = m.Scan(A, B, .85, "p")
        refs = [m.Scan(chain(10), B, .9, "p", 200), m.Scan(A, B, .85, "p", 22),
                m.Scan(chain(14), B, .1, "p", 1), m.Scan(chain(14), B, .8, "other", 9)]
        raw = m.calorimetry(scan, library)
        result = m.calorimetry(scan, library, refs)
        self.assertEqual(result["analogue_count"], 1)
        self.assertEqual(result["last_K"], raw["last_K"])
        self.assertNotEqual(result["estimate_J_g"], raw["estimate_J_g"])
        self.assertEqual(m.calorimetry(scan, library, refs[1:]), raw)
        self.assertIsNone(raw["transferred_J_g"])
        with self.assertRaises(m.DomainError):
            m.calorimetry(refs[1], library)

    def test_pressure_selection_and_exclusion(self):
        anchors = {"A": [317., 322.], "B": [310., 314.], "C": [315., 320.]}
        cards = dict(zip("ABC", CARDS+[CARDS[0]]))
        other = [("A", "C", .5, 310, 315), ("B", "C", .3, 302, 307)]
        def predict(p, reports, family="fatty_alcohol"):
            return m.pressure(CARDS, ("A", "B"), .7, p, anchors, family=family,
                              reporters=reports, family_cards=cards)
        r = predict(60, other)
        self.assertEqual(r, predict(60, other[::-1]+[("B","A",.3,100,2000)]))
        self.assertEqual(r["estimate_K"], r["pooled_K"])
        self.assertEqual(predict(60, other, "ethyl_ester")["estimate_K"], r["component_K"])
        self.assertIsNone(predict(60, [])["challenger_K"])
        self.assertIsNone(predict(60, [])["reporter_K"])
        for v in ("estimate_K", "challenger_K", "component_K", "reporter_K"):
            self.assertAlmostEqual(predict(.1, other)[v], r["ambient_K"])
        with self.assertRaises(m.DomainError):
            predict(81, other)
        with self.assertRaises(m.DomainError):
            predict(50, other, "unknown")
        with self.assertRaises(m.DomainError):
            predict(30, other*2)

    def test_pair_balanced_minimum(self):
        rows = [(1, .5, 1.), (2, -.8, -1.), (3, -.1, 3.), (3, .3, -.1)]
        def loss(w):
            return sum(abs(a-w*b)/(2 if i == 3 else 1) for i, a, b in rows)
        optimum = m._loss_weight(rows)
        self.assertEqual(optimum, m._loss_weight(rows+rows[2:]))
        self.assertLessEqual(loss(optimum), min(loss(i/100) for i in range(101))+1e-12)
        self.assertEqual(m._loss_weight([(1, .8, 1.), (2, .2, 1.)]), .2)


class Protocol(unittest.TestCase):
    def test_exchange_exact_limits_and_subdivision(self):
        original = h.exchange(GRAMS, 0., 100)
        self.assertEqual(original["mixed_g"], GRAMS)
        self.assertIsNone(original["half_s"])
        for k in (1e-9, .1, 30.):
            g = [[2., 43.], [43., 14.]]
            a = h.exchange(g, k, 50)
            b = h.exchange(h.exchange(g, k, 20)["mixed_g"], k, 30)
            for i, row in enumerate(a["mixed_g"]):
                self.assertAlmostEqual(sum(row), sum(g[i]))
                self.assertAlmostEqual(row[0], b["mixed_g"][i][0])
            self.assertAlmostEqual(sum(r[0] for r in a["mixed_g"]), 45.)

    def test_uniform_bound_against_fourier_series(self):
        for t in (1., 15., 60., 120.):
            r = h.lamella(GRAMS, 6e-11, 1e-4, t, (.33, .47))
            for i in range(101):
                delta = sum(2*(.08-.8)/(n*pi) * sin(n*pi/2) * cos(i*n*pi/100) *
                            exp(-n*n*pi*pi*6e-11*t/1e-8) for n in range(1, 71))
                self.assertLessEqual(abs(delta), r["deviation_bound"]+1e-12)
            self.assertAlmostEqual(100*r["sufficient_s"],
                                   h.lamella(GRAMS, 6e-11, .001, t, (.33, .47))["sufficient_s"])
        with self.assertRaises(m.DomainError):
            h.lamella(GRAMS, 6e-11, 1e-4, 10, (.15, .38))

    def test_diffusion_scaling(self):
        d = h.diffusion(310., .01, 3e-10, 900, 1e-4, .001)
        e = h.diffusion(310., .02, 3e-10, 900, 1e-4, .002)
        self.assertAlmostEqual(d["exchange_g_s"] / e["exchange_g_s"], 4.)

    def test_censoring(self):
        trials = [dict(specimen="first", seconds=15, event=True), dict(specimen="second", seconds=85, event=False)]
        self.assertEqual(h.induction(trials)["hazard_per_s"], .01)
        trials[0]["event"] = False
        self.assertIsNone(h.induction(trials)["hazard_per_s"])
        self.assertAlmostEqual(exp(-100*h.induction(trials)["zero_event_upper95_per_s"]), .05)
        with self.assertRaises(m.DomainError):
            h.induction(trials*2)

    def test_read_lag_and_false_clear(self):
        cold = trial(hazards_per_s=[0,0])["readout"]
        self.assertEqual(cold["both_clear"], [1., 1.])
        self.assertEqual(cold["both_visible_then_clear"], [0., 0.])
        short = trial(exchange_g_s=10, read_s=1)
        long = trial(exchange_g_s=10, read_s=120)
        self.assertLess(short["readout"]["both_visible_then_clear"][1], long["readout"]["both_visible_then_clear"][0])
        self.assertIn("refusal", trial(optics=None)["readout"])
        for changes in (dict(hot_K=310), dict(cold_K=304), dict(growth_s=0),
                        dict(read_s=float("nan")), dict(hazards_per_s=None), dict(source="")):
            with self.assertRaises(m.DomainError):
                trial(**changes)

    def test_survival_formula_vs_first_arrival_quadrature(self):
        # Directly integrate the event, including an atom of no nucleation by the end.
        for eq, read in itertools.product((0., .15, .6), (0., 2., 25.)):
            r = h._visibility(eq, 60., .03, 20., read, 10., .12, .7, .03)
            for cut, expected in zip((.67, .73), r):
                def visible(t):
                    f = 1-exp(-(60-t)/20)
                    f -= max(f-eq, 0.)*(1-exp(-read/10))
                    return .12**f <= cut
                p = sum(.03*exp(-.03*(i+.5)/100)/100 for i in range(6000) if visible((i+.5)/100))
                self.assertAlmostEqual(p, expected, delta=.00016)

    def test_unknown_dependence(self):
        lo, hi = h.joint_both([(.7,.85), (.6,.95)])
        self.assertAlmostEqual(lo, .3)
        self.assertEqual(hi, .85)

    def test_paired_photos_and_ambiguity(self):
        def counts(s):
            return dict(dark=10, clear=110, sample=s, error_counts=1)
        dark, bright, uncertain = [counts(s) for s in (20, 108, 80)]
        self.assertEqual(h.read_photos([dark]*2, [bright]*2, .7, "example")["pattern"], "both cleared")
        for cold in ([bright]*2, [dark, uncertain]):
            self.assertEqual(h.read_photos(cold, [bright]*2, .7, "example")["pattern"], "unresolved")
        with self.assertRaises(m.DomainError):
            h.transmission(10, 12, 11, 1)

    def test_scan_order_and_span(self):
        r = scan_cycle([25,27,29], [24,22,19], 20, 40, 1, "scan")
        self.assertFalse(r["covers_both_ends"])
        self.assertEqual(r["peak_gap_K"], 5)
        with self.assertRaises(m.DomainError):
            scan_cycle([25,27,29], [19,22,24], 20, 40, 1, "scan")

    def test_cli_failures_and_replay(self):
        def invoke(payload):
            p = subprocess.run([sys.executable, "-IB", str(Path(__file__).with_name("thermal.py")), "-"],
                               input=payload, text=True, capture_output=True, timeout=10)
            self.assertFalse(p.stderr)
            return p.returncode, json.loads(p.stdout)
        q = dict(operation="exchange", inputs=dict(grams=GRAMS, hold_s=1., exchange_g_s=1.))
        self.assertEqual(invoke(json.dumps(q)), (0, estimate(q)))
        for text in ('{}', '{"operation":"chain","operation":"heat"}', '[]', 'oops',
                     json.dumps(q | {"inputs": q["inputs"] | dict(hold_s=True)})):
            status, refusal = invoke(text)
            self.assertEqual(status, 2)
            self.assertTrue(refusal["refusal"].startswith("FCHEM-"))
            self.assertTrue(refusal["fix"])
            self.assertFalse(refusal["admitted"])


if __name__ == "__main__":
    unittest.main()
