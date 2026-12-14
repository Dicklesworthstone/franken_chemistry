"""Deterministic tests of conditional estimates, independent of quarantined research inputs."""
import itertools
import json
from copy import deepcopy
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
NOTEBOOK = Path(__file__).resolve().parents[2] / "lab-notebook" / "thermal-memory"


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

    def test_missing_target_predictions_use_explicit_basis(self):
        library = {chain(n): vars(material(chain(n))) for n in [8, 10, 14, 16]}
        partner = material(B)
        target = material(A)
        w = target.g_mol / (target.g_mol + partner.g_mol)
        inputs = dict(library=library, smiles=A, partner_smiles=B, partner=vars(partner),
                      target_fractions=[0., w, 1.], basis="mass")
        def run(**changes):
            return estimate(dict(operation="mixture", inputs=inputs | changes))
        mass = run()
        mole = run(basis="mole", target_fractions=[0., .5, 1.])
        self.assertAlmostEqual(mass["target_x"][1], .5)
        for tag in ("card", "nearest"):
            predicted = mass["curves"][tag]
            pure = m.Solid(**mass["pure"][tag])
            for a,b in zip(predicted["liquidus_K"], mole["curves"][tag]["liquidus_K"], strict=True):
                self.assertAlmostEqual(a,b)
            self.assertAlmostEqual(predicted["liquidus_K"][0], partner.tm_K)
            self.assertAlmostEqual(predicted["liquidus_K"][-1], pure.tm_K)
            self.assertAlmostEqual(m.binary([pure,partner], predicted["eutectic_target_x"]),
                                   predicted["eutectic_K"])
        for changes in (dict(partner_smiles=A), dict(partner_smiles="CC(C)CCO"),
                        dict(library=library | {A:vars(target)}), dict(partner=vars(target)),
                        dict(basis="percent"), dict(target_fractions=[True]), dict(target_fractions=[])):
            with self.assertRaises(m.DomainError):
                run(**changes)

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

    def test_tied_last_solid_has_no_branch_specific_transfer(self):
        library = {key: material(key) for key in (A, B, chain(10))}
        _, x = m.invariant([library[A], library[B]])
        w = x*library[A].g_mol / (x*library[A].g_mol + (1-x)*library[B].g_mol)
        for dw in (0, -1e-12, 1e-12):
            for ref_w in (.1, .9):
                result = m.calorimetry(m.Scan(A, B, w+dw, "p"), library,
                                       [m.Scan(chain(10), B, ref_w, "p", 180)])
                self.assertEqual(result["branch"], "eutectic")
                self.assertIsNone(result["transferred_J_g"])
                self.assertEqual(result["estimate_J_g"], result["ideal_J_g"])

    def test_pair_balanced_minimum(self):
        rows = [(1, .5, 1.), (2, -.8, -1.), (3, -.1, 3.), (3, .3, -.1)]
        def loss(w):
            return sum(abs(a-w*b)/(2 if i == 3 else 1) for i, a, b in rows)
        optimum = m._loss_weight(rows)
        self.assertEqual(optimum, m._loss_weight(rows+rows[2:]))
        self.assertLessEqual(loss(optimum), min(loss(i/100) for i in range(101))+1e-12)
        self.assertEqual(m._loss_weight([(1, .8, 1.), (2, .2, 1.)]), .2)


class Protocol(unittest.TestCase):
    def test_zero_error_assays_and_shared_rate(self):
        for grams in ([[2,43],[43,14]], [[3.796,45.651],[40.201,10.352]], GRAMS):
            for k in (0, .01, .2, 1):
                feed = h.exchange(grams, k, 60)["mixed_g"]
                obs = [a/(a+b) for a,b in feed]
                r = h.infer_exchange(grams, 60, obs, [0.,0.], "simulated")
                self.assertLessEqual(r["lower_g_s"], k)
                self.assertGreaterEqual(r["upper_g_s"], k)
                self.assertLess(r["upper_g_s"] - r["lower_g_s"], 1e-12)
                with self.assertRaises(m.DomainError):
                    h.infer_exchange(grams, 60, [obs[0]+1e-10, obs[1]], [0.,0.], "inconsistent")

    def test_trace_balance_and_swapped_chemicals(self):
        grams = [[1e6,1e-6],[1e5,2e-6]]
        for k in (0, 1e5, 1e6):
            r = h.exchange(grams, k, 20)
            s = h.exchange([row[::-1] for row in grams], k, 20)
            self.assertEqual(r["mixed_g"], [row[::-1] for row in s["mixed_g"]])
            for before, after in zip(zip(*grams), zip(*r["mixed_g"])):
                self.assertAlmostEqual(sum(after)/sum(before), 1., places=14)
        for k in (1e-310, 5e-324):
            with self.assertRaises(m.DomainError):
                h.exchange(GRAMS, k, 60)

    def test_contact_window_needs_both_cells(self):
        # Equal masses and asymptote .44. A enters at 50% progress, B at 75%.
        window = [.26,.53]
        k = log(4)/(.04*60)
        for scale, expected in ((.9,"outside"), (1,"unresolved"), (1.1,"inside")):
            r = h.exchange(GRAMS, k*scale, 60, window)
            contact = r["contact"]
            self.assertEqual(contact["status"], expected)
            self.assertAlmostEqual(contact["entry_g_s"], k)
            self.assertAlmostEqual(contact["entry_progress_by_cell"][0], .5)
            self.assertAlmostEqual(contact["entry_progress_by_cell"][1], .75)
            obs = [a/(a+b) for a,b in r["mixed_g"]]
            assay = h.infer_exchange(GRAMS, 60, obs, [.0001]*2, "test", window)
            self.assertEqual(assay["contact"]["status"], expected)
        self.assertIsNone(h.exchange(GRAMS, 1., 0., window)["contact"]["entry_g_s"])
        with self.assertRaises(m.DomainError):
            h.exchange(GRAMS, k, 60, [.55,.7])

    def test_layers_already_inside_need_no_mixing(self):
        initial = h.lamella(GRAMS, 1e-10, .1, 0., [.26,.53])
        self.assertFalse(initial["inside_window"])
        self.assertAlmostEqual(initial["deviation_bound"], .36)
        self.assertEqual(initial["sufficient_thickness_m"], 0.)
        for grams in (GRAMS, [[4.,6.],[40.,60.]], [[4.,6.],[1.,1.]]):
            window = [.07,.81]
            layer = h.lamella(grams, 1e-10, .1, 0., window)
            self.assertTrue(layer["inside_window"])
            self.assertIsNone(layer["sufficient_thickness_m"])
            self.assertEqual(layer["sufficient_s"], 0.)
            contact = h.exchange(grams, 0., 0., window)["contact"]
            self.assertTrue(contact["already_inside"])
            self.assertEqual(contact["status"], "inside")

    def test_inverse_requires_common_progress_and_keeps_unbounded_rate(self):
        grams = [[2., 43.], [43., 14.]]
        for k in (.01, .2, .8):
            feed = h.exchange(grams, k, 60)["mixed_g"]
            obs = [g/sum((g, b)) for g, b in feed]
            r = h.infer_exchange(grams, 60, obs, [.0001]*2, "test")
            self.assertLess(r["lower_g_s"], k)
            self.assertGreater(r["upper_g_s"], k)
        r = h.infer_exchange(GRAMS, 30, [.44,.44], [.001,.001], "test")
        self.assertIsNone(r["upper_g_s"])
        with self.assertRaises(m.DomainError):
            h.infer_exchange(GRAMS, 60, [.3,.8], [.001,.001], "test")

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
        for p in (.1, .2, .7, 1e-18):
            self.assertEqual(h.joint_both([(p,p),(1.,1.)]), [p,p])

    def test_paired_photos_and_ambiguity(self):
        def counts(s):
            return dict(dark=10, clear=110, sample=s, error_counts=1)
        dark, bright, uncertain = [counts(s) for s in (20, 108, 80)]
        self.assertEqual(h.read_photos([dark]*2, [bright]*2, .7, "example")["pattern"], "both cleared")
        for cold in ([bright]*2, [dark, uncertain]):
            self.assertEqual(h.read_photos(cold, [bright]*2, .7, "example")["pattern"], "unresolved")
        with self.assertRaises(m.DomainError):
            h.transmission(10, 12, 11, 1)

    def test_detector_offset_and_clipped_intervals(self):
        d = 1e12 - 1
        span = 2**-12
        self.assertEqual(h.transmission(d, d+span, d+span/2, .45*span),
                         h.transmission(0., span, span/2, .45*span))
        for sample in range(8, 113):
            vertices = [(s-d)/(c-d) for d,c,s in itertools.product((9,11),(109,111),(sample-1,sample+1))]
            actual = h.transmission(10, 110, sample, 1)
            self.assertAlmostEqual(actual["lower"], max(0., min(vertices)))
            self.assertAlmostEqual(actual["upper"], min(1., max(vertices)))
        for sample in (7,113):
            with self.assertRaises(m.DomainError):
                h.transmission(10, 110, sample, 1)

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
                     json.dumps(q | {"inputs": q["inputs"] | dict(exchange_g_s=1e-310)}),
                     '{"operation":"exchange","inputs":{"grams":[[1,1],[1,1]],"hold_s":1e999,"exchange_g_s":0}}',
                     json.dumps(q | {"inputs": q["inputs"] | dict(hold_s=True)})):
            status, refusal = invoke(text)
            self.assertEqual(status, 2)
            self.assertTrue(refusal["refusal"].startswith("FCHEM-"))
            self.assertTrue(refusal["fix"])
            self.assertFalse(refusal["admitted"])


class Challenges(unittest.TestCase):
    def test_fragment_counts_units_and_offset(self):
        acid = m.fragments(chain(8))
        self.assertEqual(acid["methylenes"], 6)
        self.assertAlmostEqual(acid["card"]["tm_K"], 122.5-5.1+6*11.27+155.5)
        self.assertAlmostEqual(acid["card"]["fusion_J_mol"], 26619.)
        self.assertEqual(m.fragments(B)["methylenes"], 13)
        anchor = dict(smiles=A, card=vars(CARDS[0]))
        q = estimate(dict(operation="fragments", inputs=dict(smiles=chain(10), anchor=anchor)))
        self.assertEqual(q["card"]["fusion_J_mol"], 28820.)
        self.assertAlmostEqual(q["card"]["tm_K"], 295.46)
        self.assertFalse(q["admitted"])
        for key in (A, B, chain(18), chain(9)):
            with self.assertRaises(m.DomainError):
                m.fragments(key, anchor)
        with self.assertRaises(m.DomainError):
            m.fragments(chain(8), dict(anchor, card=vars(CARDS[1])))

    def test_pair_melting_substitution_and_reversal(self):
        args = dict(pair=[chain(8), "C"*10+"O"], target_x=[0., .2, 1.], melting_K=[290., 281.])
        def run(**kwargs):
            return estimate(dict(operation="fragment_pair", inputs=args | kwargs))
        f = run()
        self.assertEqual(f["liquidus_K"][::2], [281., 290.])
        self.assertNotEqual(f["liquidus_K"], run(melting_K=None)["liquidus_K"])
        g = run(pair=args["pair"][::-1], melting_K=[281., 290.], target_x=[1., .8, 0.])
        self.assertAlmostEqual(f["liquidus_K"][1], g["liquidus_K"][1])
        self.assertAlmostEqual(f["eutectic_x_first"] + g["eutectic_x_first"], 1.)
        for bad in (dict(melting_K=[290., True]), dict(target_x=[-1]), dict(pair=[A, A]),
                    dict(anchors=[dict(smiles=args["pair"][1], card=vars(CARDS[0])), None])):
            with self.assertRaises(m.DomainError):
                run(**bad)

    def test_log_pool_matches_analytic_increment_and_omissions(self):
        anchors = {"a": [310., 315.], "b": [300., 304.], "c": [320., 322.]}
        def predict(p, **kwargs):
            return m.pressure(CARDS, ("a","b"), .6, p, anchors, family="fatty_alcohol", **kwargs)
        for p in (.1, 20., 60., 80.):
            q = predict(p, extrapolation="log_pool")
            increments = {k: t*((u/t)**((p-.1)/19.9)-1) for k, (t,u) in anchors.items()}
            self.assertAlmostEqual(q["estimate_K"], q["ambient_K"]+sum(increments.values())/3)
            for k, v in q["omitted_shift_anchor_K"].items():
                self.assertAlmostEqual(v, q["ambient_K"]+(sum(increments.values())-increments[k])/2)
            default = predict(p)
            self.assertEqual(default["estimate_K"], q["pooled_K"])
            if p <= 20:
                self.assertAlmostEqual(q["estimate_K"], q["pooled_K"])
            else:
                self.assertGreater(q["estimate_K"], q["pooled_K"])
        with self.assertRaises(m.DomainError):
            predict(60, extrapolation="fit")

    def test_delay_removes_only_liquid_contact_time(self):
        f = trial(exchange_g_s=.8, delay_s=20, acid_window=[.30, .48])
        g = trial(exchange_g_s=.8, hot_s=40, acid_window=[.30, .48])
        self.assertEqual(f["exchange"], dict(g["exchange"], delay_s=20, contact_s=40))
        self.assertEqual(f["readout"], g["readout"])
        self.assertEqual(trial(exchange_g_s=1, delay_s=60)["exchange"]["progress"], 0)
        for t in (-.1, 61, True, float("nan")):
            with self.assertRaises(m.DomainError):
                trial(delay_s=t)

    def test_rebalanced_loads_and_boundaries(self):
        win = [.29, .47]
        for rows in (GRAMS, GRAMS[::-1]):
            d = h.rebalance(rows, win, 60)
            for method in ("simultaneous", "centered"):
                load = d[method]
                self.assertAlmostEqual(sum(map(sum, load["grams"])), 100)
                for old, new in zip(rows, load["grams"]):
                    self.assertAlmostEqual(old[0]/sum(old), new[0]/sum(new))
                c = load["contact"]
                if method == "simultaneous":
                    a, b = c["entry_progress_by_cell"]
                    self.assertAlmostEqual(a, b)
                else:
                    self.assertAlmostEqual(c["pooled_acid_fraction"], .38)
                for scale, status in ((.999, "outside"), (1, "unresolved"), (1.001, "inside")):
                    r = h.exchange(load["grams"], scale*c["entry_g_s"], 60, win)
                    self.assertEqual(r["contact"]["status"], status)
        for win in ([0., .46], [.3,.3], [.4,.2], [.3, .96]):
            with self.assertRaises(m.DomainError):
                h.rebalance(GRAMS, win, 60)

    def test_recovery_interval_with_and_without_inventory_closure(self):
        def assay(y, d=0., e=0.):
            return dict(fraction=y, error=e, unrecovered_g=d)
        def status(a, b, inventory=0.):
            return h.assay_window(GRAMS, [.3,.48], [a,b], inventory, "test")["status"]
        self.assertEqual(status(None, assay(.44)), "inside")
        self.assertEqual(status(assay(.44), None), "inside")
        self.assertEqual(status(None, assay(.44), 5), "unresolved")
        self.assertEqual(status(None, assay(.48)), "unresolved")
        self.assertEqual(status(None, assay(.479)), "inside")
        self.assertEqual(status(None, assay(.479, .1)), "unresolved")
        self.assertEqual(status(None, assay(.31)), "outside")  # A must exceed upper bound.
        with self.assertRaises(m.DomainError):
            status(assay(.31), assay(.31))
        for bad in (None, assay(True), assay(.4,50.), assay(.4,-1.), assay(.5, e=-.01)):
            with self.assertRaises(m.DomainError):
                status(None, bad)
        # Either mean separately could lie in the window, but their fixed sum cannot.
        self.assertEqual(h.assay_window(GRAMS, [.2,.4], [None,assay(.5, e=.5)], 0, "test")["status"],
                         "outside")

    def test_delay_and_assay_errors_can_defeat_nominal_entry(self):
        win = [.29288489563968445, .47583615242639216]
        feeds = [[3.796,45.651],[40.201,10.352]]
        grams = h.rebalance(feeds, win, 60)["simultaneous"]["grams"]
        mix = h.exchange(grams, .91, 40, win)
        self.assertEqual(mix["contact"]["status"], "inside")
        true = [a/(a+b) for a, b in mix["mixed_g"]]
        # Errors point away from the window center. The uncertainty of each reading
        # must also be propagated when the observed fraction differs from truth.
        readings = [dict(fraction=w+d, error=.005, unrecovered_g=0.) for w,d in zip(true, [-.005,.005])]
        for err, decision in ((.18, "inside"), (.19, "unresolved")):
            result = h.assay_window(grams, win, readings, err, "counterexample")
            self.assertEqual(result["status"], decision)

    def test_no_false_decisions_on_feasible_splits(self):
        for i, loss, error in itertools.product(range(1, 88), (0, .2, 3), (0, .001)):
            acid = .5*i
            for missing in (max(0., acid-(50-loss)), min(loss, acid)):
                fraction = (acid-missing)/(50-loss)
                value = dict(fraction=fraction, error=error, unrecovered_g=loss)
                r = h.assay_window(GRAMS, [.3,.48], [None,value], 0, "synthetic")
                truth = [(44-acid)/50, acid/50]
                for x, (a,b) in zip(truth, r["acid_fractions"]):
                    self.assertLessEqual(a, x)
                    self.assertLessEqual(x, b)
                if r["status"] != "unresolved":
                    self.assertEqual(r["status"] == "inside", all(.3 < x < .48 for x in truth))


class CompilerIntegration(unittest.TestCase):
    def setUp(self):
        self.split = json.loads((NOTEBOOK / "extension/split-report.json").read_bytes())
        self.pair = json.loads((NOTEBOOK / "routes.json").read_bytes())["split"]["species"]
        self.inputs = dict(recipe=self.split, packages=["A","B"], pair=self.pair)
        self.grams = [[3.796,45.651],[40.201,10.352]]

    def test_recipe_order_and_all_consumers(self):
        self.split["slots"].reverse()
        for op, extra in (
            ("exchange", dict(hold_s=60, exchange_g_s=.4)),
            ("rebalance", dict(hold_s=60, acid_window=[.3,.47])),
            ("assay_window", dict(assays=[None, dict(fraction=.42, error=.001, unrecovered_g=.1)],
                                  acid_window=[.3,.47], inventory_error_g=.2, source="test")),
            ("infer_exchange", dict(hold_s=100, acid_fractions=[.19,.68],
                                    absolute_errors=[.01,.01], source="example")),
            ("lamella", dict(diffusivity_m2_s=6e-11, thickness_m=1e-4, hold_s=60, acid_window=[.3,.47])),
            ("history", dict(library={k:vars(v) for k,v in zip(self.pair,CARDS)}, hot_K=321, hot_s=60,
                             exchange_g_s=1., cold_K=288, cold_s=120, read_K=305, read_s=60,
                             hazards_per_s=[.02,.02], growth_s=30, melt_s=10, source="illustrative", optics=OPTICS))
        ):
            with self.subTest(op=op):
                r = estimate(dict(operation=op, inputs=self.inputs | extra))
                command = r.pop("command")
                self.assertEqual(command["grams"], self.grams)
                self.assertEqual(command["candidate_design_id"], self.split["candidate_design_id"])
                plain = dict(extra, grams=self.grams)
                if op == "history":
                    plain["pair"] = self.pair
                self.assertEqual(r, estimate(dict(operation=op, inputs=plain)))
                self.assertFalse(r["admitted"])
        swapped = dict(self.inputs, pair=self.pair[::-1], packages=["B","A"], hold_s=60, exchange_g_s=0)
        self.assertEqual(estimate(dict(operation="exchange", inputs=swapped))["mixed_g"],
                         [row[::-1] for row in self.grams[::-1]])

    def test_partial_contact_and_assay_precision(self):
        assumptions = json.loads((NOTEBOOK / "extension/witness.json").read_bytes())
        inputs = dict(self.inputs, hold_s=60, acid_window=assumptions["acid_mass_window"])
        for k, expected in ((.4, "outside"), (.95, "outside"), (.96, "inside"), (1., "inside")):
            r = estimate(dict(operation="exchange", inputs=dict(inputs, exchange_g_s=k)))
            self.assertEqual(r["contact"]["status"], expected)
            self.assertAlmostEqual(r["contact"]["entry_g_s"], .955317, places=6)
        for error, expected in ((.005, "unresolved"), (.001, "inside")):
            r = estimate(dict(operation="infer_exchange", inputs=dict(inputs, acid_fractions=[.407,.472],
                              absolute_errors=[error]*2, source="illustrative")))
            self.assertEqual(r["contact"]["status"], expected)

    def test_reject_pooled_or_inconsistent_recipe(self):
        for change in (lambda r: r.update(grams=self.grams),
                       lambda r: r.update(packages=["A","A"]),
                       lambda r: r.update(pair=r["pair"][:1]*2),
                       lambda r: r["recipe"]["bases"]["feed"].update(total="101"),
                       lambda r: r["recipe"]["slots"][2]["ingredient"].update(
                           reference=r["recipe"]["slots"][1]["ingredient"]["reference"]),
                       lambda r: r["recipe"]["route"].update(operation_count=3, operations=[
                           *r["recipe"]["route"]["operations"], dict(kind="mix",label="mix",inputs=["A","B"])])):
            inputs = deepcopy(self.inputs)
            change(inputs)
            with self.subTest(change=change), self.assertRaises(ValueError):
                estimate(dict(operation="exchange", inputs=dict(inputs, hold_s=1, exchange_g_s=0)))


if __name__ == "__main__":
    unittest.main()
