"""Shared pressure constraints, independently of the forecast scores."""
from itertools import product
import json
from math import log
from pathlib import Path
import random
import subprocess
import sys
import unittest
from decimal import Decimal
from fractions import Fraction

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import thermal
from pressure_transfer import branch_inputs, fold, score_intervals, series_drift, shift_floor
from thermal_estimates import DomainError


def reading(pair, x, p, t, u=0):
    return dict(pair=list(pair), x_first=x, pressure_Pa=p, temperature_K=[t-u, t+u])


def anchor(name, p, t, u=0):
    return dict(species=name, pressure_Pa=p, temperature_K=[t-u, t+u])


def request(rows, pure=None):
    data = dict(observations=rows)
    if pure is not None:
        data["pure"] = pure
    return dict(operation="pressure_consistency", inputs=data)


def solve(rows, pure=None):
    return thermal.estimate(request(rows, pure))


def missing(rows, target):
    return dict(operation="pressure_interval", inputs=dict(observations=rows, target=target))


def scales(rows, pure, mode="linear", **query):
    target = dict(pair=["A", "B"], x_first=.4, pressure_Pa=3)
    target.update(query)
    return dict(operation="pressure_branches",
                inputs=dict(observations=rows, pure=pure, mode=mode, target=target))


class PressureBranches(unittest.TestCase):
    def test_calibration_excludes_upper_measurements_and_source_labels(self):
        rows = [reading("AB", .4, p, 300) for p in [100_000, 20_000_000, 40_000_000, 80_000_000]]
        pure = [anchor(k, r["pressure_Pa"], 320) for k in "AB" for r in rows]
        changed = rows[:2]+[dict(r, temperature_K=[1, 2], last_solid="B") for r in rows[2:]]
        changed_pure = [r if r["pressure_Pa"] <= 20_000_000 else dict(r, temperature_K=[10, 20])
                        for r in pure]
        for mode in ("measured", "linear"):
            queries = list(branch_inputs(rows, pure, mode, (100_000,)))
            self.assertEqual([i for i, _ in queries], [2, 3])
            inputs = pure if mode == "measured" else changed_pure
            self.assertEqual(queries, list(branch_inputs(changed, inputs, mode, (100_000,))))
            unused = pure[2] if mode == "linear" else pure[1]
            self.assertEqual(queries, list(branch_inputs(changed, inputs+[unused], mode, (100_000,))))
            for i, args in queries:
                self.assertEqual(args["observations"], rows[:1])
                self.assertEqual(args["target"].keys(), {"pair", "x_first", "pressure_Pa"})
                upper = 20_000_000 if mode == "linear" else rows[i]["pressure_Pa"]
                self.assertEqual({r["pressure_Pa"] for r in args["pure"]}, {100_000, upper})

    def test_mask_uses_the_physical_pair_in_both_orders(self):
        rows = [reading("AB", .4, 100_000, 300), reading("BA", .6, 20_000_000, 301),
                reading("AB", .4, 40_000_000, 304), reading("BA", .3, 60_000_000, 316),
                reading("AC", .4, 40_000_000, 310)]
        masked = fold(rows, ("A", "B"))
        self.assertEqual(masked[0], [rows[0], rows[1], rows[4]])
        self.assertEqual(set(masked[1]), {2, 3})
        altered = [dict(r, temperature_K=[0, 0], last_solid="B") if i in (2, 3) else r
                   for i, r in enumerate(rows)]
        self.assertEqual(fold(altered, ("B", "A")), masked)

    def test_all_repeated_reference_bands_reach_the_solver(self):
        rows = [reading("AB", .4, 100_000, 300), reading("BA", .6, 100_000, 299),
                reading("AB", .4000000000000001, 100_000, 280), reading("AB", .4, 40_000_000, 310)]
        pure = [anchor(k, p, 320) for k in "AB" for p in (100_000, 20_000_000)]
        for ordered in (rows, list(reversed(rows))):
            (_, inputs), = branch_inputs(ordered, pure, "linear", (100_000,))
            self.assertCountEqual(inputs["observations"], rows[:2])
            with self.assertRaisesRegex(DomainError, "inconsistent repeated"):
                thermal.estimate(dict(operation="pressure_branches", inputs=inputs))
        for pressures in ((), (100_000, 100_000), (40_000_000,)):
            with self.assertRaisesRegex(DomainError, "invalid reference"):
                list(branch_inputs(rows, pure, "linear", pressures))
        with self.assertRaisesRegex(DomainError, "invalid pure pressure mode"):
            list(branch_inputs(rows, pure, "unknown", (100_000,)))
        with self.assertRaisesRegex(DomainError, "repeated pure"):
            list(branch_inputs(rows, pure + [anchor("A", 100_000, 301)], "linear", (100_000,)))
        with self.assertRaisesRegex(DomainError, "missing calibration"):
            list(branch_inputs(rows, pure[:-1], "linear", (100_000,)))

    def test_scores_use_the_attainable_union_and_preserve_refusals(self):
        rows = [reading("AB", .4, 1, t) for t in (302, 305, 310)]
        both = dict(temperature_K=[300, 310], by_last_solid_K={"A": [[300, 302]], "B": [[309, 310]]})
        scores = score_intervals(rows, list(map(Decimal, (302, 305, 310))), [[7,1], [7,2], [7,3]],
                                 ["B"]*3, {0:both, 1:both, 2:None})
        self.assertEqual((scores["attempts"], scores["centers_inside"], scores["overlaps"],
                          scores["refused"]), (3, 1, 1, 1))
        self.assertEqual(scores["disjoint"], [[7,2]])
        self.assertEqual(scores["disjoint_with_recorded_label"], [[7,1], [7,2]])

    def test_cli_finds_a_switch_and_rounds_the_singleton_outwards(self):
        pure = [anchor("A", 1, 300), anchor("A", 2, 303), anchor("B", 1, 300), anchor("B", 2, 306)]
        rows = [reading("BA", .6, 1, 270), reading("AB", .4, 2, 274)]
        # Only A can disappear last at 1, only B at 2. At 3 the same
        # B scale gives exactly 274 * 312 / 306, above A's 275.4.
        for count in (1, 2):
            payload = scales(rows[:count], pure)
            proc = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"thermal.py"), "-"],
                                  input=json.dumps(payload), text=True, capture_output=True, timeout=10)
            self.assertEqual(proc.returncode, 0, proc.stdout+proc.stderr)
            out = json.loads(proc.stdout)
            self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
            lo, hi = out["temperature_K"]
            possible = out["by_last_solid_K"]
            if count == 1:
                self.assertEqual(set(possible), {"A", "B"})
                self.assertAlmostEqual(lo, 275.4)
                self.assertAlmostEqual(hi, 280.8)
                self.assertAlmostEqual(possible["A"][0][1], lo)
            else:
                self.assertEqual(possible, {"B": [[lo, hi]]})
                self.assertLess(lo, Fraction(274*312, 306))
                self.assertGreater(hi, Fraction(274*312, 306))
                self.assertLess(hi-lo, 1e-12)

    def test_pure_anchor_uncertainty_is_shared_with_the_slope(self):
        # One pure point lies in [290,310]. The 300 K mixture forces
        # it to be at least 300. Project 300*(2*320/T0 - 1).
        pure = [anchor("A", 1, 300, 10), anchor("A", 2, 320), anchor("B", 1, 200), anchor("B", 2, 202)]
        rows = [reading("AB", .4, 1, 300)]
        result = thermal.estimate(scales(rows, pure))
        lo, hi = result["temperature_K"]
        self.assertAlmostEqual(lo, 300*330/310)
        self.assertEqual(hi, 340)
        self.assertEqual(result["by_last_solid_K"], {"A": [[lo, hi]]})
        self.assertEqual(result, thermal.estimate(scales(rows+[reading("AB", .4, 1, 300, 1)], pure[::-1])))

    def test_measured_pure_temperatures_can_force_both_choices(self):
        rows = [reading("AB", .4, 1, 300), reading("AB", .4, 2, 300)]
        pure = [anchor(k, p, t) for k, ts in [("A", [300, 250, 310]), ("B", [250, 300, 310])]
                for p, t in enumerate(ts, 1)]
        out = thermal.estimate(scales(rows, pure, "measured"))
        self.assertEqual(out["by_last_solid_K"], {"A": [[310, 310]], "B": [[310, 310]]})
        rows.append(reading("AB", .4, 4, 309))
        pure += [anchor("A", 4, 310), anchor("B", 4, 310)]
        with self.assertRaisesRegex(DomainError, "no common branch"):
            thermal.estimate(scales(rows, pure, "measured"))

    def test_refuse_leaks_mismatches_and_impossible_states(self):
        rows = [reading("AB", .4, 1, 270)]
        pure = [anchor(k, p, 300+p) for k, p in product("AB", [1, 2])]
        for payload in [
            scales(rows, pure, "other"), scales([], pure), scales(rows, pure, "measured"),
            scales(rows, pure, temperature_K=[300, 301]), scales(rows, pure, last_solid="A"),
            scales(rows, pure, pressure_Pa=1), scales(rows, pure, x_first=.4001),
            scales(rows, pure+[anchor("A", 3, 302)]), scales(rows, pure+[anchor("C", 1, 310)]),
            scales(rows, pure+pure[:1]), scales(rows, pure[:-1]),
            scales(rows+[reading("AB", .4, 1, 271)], pure),
            scales(rows+[reading("AB", .4, 2, 290)], pure),
            scales(rows, pure[:-1]+[anchor("B", 2, 140)]),
            scales([dict(rows[0], last_solid="A")], pure),
        ]:
            with self.subTest(payload=payload), self.assertRaises(DomainError):
                thermal.estimate(payload)

    def test_each_target_crystal_against_enumerated_linear_programs(self):
        from scipy.optimize import linprog
        import numpy as np
        rng = random.Random(901)
        for mode, iteration in product(("measured", "linear"), range(12)):
            # Variables per species are r, b1, b2, b3. Optimize the
            # products b=r*Tm directly, enumerating all eight labels.
            vars_ = np.eye(8)
            pure, rows, a, b = [], [], [], []
            observed = [0., 0.]
            for i, k in enumerate("AB"):
                r, *branch = vars_[4*i:4*i+4]
                factor = rng.uniform(.8, .98)
                for j in range(3 if mode == "measured" else 2):
                    t = rng.uniform(285, 335)
                    point = anchor(k, j+1, t, rng.uniform(.2, 3))
                    pure.append(point)
                    lo, hi = point["temperature_K"]
                    a.extend([branch[j]-hi*r, lo*r-branch[j]])
                    b.extend([0, 0])
                    if j < 2:
                        observed[j] = max(observed[j], factor*t)
                if mode == "linear":
                    err = branch[2] - 2*branch[1] + branch[0]
                    a.extend([err, -err])
                    b.extend([0, 0])
            for j, t in enumerate(observed):
                if j and iteration % 3 == 0:
                    if mode == "measured":
                        pure = [item for item in pure if item["pressure_Pa"] != j+1]
                    continue
                row = reading("AB", .4, j+1, t if iteration % 5 else 390, 1.7)
                rows.append(row)
                a.extend([vars_[j+1], vars_[j+5]])
                b.extend([row["temperature_K"][1]]*2)
            expected = {}
            for i, j, k in product(range(2), repeat=3):
                v = vars_[3+4*k]
                mat = a+[vars_[3+4*(1-k)]-v]
                rhs = b+[0]
                for m, row in enumerate(rows):
                    mat.append(-vars_[1+m+4*(i, j)[m]])
                    rhs.append(-row["temperature_K"][0])
                bounds = [(0, 1), (0, None), (0, None), (0, None)]*2
                extrema = [linprog(sign*v, A_ub=mat, b_ub=rhs, bounds=bounds) for sign in (1,-1)]
                self.assertIn([opt.status for opt in extrema], ([0, 0], [2, 2]))
                if extrema[0].success:
                    expected.setdefault("AB"[k], []).append((extrema[0].fun, -extrema[1].fun))
            if not expected:
                with self.assertRaisesRegex(DomainError, "no common branch"):
                    thermal.estimate(scales(rows, pure, mode))
                continue
            out = thermal.estimate(scales(rows, pure, mode))["by_last_solid_K"]
            self.assertEqual(out.keys(), expected.keys())
            for name, spans in expected.items():
                merged = []
                for lo, hi in sorted(spans):
                    if merged and merged[-1][1]+1e-8 >= lo:
                        merged[-1][1] = max(hi, merged[-1][1])
                    else:
                        merged.append([lo, hi])
                self.assertEqual(len(out[name]), len(merged))
                for span, actual in zip(merged, out[name], strict=True):
                    for value, estimate in zip(span, actual, strict=True):
                        self.assertAlmostEqual(value, estimate, places=7)


def drift(rows, pure):
    return dict(operation="pressure_drift", inputs=dict(observations=rows, pure=pure))


class PressureDrift(unittest.TestCase):
    def test_drift_witness_names_the_binding_replicates(self):
        rows = [reading("AB", .4, 1_000_000, 270), reading("BA", .6, 1_000_000, 270, 10),
                reading("AB", .4, 2_000_000, 279), reading("BA", .6, 2_000_000, 279, 10)]
        locations = [[1, i] for i in range(1, 5)]
        pure = [anchor(name, p, value) for name, value in [("A", 300), ("B", 200)]
                for p in [1_000_000, 2_000_000, 3_000_000]]
        for step in [1, -1]:
            result = series_drift(rows[::step], pure, locations[::step])
            conflict, = result["conflicts"]
            self.assertEqual(conflict["row"], [1, 3])
            self.assertEqual(conflict["limiting_rows"], {"A": [1, 1], "B": None})
            lo, hi = conflict["minimum_log_rate_per_MPa"]
            rate = (Decimal(31)/30).ln()
            self.assertLessEqual(Decimal(lo), rate)
            self.assertGreaterEqual(Decimal(hi), rate)

    def test_distinct_blockers_are_needed_for_each_possible_solid(self):
        # A can reach at most .8 at 1 MPa, B at most .8 at 5 MPa.
        # Either last crystal at 3 MPa needs .9. The other branch may
        # be undersaturated, so there is no two-reading contradiction.
        rows = [reading("AB", .4, p*10**6, t) for p, t in [(1,240), (3,270), (5,240)]]
        pure = [anchor(k, r["pressure_Pa"], t)
                for k, ts in [("A", [300,300,240]), ("B", [240,300,300])] for r,t in zip(rows, ts)]
        proc = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"thermal.py"), "-"],
                              input=json.dumps(drift(rows, pure)), text=True, capture_output=True, timeout=10)
        self.assertEqual(proc.returncode, 0, proc.stdout+proc.stderr)
        out = json.loads(proc.stdout)
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertTrue(out["constant_excluded"])
        self.assertEqual(out["witness"], dict(pressure_Pa=3_000_000,
                                              limiting_pressure_Pa={"A": 1_000_000, "B": 5_000_000}))
        lo, hi = out["minimum_log_rate_per_MPa"]
        value = (Decimal(9)/8).ln()/2
        self.assertLessEqual(Decimal(lo), value)
        self.assertGreaterEqual(Decimal(hi), value)
        self.assertLess(hi-lo, 1e-16)
        self.assertEqual(thermal.estimate(drift(rows[::-1], pure[::-1])), out)
        for i, r in enumerate(rows):
            remaining = [item for item in pure if item["pressure_Pa"] != r["pressure_Pa"]]
            subset = thermal.estimate(drift(rows[:i]+rows[i+1:], remaining))
            self.assertEqual(subset["minimum_log_rate_per_MPa"], [0, 0])
            self.assertIsNone(subset["witness"])

    def test_replicates_impossible_crystals_and_pressure_units(self):
        rows = [reading("AB", .4, 1, 270, 5), reading("BA", .6, 1, 270), reading("AB", .4, 2, 279)]
        pure = [anchor(k, p, t) for k, t in [("A", 300), ("B", 200)] for p in [1, 2]]
        out = thermal.estimate(drift(rows, pure))
        self.assertAlmostEqual(out["minimum_log_rate_per_MPa"][0], 1e6*log(279/270))
        self.assertEqual(out["witness"]["limiting_pressure_Pa"], {"A": 1, "B": None})
        for data in [drift(rows[:1], pure), drift(rows, pure[:-1]),
                     drift(rows+[reading("AB", .4, 1, 267)], pure),
                     drift(rows+[reading("AB", .41, 2, 279)], pure),
                     drift(rows[:2]+[reading("AB", .4, 2, 301)], pure)]:
            with self.assertRaises(DomainError):
                thermal.estimate(data)

    def test_minimum_rate_against_all_assignments_in_log_space(self):
        import numpy as np
        from scipy.optimize import linprog
        rng = random.Random(531)
        pressures = (2, 5, 13, 20)
        variables = np.eye(9)
        for _ in range(10):
            rows = [reading("AB", .4, p*10**6, rng.uniform(240, 280), 1) for p in pressures]
            pure = [anchor(k, p*10**6, rng.uniform(285, 325), 2) for k in "AB" for p in pressures]
            optimum = float("inf")
            for last in product(range(2), repeat=4):
                a, b = [], []
                for j, r in enumerate(rows):
                    low, high = r["temperature_K"]
                    for i in range(2):
                        lo, hi = pure[4*i+j]["temperature_K"]
                        v = variables[4*i+j]
                        a.append(v)
                        b.append(log(high/lo))
                        if i == last[j]:
                            a.append(-v)
                            b.append(-log(low/hi))
                        if j:
                            # Adjacent steps only. No all-pairs formula here.
                            delta = v-variables[4*i+j-1]
                            slack = (pressures[j]-pressures[j-1])*variables[-1]
                            a.extend([delta-slack, -delta-slack])
                            b.extend([0, 0])
                opt = linprog(variables[-1], A_ub=a, b_ub=b, bounds=[(None, 0)]*8+[(0, None)])
                self.assertTrue(opt.success)
                optimum = min(optimum, opt.fun)
            out = thermal.estimate(drift(rows, pure))
            for bound in out["minimum_log_rate_per_MPa"]:
                self.assertAlmostEqual(bound, optimum, places=10)


class Pressure(unittest.TestCase):
    def test_omission_masks_the_whole_pair_across_high_pressures(self):
        rows = [reading(pair, x, 1000*p, 300+i)
                for pair, x in [("AB", .2), ("AB", .8), ("AC", .5)]
                for i, p in enumerate((100, 20000, 40000, 60000, 80000))]
        training, queries = fold(rows, ("A", "B"))
        self.assertEqual(set(queries), {2, 3, 4, 7, 8, 9})
        self.assertEqual(training, rows[:2]+rows[5:7]+rows[10:])
        changed = list(rows)
        for i in queries:
            self.assertEqual(queries[i].keys(), {"pair", "x_first", "pressure_Pa"})
            changed[i] = dict(rows[i], temperature_K=[1, 20])
        self.assertEqual(fold(changed, ("A", "B")), (training, queries))
        for i, target in queries.items():
            self.assertEqual(thermal.estimate(missing(training, target))["temperature_K"],
                             rows[i]["temperature_K"])

    def test_sparse_cli_requires_an_unseen_condition_with_a_consistent_path(self):
        rows = [reading("AB", .25, 1, 300, 1), reading("AB", .75, 1, 310, 1),
                reading("AB", .75, 2, 314, 1), reading("AC", .5, 2, 290, 1),
                reading("AC", .5, 3, 296, 1)]
        target = dict(pair=["B", "A"], x_first=.75, pressure_Pa=3)
        # 300 + (314-310) + (296-290), with five independent ±1 K bands.
        for obs, query, cause in [
            (rows, target, None),
            (rows, dict(target, temperature_K=[310, 310]), "target"),
            (rows, dict(target, pressure_Pa=1), "already observed"),
            (rows, dict(target, pressure_Pa=4), "unmeasured pressure"),
            (rows, dict(target, x_first=.7500001), "unmeasured composition"),
            (rows, dict(target, x_first=True), "composition"),
            (rows[:2]+rows[3:], target, "disconnected"),
            (rows+[reading("CD", .5, 4, 220), reading("CD", .5, 4, 221)], target, "inconsistent"),
            ([reading("AB", .25, 1, 1)]+rows[1:4]+[reading("AC", .5, 3, 100)], target, "nonpositive"),
        ]:
            proc = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"thermal.py"), "-"],
                                  input=json.dumps(missing(obs, query)), text=True, capture_output=True, timeout=10)
            self.assertEqual(proc.returncode, 2 if cause else 0, proc.stdout+proc.stderr)
            out = json.loads(proc.stdout)
            self.assertFalse(out["admitted"])
            self.assertEqual(out["colour"], "Estimated")
            self.assertEqual(out["grants"], [])
            if cause:
                self.assertEqual(out["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
                self.assertIn(cause, out["cause"])
                self.assertTrue(out["fix"])
            else:
                self.assertEqual(out["temperature_K"], [305, 315])
                self.assertEqual(out["binding_rows"], [list(range(5))]*2)

    def test_sparse_endpoints_against_independent_min_and_max(self):
        from scipy.optimize import linprog
        rng = random.Random(438)
        target = dict(pair=["A", "B"], x_first=.2, pressure_Pa=4)
        for _ in range(15):
            rows, a, b = [], [], []
            for i, j in product(range(4), repeat=2):
                # Retain a path via composition 1 and pressure 1. Other
                # measurements compete to tighten either endpoint.
                if (i, j) == (0, 3) or (i != 1 and j != 0 and rng.random() < .4):
                    continue
                t = 290+5*i+2*j
                lo, hi = t-rng.random(), t+rng.random()
                rows.append(dict(reading("AB", (i+1)/5, j+1, t), temperature_K=[lo, hi]))
                v = [0]*8
                v[i] = v[4+j] = 1
                a.extend([v, [-x for x in v]])
                b.extend([hi, -lo])
            out = thermal.estimate(missing(rows, target))
            for k, sign in enumerate([1, -1]):
                opt = linprog([sign]+[0]*6+[sign], A_ub=a, b_ub=b, bounds=(None, None))
                self.assertTrue(opt.success)
                self.assertAlmostEqual(out["temperature_K"][k], sign*opt.fun, places=9)
                support = [rows[i] for i in out["binding_rows"][k]]
                self.assertEqual(thermal.estimate(missing(support, target))["temperature_K"][k],
                                 out["temperature_K"][k])

    def test_post_reveal_floor_uses_changes_and_excludes_calibration(self):
        # Baselines differ by 10 K per trace, calibration points by 40 K.
        # At each scored pressure three changes span 3 K, so their
        # minimum absolute error sum is 3 K regardless of the median.
        rows, centers = [], []
        for i in range(3):
            for p, dt in [(100, 0), (20000, 40*i), (40000, [0, 1, 3][i]),
                          (60000, [4, 7, 6][i]), (80000, [12, 9, 11][i])]:
                t = 300+10*i+dt
                rows.append(reading("AB", (i+1)/4, 1000*p, t))
                centers.append(Decimal(t))
        self.assertEqual(shift_floor(rows, centers), dict(count=9, minimum_common_shift_mae_K=1))
        rows[0] = reading("BA", .75, 100_000, 300)
        self.assertEqual(shift_floor(rows, centers), dict(count=9, minimum_common_shift_mae_K=1))
        with self.assertRaisesRegex(DomainError, "repeated score"):
            shift_floor(rows+[reading("AB", .25, 100_000, 301)], centers+[Decimal(301)])

    def test_curvature_can_exclude_a_shared_slope_but_allow_a_shared_shift(self):
        rows = [reading("AB", .3, 1_000_000, 300), reading("AB", .3, 2_000_000, 301),
                reading("AB", .3, 3_000_000, 303)]
        result = solve(rows)["common_shift"]
        self.assertFalse(result["excluded"])
        self.assertTrue(result["linear"]["excluded"])
        self.assertEqual(result["linear"]["binding_rows"], [0, 1, 2])
        rows[1]["temperature_K"] = [301, 301.5]
        self.assertEqual(solve(rows)["common_shift"]["linear"]["slope_K_MPa"], [1.5, 1.5])
        self.assertIsNone(solve(rows[:1])["common_shift"]["linear"]["slope_K_MPa"])

    def test_cli_allows_last_crystal_switches_and_refuses_incompatible_inputs(self):
        rows = [reading("AB", .5, 1, 310, .02), reading("AB", .5, 2, 330, .02)]
        # At q=0.1, A is last at pressure 1 and B at pressure 2.
        pure = [anchor("A", 1, 310*(1+.1*log(2))), anchor("B", 1, 300),
                anchor("A", 2, 340), anchor("B", 2, 330*(1+.1*log(2)))]
        for payload, status in [(request(rows, pure), 0), (request(rows, pure[:-1]), 2),
                                (request(rows, pure+pure[:1]), 2), (request([], pure), 2),
                                (request([dict(rows[0], x_first=True)]), 2),
                                (request([dict(rows[0], pair=["A", "A"])]), 2),
                                (request([dict(rows[0], pressure_Pa=0)]), 2),
                                (request([dict(rows[0], temperature_K=[315, 310])]), 2),
                                (request([dict(rows[0], predicted_K=300)]), 2)]:
            proc = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"thermal.py"), "-"],
                                  input=json.dumps(payload), text=True, capture_output=True, timeout=10)
            self.assertEqual(proc.returncode, status, proc.stderr)
            out = json.loads(proc.stdout)
            self.assertFalse(out["admitted"])
            self.assertEqual(out["grants"], [])
            self.assertEqual(out["colour"], "Estimated")
            if status:
                self.assertEqual(out["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
                self.assertTrue(out["fix"])
            else:
                self.assertFalse(out["component"]["excluded"])
                self.assertEqual(out["common_shift"]["repeated_traces"], 1)

    def test_shared_shift_against_free_linear_program(self):
        from scipy.optimize import linprog
        rng = random.Random(129)
        for _ in range(20):
            rows, a, b = [], [], []
            for i, j in product(range(4), repeat=2):
                if rng.random() < .2:
                    continue
                row = reading("AB", (i+1)/5, j+1, 290+5*i+j+rng.randrange(6), rng.random())
                rows.append(row)
                v = [0]*9
                v[i] = v[4+j] = 1
                a.extend([v[:8]+[-1], [-k for k in v[:8]]+[-1]])
                lo, hi = row["temperature_K"]
                b.extend([hi, -lo])
            opt = linprog([0]*8+[1], A_ub=a, b_ub=b, bounds=[(None, None)]*8+[(0, None)])
            self.assertTrue(opt.success)
            out = solve(rows)["common_shift"]
            for value in out["minimum_extra_K"]:
                self.assertAlmostEqual(value, opt.fun, places=9)
            if out["excluded"]:
                subset = [rows[i] for i in out["conflicting_rows"]]
                self.assertEqual(solve(subset)["common_shift"]["minimum_extra_K"], out["minimum_extra_K"])

    def test_joint_component_against_enumerated_crystals_and_free_pure_points(self):
        from scipy.optimize import linprog
        rng = random.Random(334)
        keys = list(product("ABC", (1, 2)))
        pure = [anchor(k, p, 330+5*p+rng.randrange(8), 1.5) for k, p in keys]

        def possible(rows):
            # Keep Tm and R/S as independent unknowns, enumerate the last
            # crystals and solve all observed inequalities simultaneously.
            bounds = [a["temperature_K"] for a in pure]+[(0, None)]*3
            for assignment in product(range(2), repeat=len(rows)):
                a, b = [], []
                for row, last in zip(rows, assignment, strict=True):
                    lo, hi = row["temperature_K"]
                    x = row["x_first"]
                    for j, k in enumerate(row["pair"]):
                        for sign, t in ((1, hi), (-1, lo)):
                            if sign == -1 and j != last:
                                continue
                            v = [0]*9
                            v[keys.index((k, row["pressure_Pa"]))] = sign
                            v[6+"ABC".index(k)] = sign*t*log(1-x if j else x)
                            a.append(v)
                            b.append(sign*t)
                result = linprog([0]*9, A_ub=a, b_ub=b, bounds=bounds)
                self.assertIn(result.status, [0, 2])
                if result.success:
                    return True
            return False

        outcomes = set()
        for iteration in range(16):
            q = {k: rng.uniform(.03, .18) for k in "ABC"}
            rows = []
            for pair, p in [("AB", 1), ("AB", 2), ("BC", 1), ("AC", 2), ("CA", 1)]:
                x = rng.choice([.15, .4, .5, .7])
                t = max((pure[keys.index((k, p))]["temperature_K"][0]+1.5)/(1-q[k]*log(f))
                        for k, f in zip(pair, (x, 1-x)))
                rows.append(reading(pair, x, p, t, .2))
            if iteration % 2:
                rows[0]["temperature_K"] = [290, 291]
            out = solve(rows, pure)["component"]
            outcomes.add(out["excluded"])
            self.assertEqual(out["excluded"], not possible(rows))
            if out["excluded"]:
                self.assertFalse(possible([rows[i] for i in out["conflicting_rows"]]))
        self.assertEqual(outcomes, {True, False})

    def test_trace_fractions_and_repeated_observations(self):
        # A trace component and its almost-pure partner retain finite logarithms.
        rows = [reading("AB", 5e-324, 1, 300), reading("AB", 5e-324, 1, 302)]
        pure = [anchor("A", 1, 320), anchor("B", 1, 310)]
        result = solve(rows, pure)
        self.assertTrue(result["component"]["excluded"])
        self.assertEqual(result["common_shift"]["minimum_extra_K"], [1, 1])
        with self.assertRaises(DomainError):
            solve([reading("AB", .5, i+1, 300) for i in range(33)])

    def test_disconnected_pairwise_checks_miss_a_three_pressure_cycle(self):
        # Each composition sees two pressures. The increments around the
        # loop add to 6 K, requiring a 1 K expansion of all six readings.
        rows = [reading("AB", .2, 1, 300), reading("BA", .8, 2, 310),
                reading("AC", .3, 2, 300), reading("AC", .3, 3, 310),
                reading("BC", .4, 3, 314), reading("BC", .4, 1, 300)]
        result = solve(rows)
        self.assertIsNone(result["component"])
        test = result["common_shift"]
        self.assertTrue(test["excluded"])
        self.assertEqual(test["minimum_extra_K"], [1, 1])
        self.assertEqual(test["conflicting_rows"], list(range(6)))
        for i in range(6):
            self.assertFalse(solve(rows[:i]+rows[i+1:])["common_shift"]["excluded"])
        for row in rows:
            t = row["temperature_K"][0]
            row["temperature_K"] = [t-1, t+1]
        self.assertFalse(solve(rows)["common_shift"]["excluded"])

    def test_entropy_is_common_across_partners_and_pressures(self):
        pure = [anchor("A", 1, 350), anchor("A", 2, 375),
                anchor("B", 1, 190), anchor("C", 2, 195)]
        rows = [reading("AB", .5, 1, 350/(1+.1*log(2)), .01),
                reading("AC", .5, 2, 375/(1+.2*log(2)), .01)]
        for r in rows:
            self.assertFalse(solve([r], pure)["component"]["excluded"])
        conflict = solve(rows, pure)["component"]
        self.assertTrue(conflict["excluded"])
        self.assertEqual(conflict["conflicting_rows"], [0, 1])
        rows[1] = reading("AC", .5, 2, 375/(1+.1*log(2)), .01)
        self.assertFalse(solve(rows, pure)["component"]["excluded"])

    def test_three_readings_require_joint_entropy_constraints(self):
        # B and C melt too low to be last. The first two readings together
        # require q_A = 40 / (280 ln 5 - 320 ln 1.25), about 0.105.
        # The third allows at most 15 / (300 ln 2), about 0.072.
        # No single reading pins q_A, and every two-row problem is feasible.
        rows = [reading("AB", .8, 1, 320), reading("AB", .2, 1, 280), reading("AC", .5, 2, 300)]
        pure = [anchor("A", 1, 330, 30), anchor("B", 1, 190),
                anchor("A", 2, 307.5, 7.5), anchor("C", 2, 190)]
        for i in range(len(rows)):
            self.assertFalse(solve(rows[:i]+rows[i+1:], pure)["component"]["excluded"])
        conflict = solve(rows, pure)["component"]
        self.assertTrue(conflict["excluded"])
        self.assertEqual(conflict["conflicting_rows"], [0, 1, 2])
        pure[2]["temperature_K"][1] = 330
        self.assertFalse(solve(rows, pure)["component"]["excluded"])


if __name__ == "__main__":
    unittest.main()
