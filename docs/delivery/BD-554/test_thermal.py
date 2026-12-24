"""Deterministic tests of conditional estimates, independent of quarantined research inputs."""
import itertools
import json
from copy import deepcopy
from fractions import Fraction
from math import cos, exp, log, nextafter, pi, sin
from pathlib import Path
from random import Random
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

    def test_contact_rate_near_pool_uses_the_remaining_concentration_gap(self):
        # Equal 8 g cells, w_B(t) = 1/2 + (3/8) exp(-kt/4).
        # Rounding the crossing progress first would lose about 1.4e-8 g/s.
        hi = .5 + 1e-9
        k = log(.375/(hi-.5))
        output = h.exchange([[1.,7.],[7.,1.]], k, 4, [.2,hi])
        self.assertAlmostEqual(output["contact"]["entry_g_s"], k, places=12)
        self.assertEqual(output["contact"]["status"], "unresolved")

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

    def test_recovered_series_keeps_the_true_rate_under_selective_loss(self):
        # Acid in the missing residue ranges from none to the whole missing mass.
        for grams in ([[3.796,45.651], [40.201,10.352]], [[40.201,10.352], [3.796,45.651]]):
            for k in (0., .01, .25, 1., 4.):
                trials = {}
                for i, t in enumerate((5, 20, 60, 200)):
                    mixed = h.exchange(grams, k, t)["mixed_g"]
                    assays = []
                    for j, (a, b) in enumerate(mixed):
                        residue = .03 if i % 2 == j else 0
                        assays.append(dict(fraction=(a-residue)/(a+b-.03), error=0, unrecovered_g=.03))
                    if i < 2:
                        assays[i] = None
                    trials[str(t)] = dict(liquid_s=[t-.2,t+.3], assays=assays)
                result = h.exchange_series(grams, trials)
                self.assertEqual(result["status"], "compatible")
                lo, hi = result["common_g_s"]
                self.assertLessEqual(lo, k)
                self.assertGreaterEqual(hi, k)
                self.assertLess(hi-lo, .5)
                self.assertEqual(result, h.exchange_series(grams, dict(reversed(trials.items()))))

    def test_time_uncertainty_can_explain_an_apparent_rate_change(self):
        def sample(t, times):
            rows = h.exchange(GRAMS, .7, t)["mixed_g"]
            return dict(liquid_s=times, assays=[dict(fraction=a/(a+b), error=.001, unrecovered_g=0)
                                                for a,b in rows])
        trials = dict(early=sample(20, [20,20]), late=sample(40, [60,60]))
        result = h.exchange_series(GRAMS, trials)
        self.assertEqual(result["status"], "incompatible")
        self.assertIsNone(result["common_g_s"])
        self.assertEqual([result["lower_source"], result["upper_source"]], ["early", "late"])
        trials["late"]["liquid_s"] = [40,60]
        lo, hi = h.exchange_series(GRAMS, trials)["common_g_s"]
        self.assertLess(lo, .7)
        self.assertGreater(hi, .7)

    def test_pooled_limit_and_bad_series(self):
        pooled = dict(fraction=.44, error=.001, unrecovered_g=0)
        trial = dict(liquid_s=[19,21], assays=[None, pooled])
        result = h.exchange_series(GRAMS, {"only":trial})
        self.assertGreater(result["common_g_s"][0], 0.)
        self.assertIsNone(result["common_g_s"][1])
        self.assertIsNone(result["upper_source"])
        for args in (dict(liquid_s=[0,21]), dict(liquid_s=[21,19]), dict(liquid_s=[True,20]),
                     dict(assays=[None,None]), dict(inventory_error_g=1),
                     dict(assays=[dict(pooled, fraction=.01), None])):
            with self.assertRaisesRegex(m.DomainError, "bad"):
                h.exchange_series(GRAMS, {"bad":dict(trial, **args)})

    def test_support_inverse_distinguishes_a_limit_from_a_replay(self):
        def run(readings, assay, other=None):
            boxes = {k: (n, n) for k, n in zip("abcd", readings, strict=True)}
            record = {"liquid_s": [10, 10], "assays": [assay, other]}
            support = {"one": (boxes, (1, 1), (0, 0))}
            return h.exchange_series_support(["ab", "cd"], support, {"one": record})

        def reading(y, error=0):
            return {"fraction": y, "error": error, "unrecovered_g": 0}

        # H = 5 g. At 50% progress the unique exact rate is ln(2)/2,
        # which the decimal replay cannot represent.
        for start, y in (((2, 8, 8, 2), .35), ((8, 2, 2, 8), .65)):
            result = run(start, reading(y))
            lo, hi = result["outer_common_g_s"]
            self.assertLessEqual(lo, log(2)/2)
            self.assertGreaterEqual(hi, log(2)/2)
            self.assertLess(hi-lo, 1e-12)
            self.assertEqual(result["status"], "unresolved")
            self.assertIsNone(result["witness"])
            self.assertIsNone(result["trials"]["one"]["necessary_max_liquid_s"])
            relaxed = run(start, reading(y, .0001))
            self.assertEqual(relaxed["status"], "witnessed")
            self.assertAlmostEqual(relaxed["witness"]["exchange_g_s"], log(2)/2, places=5)
        idle = run((2, 8, 8, 2), reading(.2), reading(.8))
        self.assertEqual(idle["witness"]["exchange_g_s"], 0)
        # An exactly pooled assay need not correspond to any finite rate.
        pooled = run((2, 8, 8, 2), reading(.5))
        self.assertIsNone(pooled["outer_common_g_s"][1])
        self.assertIsNone(pooled["witness"])
        identical = run((3, 7, 6, 14), reading(.3))
        self.assertEqual(identical["outer_common_g_s"], [0., None])
        self.assertEqual(identical["witness"]["exchange_g_s"], 0)
        with self.assertRaisesRegex(m.DomainError, "one: no finite exchange"):
            run((2, 8, 8, 2), reading(.65))
        with self.assertRaisesRegex(m.DomainError, "one: acid assays conflict"):
            run((2, 8, 8, 2), reading(.25), reading(.65))

    def test_rate_search_keeps_disconnected_options_and_closed_contacts(self):
        # The intersection of the convex hulls would give a false match.
        ranges = {"a": [(7, 9), (1, 3)], "b": [(4, 6)]}
        self.assertEqual(list(h._joint_selections(ranges)), [])
        self.assertEqual(list(h._joint_selections({"a": [(0, 0)], "b": []})), [])
        ranges["b"] = [(0, 1), (3, 7)]
        self.assertEqual([(lo, hi) for lo, hi, _ in h._joint_selections(ranges)], [(1, 1), (3, 3), (7, 7)])
        # With integer endpoints it suffices to compare endpoints and every
        # intervening half step. Include ties, nested ranges and shuffled lists.
        rng = Random(554012)
        for _ in range(160):
            options = {i: [tuple(sorted(rng.choices(range(11), k=2))) for _ in range(rng.randint(1, 4))]
                       for i in range(rng.randint(1, 5))}
            expected, actual = set(), set()
            for group in itertools.product(*options.values()):
                left, right = max(v[0] for v in group), min(v[1] for v in group)
                expected.update(range(2*left, 2*right+1))
            for lo, hi, chosen in list(h._joint_selections(options)):
                self.assertEqual(chosen.keys(), options.keys())
                for label, interval in chosen.items():
                    self.assertIn(interval, options[label])
                    self.assertTrue(interval[0] <= lo <= hi <= interval[1])
                actual.update(range(2*lo, 2*hi+1))
            self.assertEqual(expected, actual)
        # Exercise the maximum trial count without materializing 64**256 combinations.
        crowded = {i: [(j, j+1) for j in range(64)] for i in range(256)}
        self.assertEqual(next(h._joint_selections(crowded))[:2], (0, 1))

    def test_one_balance_must_use_the_same_scale_and_offset_for_every_replay(self):
        boxes = {k: (v, v) for k, v in zip("abcd", (2, 8, 8, 2), strict=True)}
        scales, offsets = (Fraction(4, 5), Fraction(6, 5)), (0, 0)
        supports = dict.fromkeys(("early", "late"), (boxes, scales, offsets))

        def at_scale(s):
            # Identical preparations and contact times cannot give these
            # distinct recoveries unless the scales are allowed to differ.
            a = {"fraction": .5-.3*exp(-1/s), "error": .0001, "unrecovered_g": 0}
            return {"liquid_s": [10, 10], "assays": [a, None]}

        trials = {"early": at_scale(.8), "late": at_scale(1.2)}
        independent = h.exchange_series_support(["ab", "cd"], supports, trials)
        self.assertFalse(independent["shared_calibration"])
        self.assertEqual(independent["status"], "witnessed")
        self.assertEqual({p["recipe_args"][1] for p in independent["witness"]["trials"].values()},
                         {"4/5", "6/5"})
        shared = h.exchange_series_support(["ab", "cd"], supports, trials, shared_calibration=True)
        self.assertTrue(shared["shared_calibration"])
        self.assertEqual(shared["status"], "unresolved")
        self.assertIsNone(shared["witness"])
        # Touching calibration intervals must admit their single common pair.
        supports["early"] = boxes, (scales[0], 1), (-1, 0)
        supports["late"] = boxes, (1, scales[1]), (0, 1)
        trials = dict.fromkeys(trials, at_scale(1))
        shared = h.exchange_series_support(["ab", "cd"], supports, trials, shared_calibration=True)
        for selection in shared["witness"]["trials"].values():
            self.assertEqual(selection["recipe_args"][1:3], ["1", "0"])
        for bad in ((boxes, (scales[1], 2), offsets), (boxes, scales, (1, 2))):
            with self.assertRaisesRegex(m.DomainError, "no common calibration"):
                h.exchange_series_support(["ab", "cd"], supports | {"late": bad}, trials, shared_calibration=True)

    def test_unrepresentable_selection_cannot_support_a_positive_replay(self):
        tiny = Fraction(1, 1 << 127)
        support = {"a": ({"a": (2+tiny, 2+tiny), "b": (8, 8), "c": (8, 8), "d": (2, 2)}, (1, 1), (0, 0))}
        assay = {"fraction": .35, "error": .0001, "unrecovered_g": 0}
        trials = {"a": {"liquid_s": [10, 10], "assays": [assay, None]}}
        result = h.exchange_series_support(["ab", "cd"], support, trials)
        self.assertEqual(result["status"], "unresolved")
        self.assertIsNone(result["witness"])
        self.assertLess(*result["outer_common_g_s"])

    def test_support_inverse_contains_independent_interior_feeds_and_loss_patterns(self):
        rng = Random(554011)
        boxes = {"a": (3, 5), "b": (43, 47), "c": (38, 42), "d": (9, 11)}
        scales = Fraction(99, 100), Fraction(101, 100)
        offsets = Fraction(-1, 10), Fraction(1, 10)
        replays = 0
        for i in range(32):
            order = ("ab", "cd") if i % 2 else ("cd", "ab")
            rate = [0, .02, .6, 2.5][i//2 % 4]
            trials, holds = {}, {}
            for j, label in enumerate(("first", "second", "third")):
                scale, offset = rng.uniform(.99, 1.01), rng.uniform(-.1, .1)
                masses = [[scale*rng.uniform(*boxes[name])+offset for name in cell] for cell in order]
                a, b = map(sum, masses)
                pool = sum(r[0] for r in masses)/(a+b)
                hold = holds[label] = rng.uniform(5, 95)
                decay = exp(-rate*hold*(1/a+1/b))
                assays = []
                for k, (mass, (acid, _)) in enumerate(zip((a, b), masses, strict=True)):
                    final = pool*mass + (acid-pool*mass)*decay
                    # Alternate losing pure acid or none of the acid. One or both cells measured.
                    lost = .04 if (k+i+j) % 2 else 0.
                    assays.append(None if k == j else {"fraction": (final-lost)/(mass-.04),
                                                         "error": 1e-10, "unrecovered_g": .04})
                trials[label] = {"assays": assays, "liquid_s": [hold-.01, hold+.03]}
            result = h.exchange_series_support(order, dict.fromkeys(trials, (boxes, scales, offsets)), trials)
            self.assertNotEqual(result["status"], "incompatible", i)
            lo, hi = result["outer_common_g_s"]
            self.assertLessEqual(lo, rate)
            self.assertTrue(hi is None or rate <= hi)
            for label, point in result["trials"].items():
                lo, hi = point["integrated_exchange_g"]
                self.assertLessEqual(lo, rate*holds[label])
                self.assertTrue(hi is None or rate*holds[label] <= hi)
                limit = point["necessary_max_liquid_s"]
                self.assertTrue(limit is None or holds[label] <= limit)
            if result["witness"] is None:
                self.assertEqual(result["status"], "unresolved")
                continue
            # Independently reconstruct the actual returned selections and
            # concentrations, which may differ from the original planted ones.
            witness = result["witness"]
            self.assertEqual(result["status"], "witnessed")
            self.assertEqual(witness["trials"].keys(), trials.keys())
            for label, selected in witness["trials"].items():
                args = selected["recipe_args"]
                s, v = map(Fraction, args[1:3])
                self.assertTrue(scales[0] <= s <= scales[1] and offsets[0] <= v <= offsets[1])
                readings = dict(zip(args[5::3], map(Fraction, args[6::3]), strict=True))
                self.assertTrue(all(lo <= readings[k] <= hi for k, (lo, hi) in boxes.items()))
                g = [[float(s*readings[k]+v) for k in cell] for cell in order]
                self.assertEqual(selected["grams"], g)
                t = selected["liquid_s"]
                early, late = trials[label]["liquid_s"]
                self.assertTrue(early <= t <= late)
                a, b = map(sum, g)
                mean = (g[0][0]+g[1][0])/(a+b)
                r = exp(-witness["exchange_g_s"]*t*(1/a+1/b))
                for cell, obs in zip(g, trials[label]["assays"], strict=True):
                    if obs is None:
                        continue
                    y, e, d = (obs[k] for k in ("fraction", "error", "unrecovered_g"))
                    final = cell[0]*r + sum(cell)*mean*(1-r)
                    self.assertGreaterEqual(final+1e-12, (sum(cell)-d)*(y-e))
                    self.assertLessEqual(final-1e-12, (sum(cell)-d)*(y+e)+d)
                replays += 1
        self.assertGreater(replays, 0)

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

    def test_detector_rounding_does_not_create_a_cold_witness(self):
        edge = dict(dark=0, clear=10**12, sample=7*10**11, error_counts=1e-6)
        bright = dict(edge, sample=10**12)
        result = h.read_photos([edge]*2, [bright]*2, .7, "threshold stress")
        self.assertEqual(result["cold"], ["ambiguous"]*2)
        self.assertEqual(result["pattern"], "unresolved")
        interval = result["transmission"]["cold"][0]
        self.assertLess(interval["lower"], Fraction(7, 10))
        self.assertGreater(interval["upper"], Fraction(7, 10))
        # The reference and blank still must be separable at full precision.
        with self.assertRaises(m.DomainError):
            h.transmission(0, 100, 50, 50)

    def test_scan_order_and_span(self):
        r = scan_cycle([25,27,29], [24,22,19], 20, 40, 1, "scan")
        self.assertFalse(r["covers_both_ends"])
        self.assertEqual(r["peak_gap_K"], 5)
        with self.assertRaises(m.DomainError):
            scan_cycle([25,27,29], [19,22,24], 20, 40, 1, "scan")

    def test_exchange_command_is_independent_of_phase_models(self):
        # Exercise the real entry point in a fresh interpreter without access to the
        # equilibrium solver. Compare the complete public report, including authority.
        script = str(Path(__file__).with_name("thermal.py"))
        request = dict(operation="exchange", inputs=dict(grams=GRAMS, hold_s=60, exchange_g_s=.96))
        start = ("import runpy, sys; sys.modules['thermal_equilibrium'] = None; "
                 "runpy.run_path(sys.argv.pop(1), run_name='__main__')")
        p = subprocess.run([sys.executable, "-IB", "-Werror", "-c", start, script, "-"],
                           input=json.dumps(request), text=True, capture_output=True, timeout=10)
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertFalse(p.stderr)
        self.assertEqual(json.loads(p.stdout), estimate(request))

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


class Readout(unittest.TestCase):
    def setUp(self):
        self.panel = m.mw["read"](m.HERE/"counted"/"readout.json")
        self.inputs = self.panel["inputs"]
        self.rows = self.inputs["specimens"]
        self.roles = dict(K41="intact", K17="opened", K68="pooled", K29="partial")

    def compare(self):
        blind = estimate(self.panel)
        reveal = dict(blind_sha256=blind["blind_sha256"], roles=self.roles)
        return estimate(dict(self.panel, inputs=dict(self.inputs, reveal=reveal)))["comparison"]

    def set_inventory(self, code, masses, acid, error, observations):
        row = self.rows[code]
        isolated = dict(zip(("A", "B"), masses, strict=True))
        row["inventory"] = {"isolated_g": isolated, "acid_g": acid, "inventory_error_g": error}
        for key, observation in zip(("A", "B"), observations, strict=True):
            row["cells"][key]["assay"] = observation

    def test_acid_spread_needs_the_inventory_even_when_every_cell_projection_overlaps(self):
        wide = {"fraction": .5, "error": .5, "unrecovered_g": 0}
        # Each cell individually permits .5. The combined fractions are .4
        # and .6, so no set of four fractions can have range below .2.
        for code, acid in (("K17", 8), ("K68", 12)):
            self.set_inventory(code, (10, 10), acid, 0, [wide, None])
        self.inputs["max_acid_spread"] = .19
        decision = self.compare()
        self.assertEqual(decision["thermal_optical_status"], "meets")
        spread = decision["acid_spread"]
        self.assertTrue(spread["tight"])
        self.assertEqual(spread["status"], "misses")
        self.assertEqual(spread["exact_bounds"], ["1/5", "1"])
        self.assertEqual(spread["lower_pair"], [{"code": k, "package": None} for k in ("K68", "K17")])
        self.assertEqual(spread["minimum_example"]["K17"]["acid_g"], ["4", "4"])
        self.assertEqual(spread["minimum_example"]["K68"]["acid_g"], ["6", "6"])
        self.inputs["max_acid_spread"] = .2
        self.assertEqual(self.compare()["acid_spread"]["status"], "unresolved")

    def test_acid_spread_uses_distinct_cells_and_keeps_missing_replicates(self):
        exact = {"fraction": .5, "error": 0, "unrecovered_g": 0}
        self.set_inventory("K17", (10, 10), 10, 5, [exact, None])
        self.set_inventory("K68", (10, 10), 10, 0, [exact, exact])
        # Only K17 B can vary from 0 to 1. It cannot occupy both ends at once.
        self.inputs["max_acid_spread"] = .5
        spread = self.compare()["acid_spread"]
        self.assertEqual(spread["status"], "unresolved")
        self.assertEqual(spread["exact_bounds"], ["0", "1/2"])
        self.inputs["max_acid_spread"] = .51
        self.assertEqual(self.compare()["acid_spread"]["status"], "meets")
        missing = deepcopy(self.rows["K68"])
        missing.update(source="other pooled control", inventory=None)
        for cell in missing["cells"].values():
            cell["assay"] = None
        self.rows["K92"] = missing
        self.roles["K92"] = "pooled"
        spread = self.compare()["acid_spread"]
        self.assertEqual(spread["unresolved_codes"], ["K92"])
        self.assertEqual(spread["status"], "unresolved")
        self.assertIsNone(spread["minimum_example"])
        self.assertFalse(spread["tight"])
        self.roles["K29"] = "opened"
        self.inputs["max_acid_spread"] = .003
        self.assertEqual(self.compare()["acid_spread"]["status"], "misses")

    def test_spread_is_order_and_mass_scale_invariant_and_respects_wider_losses(self):
        self.inputs["max_acid_spread"] = .003
        old = self.compare()["acid_spread"]
        self.inputs["specimens"] = dict(reversed(self.rows.items()))
        self.roles = dict(reversed(self.roles.items()))
        self.assertEqual(self.compare()["acid_spread"], old)
        for row in self.rows.values():
            inv = row["inventory"]
            inv["isolated_g"] = {k: round(v*1000) for k, v in inv["isolated_g"].items()}
            for field in ("acid_g", "inventory_error_g"):
                inv[field] = round(inv[field]*1000)
            for cell in row["cells"].values():
                cell["assay"]["unrecovered_g"] *= 1000
        self.assertEqual(self.compare()["acid_spread"]["exact_bounds"], old["exact_bounds"])
        self.rows["K17"]["cells"]["A"]["assay"]["unrecovered_g"] = 500
        self.rows["K17"]["inventory"]["inventory_error_g"] = 500
        wider = self.compare()["acid_spread"]
        self.assertEqual(wider["status"], "unresolved")
        self.assertGreater(wider["bounds"][1], old["bounds"][1])
        self.assertLessEqual(wider["bounds"][0], old["bounds"][0])

    def test_roundoff_only_inventory_match_cannot_yield_a_composition_example(self):
        exact = {"fraction": .5, "error": 0, "unrecovered_g": 0}
        self.set_inventory("K17", (1, 1), nextafter(1., 2.), 0, [exact, exact])
        self.inputs["max_acid_spread"] = .5
        result = self.compare()["acid_spread"]
        self.assertEqual(result["status"], "unresolved")
        self.assertEqual(result["unresolved_codes"], ["K17"])
        self.assertIsNone(result["minimum_example"])

    def test_acid_spread_matches_independent_linear_programs(self):
        # Optimize over the four actual cell fractions, a common floor and
        # a width. Each ordered pair also has its own linear upper objective.
        rng = Random(554013)
        for case in range(32):
            self.inputs["max_acid_spread"] = .1
            constraints, rhs = [], []
            unit = [[int(i == j) for j in range(6)] for i in range(6)]

            def limit(row, maximum, rows=constraints, bounds=rhs):
                rows.append(row)
                bounds.append(maximum)

            limit(unit[5], 1)
            for i, code in enumerate(("K17", "K68")):
                masses = [rng.randint(2, 20) for _ in range(2)]
                truth = [rng.randrange(5, 96) for _ in masses]
                observations = []
                for j, mass in enumerate(masses):
                    x = unit[2*i+j]
                    limit(m.mw["difference"](unit[4], x), 0)
                    limit(m.mw["difference"](x, m.mw["combine"](unit[4:])), 0)
                    y, e, lost = truth[j], rng.randrange(12), rng.randrange(7)
                    obs = {"fraction": y/100, "error": e/100, "unrecovered_g": lost/10}
                    if case % 3 == j:
                        obs = None
                    observations.append(obs)
                    if obs is None:
                        limit(x, 1)
                    else:
                        # 1000 m x in [(10m-d)(y-e), (10m-d)(y+e)+100d].
                        limit(m.mw["scaled"](-1000*mass, x), -(10*mass-lost)*max(0, y-e))
                        limit(m.mw["scaled"](1000*mass, x), (10*mass-lost)*min(100, y+e)+100*lost)
                acid = sum(a*b for a, b in zip(masses, truth, strict=True))
                error = rng.randrange(15)
                self.set_inventory(code, masses, acid/100, error/100, observations)
                total = [0]*6
                total[2*i:2*i+2] = masses
                limit(total, Fraction(acid+error, 100))
                limit(m.mw["scaled"](-1, total), Fraction(error-acid, 100))
            costs = [unit[5]] + [m.mw["difference"](a, b) for a, b in itertools.permutations(unit[:4], 2)]
            results = m.mw["region_projections"](constraints, rhs, costs, iter(range(5000)))
            lo = results[0][0][5]
            hi = max(m.mw["dot"](row, points[1]) for row, points in zip(costs[1:], results[1:], strict=True))
            spread = self.compare()["acid_spread"]
            self.assertEqual(spread["exact_bounds"], [str(lo), str(hi)])
            self.assertLessEqual(spread["bounds"][0], lo)
            self.assertGreaterEqual(spread["bounds"][1], hi)
            sample = [Fraction(v) for k in ("K17", "K68") for v in spread["minimum_example"][k]["acid_fractions"]]
            self.assertEqual(max(sample)-min(sample), lo)
            values = sample + [min(sample), lo]
            self.assertTrue(all(m.mw["dot"](r, values) <= b for r, b in zip(constraints, rhs, strict=True)))

    def test_worst_replicate_and_either_cell_can_fail_the_guard(self):
        repeat = deepcopy(self.rows["K68"])
        repeat["source"] = "separate replicate"
        self.rows["K80"] = repeat
        self.roles["K80"] = "pooled"
        cell = repeat["cells"]["A"]
        for bounds, expected in (([30.6, 30.7], "misses"), ([30.4, 30.4], "unresolved"),
                                 ([30.0, 30.3], "meets"), (None, "unresolved")):
            cell["last_crystal_C"] = bounds
            self.rows["K41"]["cells"]["A"]["last_crystal_C"] = [34.4, 34.5]
            result = self.compare()
            self.assertEqual(result["thermal_optical_status"], expected)
            self.assertEqual(result["controls"]["pooled"]["separation_status"], expected)
            self.assertEqual(result["controls"]["pooled"]["status"], expected)
            self.assertEqual(result["controls"]["opened"]["separation_status"], "meets")
        self.rows["K68"]["cells"]["B"]["last_crystal_C"] = [30.8, 30.9]
        self.assertEqual(self.compare()["thermal_optical_status"], "misses")

    def test_individual_guards_and_cold_witness_are_required(self):
        for code, span, target in (("K41", [32.8,32.9], "misses"), ("K41", [33,33.1], "unresolved"),
                                   ("K17", [31,31], "unresolved"), ("K68", [31.2,31.3], "misses")):
            cell = self.rows[code]["cells"]["B"]
            previous, cell["last_crystal_C"] = cell["last_crystal_C"], span
            arm = self.compare()["controls"][self.roles[code]]
            self.assertEqual(arm["codes"][code]["thermal"][1], target)
            cell["last_crystal_C"] = previous
        cell = self.rows["K17"]["cells"]["A"]
        cell["cold"]["sample"] = 105
        self.assertEqual(self.compare()["thermal_optical_status"], "unresolved")
        cell["cold"]["sample"] = 25
        cell["warm"]["sample"] = 80
        self.assertEqual(self.compare()["thermal_optical_status"], "unresolved")
        cell["warm"]["sample"] = 25
        self.assertEqual(self.compare()["thermal_optical_status"], "misses")
        cell["warm"]["sample"] = 15
        self.assertLess(self.compare()["transmission_gap"][1], 0)
        cell["cold"]["sample"] = 80
        self.assertEqual(self.compare()["thermal_optical_status"], "misses")

    def test_missing_or_conflicting_assays_do_not_inherit_a_clear_call(self):
        row = self.rows["K29"]
        row["cells"]["A"]["assay"]["fraction"] = .99
        with self.assertRaisesRegex(m.DomainError, "K29.*conflict"):
            estimate(self.panel)
        row["inventory"] = None
        with self.assertRaisesRegex(m.DomainError, "without an inventory"):
            estimate(self.panel)
        for cell in row["cells"].values():
            cell["assay"] = None
        result = estimate(self.panel)
        self.assertIsNone(result["specimens"]["K29"]["recovery"])
        self.assertEqual(result["clear_outside_window"], [])

    def test_code_integrity_and_temperature(self):
        for change in (dict(source=self.rows["K17"]["source"]), dict(read_C=[31,32]),
                       dict(read_C=[32.1,32.2]), dict(cells={"A": {}}), dict(inventory={"grams":[]}),
                       dict(read_C=[32,True])):
            original = self.rows["K29"]
            self.rows["K29"] = dict(original, **change)
            with self.assertRaises(m.DomainError):
                estimate(self.panel)
            self.rows["K29"] = original
        original_roles = self.roles
        for change in (dict(K41="partial"), dict(K90="partial"), dict(K29="other"), dict(K29=["partial"])):
            self.roles = dict(original_roles, **change)
            with self.assertRaisesRegex(m.DomainError, "control assignment"):
                self.compare()


class CompilerIntegration(unittest.TestCase):
    def setUp(self):
        self.split = json.loads((NOTEBOOK / "extension/split-report.json").read_bytes())
        self.pair = json.loads((NOTEBOOK / "routes.json").read_bytes())["split"]["species"]
        self.inputs = dict(recipe=self.split, packages=["A","B"], pair=self.pair)
        self.grams = [[3.796,45.651],[40.201,10.352]]
        self.sample = m.mw["read"](m.HERE/"counted"/"split-observations.json")
        self.row = self.sample["sample"]["reports"][1]
        self.selected = [[3.998,45.453],[40.403,10.154]]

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
                observed = estimate(dict(operation=op, inputs=dict(self.inputs, weighed=self.row, **extra)))
                self.assertEqual(observed.pop("command"), command)
                selection = observed.pop("selected")
                self.assertEqual(selection["grams"], self.selected)
                self.assertEqual(selection["weighing_record_blake3"], self.sample["sample"]["weighing_record_blake3"])
                self.assertEqual(selection["recipe_blake3"], command["document_blake3"])
                self.assertEqual(observed, estimate(dict(operation=op, inputs=dict(plain, grams=self.selected))))
        swapped = dict(self.inputs, pair=self.pair[::-1], packages=["B","A"], hold_s=60, exchange_g_s=0)
        self.assertEqual(estimate(dict(operation="exchange", inputs=swapped))["mixed_g"],
                         [row[::-1] for row in self.grams[::-1]])
        self.row["slots"].reverse()
        self.row["balance_point"]["slots"].reverse()
        self.assertEqual(estimate(dict(operation="exchange", inputs=dict(swapped, weighed=self.row)))["mixed_g"],
                         [row[::-1] for row in self.selected[::-1]])

    def test_refuse_mismatched_or_incomplete_selection_without_falling_back_to_commands(self):
        inputs = dict(self.inputs, hold_s=60, exchange_g_s=0, weighed=self.row)
        for change in (
            lambda a: a.pop("recipe"),
            lambda a: a.update(weighed=None),
            lambda a: a.update(grams=self.grams),
            lambda a: a["weighed"].pop("balance_point"),
            lambda a: a["weighed"].pop("normalization"),
            lambda a: a["weighed"].update(recipe_blake3="1"*64),
            lambda a: a["weighed"].update(formulation_id="other"),
            lambda a: a["weighed"].update(admitted=True),
            lambda a: a["weighed"]["calibration"].update(source=" "),
            lambda a: a["weighed"]["balance_point"].update(conditional=False),
            lambda a: a["weighed"]["balance_point"].update(offset_g="0"),
            lambda a: a["weighed"]["balance_point"]["slots"][1].update(slot="A_acid"),
            lambda a: a["weighed"]["balance_point"]["groups"][0].update(corrected_g="50"),
        ):
            bad = deepcopy(inputs)
            change(bad)
            with self.subTest(change=change), self.assertRaises(ValueError):
                estimate(dict(operation="exchange", inputs=bad))

    def test_conditional_thresholds_keep_sample_counts_and_unresolved_boundary(self):
        args = dict(self.inputs, empirical=self.sample, hold_s=60, exchange_g_s=.96, acid_window=[.293,.476])

        def run(**changes):
            return estimate(dict(operation="exchange", inputs=dict(args, **changes)))

        result = run()
        summary = result["empirical"]
        self.assertEqual(summary["contact"], dict(inside="1/4", outside="3/4", unresolved="0"))
        self.assertEqual((summary["count"], summary["scope"]), (4, "declared finite sample only"))
        # Independent solution for the larger stock reaching the upper limit.
        for label, ((a, b), (c, d)) in zip(("lower-acid", "higher-acid"),
                                            ([[3.594,45.849],[39.999,10.55]], self.selected)):
            pool = (a+c)/(a+b+c+d)
            k = log((c/(c+d)-pool)/(.476-pool)) / (60*(1/(a+b)+1/(c+d)))
            self.assertAlmostEqual(result["observations"][label]["contact"]["entry_g_s"], k)
        self.assertAlmostEqual(summary["max_entry_g_s"], k)
        self.assertEqual(run(exchange_g_s=k)["empirical"]["contact"]["unresolved"], "3/4")
        self.assertEqual(run(exchange_g_s=k+1e-6)["empirical"]["contact"]["inside"], "1")
        self.assertIsNone(run(hold_s=0)["empirical"]["max_entry_g_s"])
        self.assertTrue(run(hold_s=0, acid_window=[0,1])["empirical"]["all_already_inside"])
        self.sample["sample"]["reports"].reverse()
        self.assertEqual(run(), result)

    def test_a_sample_can_miss_an_attainable_exchange_failure(self):
        inputs = dict(self.inputs, hold_s=60, exchange_g_s=1.003, acid_window=[.293,.476])
        sample = estimate(dict(operation="exchange", inputs=dict(inputs, empirical=self.sample)))
        self.assertEqual(sample["empirical"]["contact"]["inside"], "1")
        support = deepcopy(self.row)
        support.pop("balance_point")

        def run(**changes):
            args = dict(inputs, support=support)
            args.update(changes)
            return estimate(dict(operation="exchange_support", inputs=args))

        screen = run()
        self.assertEqual(screen["status"], "counterexample")
        corner = screen["worst_corner"]
        self.assertGreater(corner["contact"]["entry_g_s"], 1.003)
        self.assertEqual(corner["contact"]["status"], "outside")
        # Previously these separately maximized quantities left 1.006 unresolved.
        self.assertAlmostEqual(screen["separate_extrema_g_s"], 1.0115870501784119)
        self.assertGreater(screen["separate_extrema_g_s"], 1.006)
        self.assertLess(screen["inventory_bound_g_s"], 1.006)
        self.assertEqual(run(exchange_g_s=1.006)["status"], "sufficient")
        refined = run(exchange_g_s=1.0036)
        self.assertGreater(refined["inventory_bound_g_s"], 1.0036)
        self.assertLess(refined["sufficient_above_g_s"], 1.0036)
        self.assertEqual(refined["status"], "sufficient")
        tied = run(exchange_g_s=corner["contact"]["entry_g_s"])
        self.assertEqual(tied["status"], "unresolved")
        self.assertGreaterEqual(tied["sufficient_above_g_s"], tied["exchange_g_s"])
        self.assertEqual(run(exchange_g_s=1.012)["status"], "sufficient")
        self.assertEqual(run(exchange_g_s=0, acid_window=[0,1])["status"], "sufficient")
        self.assertEqual(run(packages=["B","A"])["worst_corner"]["grams"], corner["grams"][::-1])
        self.assertAlmostEqual(run(pair=self.pair[::-1], acid_window=[.524,.707])["sufficient_above_g_s"],
                               screen["sufficient_above_g_s"])
        for change in (dict(support=self.row), dict(support=dict(support, article={})),
                       dict(support=dict(support, recipe_blake3="2"*64)), dict(hold_s=0),
                       dict(empirical=self.sample), dict(weighed=self.row), dict(acid_window=[.3,.44])):
            with self.subTest(change=change.keys()), self.assertRaises(ValueError):
                run(**change)

    def test_continuous_support_against_direct_decay_on_interior_calibrations(self):
        support = deepcopy(self.row)
        support.pop("balance_point")
        rng = Random(554)
        # Stress opposite limiting stocks as well as both common calibration terms.
        for lo, hi in ((.293,.476), (.421,.72)):
            args = dict(self.inputs, support=support, hold_s=60, exchange_g_s=2., acid_window=[lo,hi])
            screen = estimate(dict(operation="exchange_support", inputs=args))
            rate = screen["sufficient_above_g_s"]
            self.assertLessEqual(screen["worst_corner"]["contact"]["entry_g_s"], rate)
            for _ in range(1000):
                scale, offset = rng.uniform(.999,1.001), rng.uniform(-.002,.002)
                a,b,c,d = [(v+rng.uniform(-.2,.2))*scale+offset for v in (3.796,45.651,40.201,10.352)]
                pool = (a+c)/(a+b+c+d)
                self.assertLessEqual(screen["pooled_acid_fraction"][0], pool)
                self.assertLessEqual(pool, screen["pooled_acid_fraction"][1])
                decay = exp(-60*rate*(1/(a+b)+1/(c+d)))
                for w in (a/(a+b), c/(c+d)):
                    self.assertTrue(lo < pool+(w-pool)*decay < hi)

    def test_fixed_support_reduces_to_equal_mass_contact(self):
        exact = lambda x: (Fraction(x), Fraction(x))
        row = {k: exact(x) for k, x in zip("abcd", (4,46,40,10))}
        k = log(4)/(.04*60)
        screen = h.exchange_support(["ab","cd"], row, exact(1), exact(0), k, 60, [.26,.53])
        self.assertEqual(screen["status"], "unresolved")
        self.assertAlmostEqual(screen["worst_corner"]["contact"]["entry_g_s"], k)
        self.assertAlmostEqual(screen["sufficient_above_g_s"], k, places=12)
        self.assertGreaterEqual(screen["sufficient_above_g_s"], k)

    def test_unequal_stocks_can_hide_a_failure_between_passing_corners(self):
        # One gram of acid in the smaller stock. More diluent lowers the
        # initial concentration but also slows the decay of the contrast.
        def run(k):
            rows = dict(a=(1,1), b=(Fraction(1,20),1), c=(40,40), d=(60,60))
            return h.exchange_support(["ab","cd"], rows, (1,1), (0,0), k, 1, [.25,.42])

        def direct(diluent, k):
            mass = 1+diluent
            pool = 41/(mass+100)
            return pool + (1/mass-pool)*exp(-k*(1/mass+.01))

        failed = run(4)
        self.assertEqual(failed["worst_corner"]["contact"]["status"], "inside")
        self.assertTrue(all(direct(d, 4) < .42 for d in (.05,1)))
        self.assertEqual(failed["status"], "counterexample")
        witness = failed["adverse"]
        self.assertGreater(direct(witness["grams"][0][1], 4), .42)
        self.assertEqual(witness["contact"]["status"], "outside")
        self.assertEqual(witness["recipe_args"][-1], "60")
        self.assertEqual(Fraction(witness["recipe_args"][9]), Fraction(21,40))
        sufficient = run(4.15)
        self.assertEqual(sufficient["status"], "sufficient")
        self.assertLess(sufficient["sufficient_above_g_s"], 4.15)
        self.assertGreater(sufficient["regions"], 1)
        self.assertEqual(run(4.13224)["status"], "unresolved")
        for i in range(1001):
            value = direct(.05+.95*i/1000, sufficient["sufficient_above_g_s"])
            self.assertTrue(.25 < value < .42)

    def assay_inputs(self):
        support = deepcopy(self.row)
        support.pop("balance_point")
        b = dict(fraction=.410, error=.001, unrecovered_g=0)
        return dict(self.inputs, support=support, assays=[None, b], inventory_error_g=0,
                    acid_window=[.293,.476], source="synthetic test")

    def test_readout_uses_the_entire_bound_weighing_support(self):
        args = self.assay_inputs()
        panel = m.mw["read"](m.HERE/"counted"/"readout.json")
        row = panel["inputs"]["specimens"]["K29"]
        panel["inputs"].update(pair=self.pair, specimens={"K29": row})
        row["source"] = args["source"]
        row["inventory"] = {k:args[k] for k in ("support", "recipe", "inventory_error_g")}
        for k, assay in zip(("A", "B"), args["assays"], strict=True):
            row["cells"][k]["assay"] = assay
        item = estimate(panel)["specimens"]["K29"]
        self.assertEqual(item["recovery"], estimate(dict(operation="assay_window", inputs=args)))
        self.assertEqual(item["recovery"]["status"], "unresolved")
        self.assertEqual(item["assayed"], [False, True])
        panel["inputs"]["specimens"]["second"] = dict(row, source="new label")
        with self.assertRaisesRegex(m.DomainError, "weighing record reused"):
            estimate(panel)
        row["inventory"]["support"] = self.row
        with self.assertRaisesRegex(m.DomainError, "selection"):
            estimate(panel)

    def test_one_recovery_can_reverse_the_nominal_call(self):
        inputs = self.assay_inputs()

        def run(**changes):
            return estimate(dict(operation="assay_window", inputs=dict(inputs, **changes)))

        support = inputs.pop("support")
        self.assertEqual(run()["status"], "inside")
        self.assertEqual(run(weighed=self.row)["status"], "outside")
        result = run(support=support)
        self.assertEqual(result["status"], "unresolved")
        self.assertGreater(Fraction(result["joint"]["margin_g"]), 0)
        self.assertLess(result["acid_fractions"][0][0], .476)
        self.assertGreater(result["acid_fractions"][0][1], .476)
        self.assertEqual(result["exact_fractions"][1], ["409/1000","411/1000"])
        self.assertEqual(result["weighing_record_blake3"], self.row["weighing_record_blake3"])
        self.assertEqual((result["admitted"], result["grants"]), (False, []))
        self.split["slots"].reverse()
        support["slots"].reverse()
        rev = run(support=support, packages=["B","A"], assays=inputs["assays"][::-1])
        self.assertEqual(rev["exact_fractions"], result["exact_fractions"][::-1])
        inv = run(support=support, pair=self.pair[::-1], acid_window=[.524,.707],
                  assays=[None, dict(fraction=.590, error=.001, unrecovered_g=0)])
        for row, original in zip(inv["exact_fractions"], result["exact_fractions"]):
            self.assertEqual(list(map(Fraction, row)), [1-Fraction(x) for x in reversed(original)])

    def test_assay_extrema_against_direct_conservation_with_losses(self):
        inputs = self.assay_inputs()
        inputs["inventory_error_g"] = .2
        inputs["include_mean"] = True
        inputs["assays"][1].update(unrecovered_g=.1)
        result = estimate(dict(operation="assay_window", inputs=inputs))
        # Only B was assayed. In this example neither stock hits 0 or 1, so each
        # endpoint is linear-fractional in any one reading with the rest fixed.
        cases, means = [], []
        for s,d,*shifts in itertools.product((999,1001), (-2,2), *[(-200,200)]*4):
            a,b,c,e = [Fraction((v+r)*s+1000*d, 10**6)
                       for v,r in zip((3796,45651,40201,10352), shifts)]
            for delta, missing, reading in itertools.product((-1,1), (0,1), (409,411)):
                q = (c+e-Fraction(1,10))*reading/1000 + Fraction(missing,10)
                cases.append(((a+c+Fraction(delta,5)-q)/(a+b), q/(c+e)))
                means.append((a+c+Fraction(delta,5))/(a+b+c+e))
        self.assertEqual(result["exact_mean_fraction"], [str(min(means)), str(max(means))])
        expected = [[str(min(v)),str(max(v))] for v in zip(*cases)]
        self.assertEqual(result["exact_fractions"], expected)
        for cell, ends in enumerate(result["extrema"]):
            for side, point in enumerate(ends):
                plain = h.assay_window(point["grams"], inputs["acid_window"], inputs["assays"],
                                       inputs["inventory_error_g"], inputs["source"])
                self.assertAlmostEqual(plain["acid_fractions"][cell][side], point["acid_fractions"][cell])

    def test_assay_feasibility_can_require_an_interior_weighing(self):
        inputs = self.assay_inputs()
        inputs["assays"] = [dict(fraction=y, error=0, unrecovered_g=0) for y in (.47,.41)]
        result = estimate(dict(operation="assay_window", inputs=inputs))
        self.assertEqual(result["status"], "inside")
        self.assertEqual(result["joint"]["acid_fractions"], [.47,.41])
        # None of the calibration/indication corners has this inventory.
        for s,d,*shifts in itertools.product((999,1001), (-2,2), *[(-200,200)]*4):
            a,b,c,e = [(v+r)*s+1000*d for v,r in zip((3796,45651,40201,10352), shifts)]
            self.assertNotEqual(47*(a+b)+41*(c+e), 100*(a+c))
        inputs["assays"][0].update(fraction=.95)
        with self.assertRaisesRegex(m.DomainError, "conflict"):
            estimate(dict(operation="assay_window", inputs=inputs))

    def test_assay_projections_alone_cannot_decide_the_joint_window(self):
        inputs = self.assay_inputs()
        inputs["assays"][1].update(fraction=.5, error=.5)
        inputs["acid_window"] = [.2,.4]
        result = estimate(dict(operation="assay_window", inputs=inputs))
        self.assertTrue(all(a < .3 < b for a,b in result["acid_fractions"]))
        self.assertEqual(result["status"], "outside")
        self.assertIsNone(result["joint"])
        self.assertLess(Fraction(result["max_joint_margin_g"]), -result["numerical_pad_g"])
        inputs["acid_window"] = [.293,.476]
        inputs["assays"][1].update(fraction=.476, error=0)
        tied = estimate(dict(operation="assay_window", inputs=inputs))
        self.assertEqual(tied["status"], "unresolved")
        self.assertEqual(tied["joint"]["margin_g"], "0")
        for change in (dict(assays=[None,None]), dict(inventory_error_g=-.01),
                       dict(assays=[None,dict(fraction=.41,error=0,unrecovered_g=50.5)]),
                       dict(support=self.row), dict(weighed=self.row), dict(grams=self.grams)):
            with self.subTest(change=change.keys()), self.assertRaises(ValueError):
                estimate(dict(operation="assay_window", inputs=dict(inputs, **change)))

    def test_recovery_series_requires_one_matching_record_per_batch(self):
        # Exercise batch provenance policy with synthetic records only.
        first = {k: v for k, v in self.row.items() if k != "balance_point"}
        first["origin"] = "batch_record"
        second = first | {"source": "other test feed", "weighing_record_blake3": "b"*64}
        assay = {"fraction": .44, "error": .001, "unrecovered_g": 0}
        trial = {"liquid_s": [50, 52], "assays": [assay, assay]}
        args = self.inputs | {"trials": {"A": trial, "B": trial}}

        def run(**kw):
            return estimate({"operation": "exchange_series", "inputs": args | kw})

        pair = {"A": first, "B": second}
        result = run(support_by_trial=pair)
        self.assertEqual(result, run(support_by_trial={"B": second, "A": first}))
        self.assertEqual(result["status"], "witnessed")
        self.assertEqual(run(support_by_trial=pair, shared_calibration=True)["status"], "witnessed")
        other = second | {"calibration": second["calibration"] | {"source": "other calibration"}}
        with self.assertRaisesRegex(m.DomainError, "different calibration sources"):
            run(support_by_trial=pair | {"B": other}, shared_calibration=True)
        with self.assertRaisesRegex(m.DomainError, "must be a boolean"):
            run(support_by_trial=pair, shared_calibration=1)
        with self.assertRaisesRegex(m.DomainError, "requires an exchange series"):
            run(shared_calibration=True)
        for label, row in pair.items():
            self.assertEqual(result["trials"][label]["weighing_record_blake3"], row["weighing_record_blake3"])
            self.assertEqual(result["trials"][label]["weighing_source"], row["source"])
        for bad in ({"A": first}, pair | {"C": first}, {"A": first, "B": first},
                    pair | {"B": second | {"origin": "illustrative"}},
                    pair | {"B": second | {"recipe_blake3": "0"*64}}, pair | {"B": self.row}):
            with self.subTest(labels=bad.keys()), self.assertRaises(ValueError):
                run(support_by_trial=bad)
        with self.assertRaisesRegex(m.DomainError, "single batch"):
            run(support=first)
        with self.assertRaisesRegex(m.DomainError, "single feed"):
            run(support=first, support_by_trial=pair)
        with self.assertRaisesRegex(m.DomainError, "require exchange_series"):
            estimate({"operation": "exchange", "inputs": self.inputs | {"support_by_trial": pair}})

    def test_assay_support_keeps_one_spacing_from_the_edge_unresolved(self):
        for direction, sign in ((0.,1), (1.,-1)):
            args = self.assay_inputs()
            value = nextafter(.476, direction)
            args["assays"][1].update(fraction=value, error=0)
            result = estimate(dict(operation="assay_window", inputs=args))
            self.assertEqual(result["status"], "unresolved")
            margin = Fraction(result["max_joint_margin_g"])
            self.assertGreater(sign*margin, 0)
            self.assertLess(abs(margin), result["numerical_pad_g"])
            self.assertEqual(list(map(Fraction, result["exact_fractions"][1])), [Fraction(str(value))]*2)
            args.pop("support")
            replay = estimate(dict(operation="assay_window", inputs=dict(args, weighed=self.row)))
            self.assertEqual(replay["status"], result["status"])

    def test_optical_bounds_keep_the_same_two_cells_and_cold_control_in_each_draw(self):
        args = dict(self.inputs, empirical=self.sample, library={k:vars(v) for k,v in zip(self.pair,CARDS)},
                    hot_K=321, hot_s=60, exchange_g_s=.65, cold_K=288, cold_s=120, read_K=300.1, read_s=60,
                    hazards_per_s=[.02,.02], growth_s=30, melt_s=10, source="synthetic",
                    optics=dict(OPTICS, error=0), acid_window=[.293,.476])

        def run(**changes):
            return estimate(dict(operation="history", inputs=dict(args, **changes)))

        result = run()
        event = "both_visible_then_clear"
        low = result["observations"]["lower-acid"]["readout"][event]
        high = result["observations"]["higher-acid"]["readout"][event]
        self.assertEqual(low, [0.,0.])
        self.assertGreater(high[0], .7)
        self.assertEqual(result["empirical"]["readout"][event], [3*v/4 for v in high])
        self.assertEqual(result["empirical"]["contact"]["outside"], "1")
        no_cold = run(cold_s=0)["empirical"]["readout"]
        self.assertEqual(no_cold["both_clear"], [1.,1.])
        self.assertEqual(no_cold[event], [0.,0.])
        self.assertIn("refusal", run(optics=None)["empirical"]["readout"])

    def test_counted_refusals_preserve_the_denominator(self):
        args = dict(self.inputs, empirical=self.sample, hold_s=60, exchange_g_s=.96)
        for change in (
            lambda a: a.update(weighed=self.row),
            lambda a: a.update(empirical=None),
            lambda a: a["empirical"]["counts"].update({"higher-acid": True}),
            lambda a: a["empirical"]["counts"].pop("lower-acid"),
            lambda a: a["empirical"]["sample"]["reports"][1].update(weighing_record_blake3="7"*64),
            lambda a: a["empirical"]["sample"]["reports"][1]["balance_point"].update(source="lower-acid"),
            lambda a: a["empirical"]["sample"]["reports"][1]["balance_point"].update(source="modeled-window-extreme"),
            lambda a: a["empirical"]["sample"]["reports"][1]["balance_point"].update(admitted=True),
        ):
            bad = deepcopy(args)
            change(bad)
            with self.subTest(change=change), self.assertRaises(ValueError):
                estimate(dict(operation="exchange", inputs=bad))
        with self.assertRaisesRegex(m.DomainError, "higher-acid"):
            estimate(dict(operation="exchange", inputs=dict(args, acid_window=[.3,.44])))
        with self.assertRaisesRegex(m.DomainError, "forward"):
            estimate(dict(operation="infer_exchange", inputs=args))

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
