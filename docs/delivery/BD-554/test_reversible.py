"""Run with python3 -IB -W error docs/delivery/BD-554/test_reversible.py."""
from copy import deepcopy
from fractions import Fraction as F
from itertools import product
import json
from math import exp, log, sqrt
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import unittest

import numpy as np
from scipy.integrate import quad, solve_ivp

HERE = Path(__file__).parent
api = runpy.run_path(str(HERE / "reversible.py"))
fixture = runpy.run_path(str(HERE / "test_coexist.py"))["fixture"]
simulate, feed = api["simulate"], api["feed"]


def study():
    return feed["read"](HERE / "reversible.json")


def binary():
    v = study()
    v.pop("illustrative_g")
    for k, p in zip("ab", v["precursors"]):
        p.update(id=k, g_per_mol_sites=200)
    v.update(layers=[dict(name="film", slots=["a", "b"], cells=1, resistance_before=0)],
             age_s=0, plates_s_K_K=[[s, 300, 300] for s in (0, .1, .5, 5)], probe_s=.05,
             channels=[dict(ln_Af_kg_mol_s=0, Ef_kJ_mol=0, ln_Ar_per_s=log(.1), Er_kJ_mol=0)])
    v["material"]["initial_K"] = 300
    return v


def command(v):
    return simulate(v, fixture()[0])["command"]["layered"]


def normalization():
    record, receipt = fixture()
    record["basis_steps"] = [dict(basis="feed", members=list("ab")), dict(basis="part", members=["a"])]
    row = receipt["reports"][0]
    row.pop("balance_point")
    share = dict(lo="2/5", hi="3/5", unit="1")
    row.update(method="exact-monotone-ratio-extrema", residual_gap="0", normalization={
        "class": "AffineOverPositiveAffine", "total_over_scale_min_g": "16",
        "offset_over_scale": dict(lo="0", hi="0", unit="g"),
        "groups": [dict(group="part", members=["a"], feed_fraction=share.copy(), residual_gap="0")]})
    for s in row["slots"]:
        s["fraction_projection"] = share.copy()
    return record, row


class BalanceTests(unittest.TestCase):
    def test_endpoints_replay_and_tampering(self):
        r, w = normalization()
        before = deepcopy((r, w))
        result = simulate(binary(), r, weighing=w)
        self.assertEqual((r, w), before)
        self.assertEqual(result["inputs"]["formulation_id"], r["formulation_id"])
        for side, a in [("min", 8), ("max", 12)]:
            key = "film_" + side
            row = result["inputs"]["ratio_witnesses"][key]
            self.assertEqual(F(row["mass_ratio"]), F(a, 20-a))
            self.assertEqual(result["draws"][key]["grams"], dict(a=a, b=20-a))
        self.assertEqual(result["command"]["grams"], dict(a=10, b=10))
        for change in (lambda t: t["normalization"].update(total_over_scale_min_g="15"),
                       lambda t: t["normalization"]["groups"][0].update(members=["b"]),
                       lambda t: t["normalization"]["groups"][0]["feed_fraction"].update(hi="1"),
                       lambda t: t["normalization"]["offset_over_scale"].update(unit="mg"),
                       lambda t: t["slots"][0]["fraction_projection"].update(lo="0"),
                       lambda t: t.update(balance_point=None),
                       lambda t: t.update(recipe_blake3="b"*64)):
            wrong = deepcopy(w)
            change(wrong)
            with self.assertRaises(ValueError):
                simulate(binary(), r, weighing=wrong)

    def test_shared_calibration_against_exhaustive_corners(self):
        seed = 55401
        rng = Random(seed)
        for i in range(1000):
            def pair(lo, hi):
                return tuple(sorted(F(rng.randint(lo, hi), 10) for _ in range(2)))

            readings = [pair(10, 200) for _ in range(3)]
            scales, offsets = pair(8, 12), pair(-5, 5)
            points = feed["ratio_witnesses"]("abc", (readings, scales, offsets), "a", "b")
            corners = [(x*a+d)/(y*a+d) for x, y, a, d in product(*readings[:2], scales, offsets)]
            for point, limit in zip(points, [min(corners), max(corners)], strict=True):
                msg = f"seed {seed} case {i}"
                self.assertEqual(F(point["mass_ratio"]), limit, msg)
                a, d = F(point["scale"]), F(point["offset_g"])
                self.assertIn(a, scales, msg)
                self.assertIn(d, offsets, msg)
                for k, (lo, hi) in zip("abc", readings):
                    g = F(point["indicated_g"][k])
                    self.assertTrue(lo <= g <= hi, msg)
                    self.assertEqual(point["mass_g"][k], float(g*a+d), msg)

    def test_invalid_support_cannot_supply_a_ratio(self):
        with self.assertRaisesRegex(ValueError, "positive corrected mass"):
            list(feed["ratio_witnesses"]("ab", ([(1, 3), (1, 3)], (1, 1), (-1, 1)), "a", "b"))

    def test_matching_absent_ids_and_malformed_member_lists(self):
        for key in ("formulation_id", "document_blake3", "members", "steps"):
            r, w = normalization()
            if key == "formulation_id":
                r[key] = w[key] = None
            elif key == "document_blake3":
                r["input"][key] = w["recipe_blake3"] = "invalid"
            elif key == "members":
                w["normalization"]["groups"][0][key] = "a"
            else:
                r["basis_steps"][0]["members"] = "ab"
            with self.subTest(key=key), self.assertRaises(ValueError):
                simulate(binary(), r, weighing=w)

    def test_joint_sample_and_recipe_cannot_be_swapped(self):
        r, sample = fixture()
        out = simulate(binary(), r, sample)
        self.assertEqual(set(out["draws"]), {"row--2", "row-2"})
        for row in sample["reports"]:
            point = row["balance_point"]
            draw = out["draws"][point["source"]]
            self.assertEqual(draw["layered"]["sites_mol_kg"][0][0],
                             int(point["slots"][0]["corrected_g"])/4)
        sample["reports"][1]["balance_point"]["slots"][0]["fraction"] = "1"
        with self.assertRaisesRegex(ValueError, "close"):
            simulate(binary(), r, sample)
        r["slots"][0]["ingredient"]["id"] = "b"
        with self.assertRaisesRegex(ValueError, "identity"):
            simulate(binary(), r)

    def test_premix_cannot_be_silently_repartitioned(self):
        r, _ = fixture()
        v = study()
        v.pop("illustrative_g")
        r["slots"] = []
        ops = []
        for l in v["layers"]:
            slots = deepcopy(fixture()[0]["slots"])
            for s, name, key in zip(slots, l["slots"], "AB"):
                s.update(name=name, package=l["name"])
                s["ingredient"]["id"] = key
            r["slots"].extend(slots)
            ops.append(dict(kind="mix", label="premix", inputs=l["slots"].copy()))
        r["route"] = dict(operations=ops, operation_count=2, input_binding=None, final_streams=None)
        r["bases"]["feed"].update(total="40", fractions={s["name"]: "1/4" for s in r["slots"]})
        self.assertEqual(len(api["batches"](v, r, None, None)[1]), 4)
        x, y = v["layers"]
        x["slots"][1], y["slots"][1] = y["slots"][1], x["slots"][1]
        with self.assertRaisesRegex(ValueError, "premix"):
            simulate(v, r)


def dry_card(v, share=.5):
    return dict(origin="measured", phase="homogeneous_dry", precursors=deepcopy(v["precursors"]),
                mass_fraction_A=share, conversion_A=[0, 1], tg_K=[250, 270], method="DSC",
                source="synthetic test only", margin_K=10, dry_kg_m3=980, density_source="assumption")


class NetworkTests(unittest.TestCase):
    def test_mass_average_cannot_hide_a_disconnected_cell(self):
        actual = api["summarize"](np.array([[1, .5, 1., .5], [0., 0., 0., 0.]]), [3., 1.])
        self.assertEqual(actual["strand_mol_kg"], .75)
        self.assertEqual(actual["min_cell_strand_mol_kg"], 0.)
        self.assertFalse(actual["all_cells_have_strands"])
        self.assertEqual(actual["junction_mol_kg"], .375)
        self.assertEqual(actual["phantom_strand_mol_kg"], .375)
        self.assertEqual(actual["gel_mass_fraction"], .75)
        self.assertIsNone(actual["min_cell_strand_ratio_to_reference"])
        counts = np.array([[1, .5, 1., .5], [1., .25, .5, .25]])
        for start, expected in [([4., .5], .25), ([0., 1.], None), ([.5, .25], 2.)]:
            report = api["summarize"](counts, [3., 1.], np.array(start))
            self.assertEqual(report["min_cell_strand_ratio_to_reference"], expected)

    def test_complete_networks_and_degenerate_limits(self):
        counts = api["backbone"]
        self.assertEqual(counts(2., 2., 2., 2, 4, .5), (1, .5, 1, .5))
        self.assertEqual(counts(3., 3., 3., 3, 3, .3), (1, 2, 3, 1))
        for args in [(1, 1, 1, 2, 2), (1, 1, 3, 2, 4), (.1, 1, 1, 4, 5), (0, 1, 1, 6, 4)]:
            self.assertEqual(counts(*args, .5), (0, 0, 0, 0))

    def test_rounded_critical_conversions_have_no_strands(self):
        for f, g in product(range(2, 17), repeat=2):
            branches = (f-1)*(g-1)
            p = sqrt(1/branches)
            self.assertEqual(api["infinite_paths"](p, p, f, g), (0., 0.))
            for a, b in [(1., 1.), (2., 2.5)]:
                c = sqrt(a*b/branches)
                if c < min(a, b):
                    self.assertEqual(api["backbone"](c, a, b, f, g, .5), (0., 0., 0., 0.))
                    self.assertGreater(api["backbone"](c+1e-8, a, b, f, g, .5)[2], 0.)

    def test_fast_heat_near_saturation_on_refined_steps(self):
        # Seed 55413 case 16. A coarse IVP step can drift below the surviving inventory.
        v = binary()
        hot = 400.62861808745305
        v.update(age_s=86400, plates_s_K_K=[[0, 300, 300], [3, hot, hot], [10, hot, hot]])
        v["channels"][0].update(ln_Ar_per_s=25.281937470749618, Er_kJ_mol=119.8644625168148)
        a, b = [command(dict(v, probe_s=step)) for step in (.1, .05)]
        for x, y in zip(a["knots"], b["knots"], strict=True):
            np.testing.assert_allclose(x["surviving_mol_kg"], y["surviving_mol_kg"], atol=1e-10, rtol=0.)
            for k in x, y:
                self.assertLessEqual(k["surviving_mol_kg"][0][0], k["extent_mol_kg"][0][0]+1e-8)

    def test_explicit_path_patterns_and_family_symmetry(self):
        # Iterate extinction probabilities and enumerate the actual sets of active arms.
        for f, g in product(range(2, 6), repeat=2):
            u = v = 0.
            for _ in range(1000):
                u, v = 1-.9*(1-v**(g-1)), 1-.75*(1-u**(f-1))
            junctions = arms = 0.
            for m, h, q in [(1, f, u), (1.2, g, v)]:
                for pattern in product((0, 1), repeat=h):
                    degree = sum(pattern)
                    if degree >= 3:
                        amount = m/h * (1-q)**degree * q**(h-degree)
                        junctions += amount
                        arms += degree*amount
            expected = (1-.2*u**f-.8*v**g, junctions, arms/2, arms/2-junctions)
            for args in [(1, 1.2, f, g, .2), (1.2, 1, g, f, .8)]:
                np.testing.assert_allclose(api["backbone"](.9, *args), expected, atol=1e-13)

    def test_passive_first_break_and_exact_loss_time(self):
        v = binary()
        v.update(age_s=2, track_from_knot=1, ineffective=[0, 1])
        out = command(v)
        knots = out["knots"]
        self.assertIsNone(knots[0]["surviving_mol_kg"])
        c = knots[1]["extent_mol_kg"][0][0]
        for knot in knots[1:]:
            old = knot["surviving_mol_kg"][0][0]
            self.assertAlmostEqual(old, c*exp(-.1*(knot["time_s"]-.1)), places=12)
            self.assertLessEqual(old, knot["extent_mol_kg"][0][0])
        film, empty = [case["layers"]["film"] for case in out["cases"]]
        self.assertIsNone(film["surviving_network_at_knots"][0])
        self.assertIsNone(film["network_at_knots"][0]["min_cell_strand_ratio_to_reference"])
        self.assertEqual(film["surviving_network_at_knots"][1]["min_cell_strand_ratio_to_reference"], 1.)
        self.assertEqual(film["surviving_network_at_knots"][-1]["min_cell_strand_ratio_to_reference"], 0.)
        self.assertEqual(film["events_by_cell"], [[]])
        self.assertEqual(film["above_at_reference"], [True])
        (lo, hi), = film["first_survivor_loss_interval_s_by_cell"]
        self.assertLessEqual(hi-lo, .0500001)
        self.assertTrue(lo <= .1 + 10*log(c*sqrt(3)/2.5) <= hi)
        self.assertEqual(empty["above_at_reference"], [False])
        self.assertEqual(empty["first_survivor_loss_interval_s_by_cell"], [None])
        v["track_from_knot"] = 3
        later = command(v)
        self.assertEqual(later["cases"][0]["layers"]["film"]["first_survivor_loss_interval_s_by_cell"], [None])
        self.assertEqual(later["knots"][-1]["surviving_mol_kg"], knots[-1]["extent_mol_kg"])
        for left, right in zip(knots, later["knots"], strict=True):
            for item in left, right:
                item.pop("surviving_mol_kg")
            self.assertEqual(left, right)

    def test_reforming_after_unreacted_start_never_creates_old_bonds(self):
        out = command(binary())
        film = out["cases"][0]["layers"]["film"]
        self.assertGreater(film["network_at_knots"][-1]["strand_mol_kg"], 0)
        self.assertIsNone(film["network_at_knots"][-1]["min_cell_strand_ratio_to_reference"])
        for sample in film["surviving_network_at_knots"]:
            self.assertEqual(sample["strand_mol_kg"], 0.)

    def test_parallel_hazards_against_adaptive_quadrature_across_blocks(self):
        slopes = np.array([120., -80.])
        sol = solve_ivp(lambda t, y: slopes, (0, 1), [300., 410.], dense_output=True)
        times = np.linspace(0., 1., 1137)
        rates = np.array([[0., 0.], [0., 0.], [30., 32.], [102., 108.]])
        bonds = np.array([[.12, .02], [.05, .09]])
        starts = []
        for start, history in api["retention_history"](sol, times, rates, bonds):
            starts.append(start)
            self.assertTrue(np.all(np.diff(history, axis=2) <= 0))
            for i, j in product(range(2), repeat=2):
                end = times[start + history.shape[-1]]
                def hazard(t):
                    temp = [300., 410.][j]+slopes[j]*t
                    return exp(rates[2, i]-1000*rates[3, i]/(feed["R"]*temp))
                exact = bonds[i, j]*exp(-quad(hazard, 0., end)[0])
                self.assertAlmostEqual(history[i, j, -1], exact, places=12)
        self.assertEqual(starts, [0, 512, 1024])

    def test_estimated_shear_uses_independent_dry_density_and_actual_conversion(self):
        v = binary()
        card = dry_card(v)
        card["conversion_A"] = [.7, 1]
        v["dry_response"] = {"film": card}
        out = command(v)
        film = out["cases"][0]["layers"]["film"]
        shear = film["frozen_shear_at_knots"]
        self.assertEqual(shear[0]["refusal"], "FCHEM-RUNG-PLATEAU-PREMISE")
        counts = film["network_at_knots"][-1]
        for kind, key in [("affine", "strand_mol_kg"), ("phantom", "phantom_strand_mol_kg")]:
            expected = 980*feed["R"]*300*counts[key]
            self.assertGreater(expected, 0.)
            self.assertAlmostEqual(shear[-1][kind+"_Pa_by_cell"][0], expected)
        self.assertEqual(out["knots"], command(binary())["knots"])

    def test_mechanical_refusal_keeps_chemistry(self):
        v = binary()
        baseline = command(v)["cases"][0]["layers"]["film"]["network_at_knots"]
        for bad in [dict(origin="predicted"), dict(phase="wet"), dict(margin_K=0), dict(margin_K=30),
                    dict(mass_fraction_A=.51), dict(precursors=list(reversed(v["precursors"]))),
                    dict(precursors=[v["precursors"][0], dict(v["precursors"][1], functionality=5)])]:
            v["dry_response"] = {"film": dict(dry_card(v), **bad)}
            with self.subTest(bad=bad):
                film = command(v)["cases"][0]["layers"]["film"]
                self.assertEqual(film["network_at_knots"], baseline)
                for row in film["frozen_shear_at_knots"]:
                    self.assertEqual(row["refusal"], "FCHEM-RUNG-PLATEAU-PREMISE")
                    self.assertNotIn("affine_Pa_by_cell", row)

    def test_one_cold_cell_blocks_the_layer(self):
        v = binary()
        card = dry_card(v)
        counts = np.array([[1., .5, 1., .5]]*2)
        for temps in ([280., 320.], [320., 279.]):
            out = api["dry_response"](card, v, .5, np.array(temps), np.ones(2), counts)
            self.assertEqual(out["refusal"], "FCHEM-RUNG-PLATEAU-PREMISE")
        valid = api["dry_response"](card, v, .5, np.array([281., 320.]), np.ones(2), counts)
        a, b = valid["affine_Pa_by_cell"]
        self.assertAlmostEqual(a/b, 281/320)

    def test_controls_and_weighings_require_their_own_mechanical_scope(self):
        v = binary()
        v["dry_response"] = dict(film=dry_card(v))
        out = simulate(v, *fixture())
        for result in out["draws"].values():
            film = result["layered"]["cases"][0]["layers"]["film"]
            self.assertIn("refusal", film["frozen_shear_at_knots"][-1])
        v = study()
        v["dry_response"] = dict(interface=dry_card(v, 6/22))
        runs = simulate(v)["command"]
        for key in "layered", "pooled_control":
            layers = runs[key]["cases"][0]["layers"]
            self.assertNotIn("frozen_shear_at_knots", layers["body"])
            skin = layers["interface"]
            self.assertEqual("refusal" in skin["frozen_shear_at_knots"][0], key == "pooled_control")
            self.assertTrue(skin["network_at_knots"][2]["all_cells_have_strands"])
            self.assertEqual(skin["surviving_network_at_knots"][2]["strand_mol_kg"], 0.)
            self.assertTrue(all(skin["first_survivor_loss_interval_s_by_cell"]))

    def test_malformed_cards_and_knot_indices(self):
        v = binary()
        for bad in [dict(dry_kg_m3=True), dict(method=""), dict(tg_K=[300, 200]),
                    dict(conversion_A=[0., 1.1]), dict(density_source=None), dict(precursors=["a", "b"])]:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                command(dict(v, dry_response=dict(film=dict(dry_card(v), **bad))))
        for i in (True, -1, .5, 4):
            with self.assertRaisesRegex(ValueError, "track_from_knot"):
                command(dict(v, track_from_knot=i))


class PhysicsTests(unittest.TestCase):
    def test_exact_mass_action_time_and_crossing(self):
        # c' = (2.5 - c)^2 - 0.1 c. Closed solution with roots lo, hi.
        lo, hi = [(5.1 + sign*sqrt(5.1**2-25))/2 for sign in (-1, 1)]
        out = command(binary())
        for knot in out["knots"]:
            e = exp((lo-hi)*knot["time_s"])
            c = lo*(1-e)/(1-e*lo/hi)
            self.assertAlmostEqual(knot["extent_mol_kg"][0][0], c, delta=2e-8)
            self.assertAlmostEqual(knot["equilibrium_total_mol_kg"][0], lo)
            self.assertEqual(knot["temperature_K"], [300])
        critical = 2.5/sqrt(3)
        t = log(lo*(hi-critical)/(hi*(lo-critical)))/(hi-lo)
        event, = out["cases"][0]["layers"]["film"]["events_by_cell"][0]
        self.assertEqual(event["change"], "gain")
        self.assertAlmostEqual(event["time_s"], t, delta=1e-7)
        self.assertLess(out["peak_abs_balance_J_m2"], 1e-8)

    def test_equilibrium_limits_and_parallel_channels(self):
        rates = np.array([[log(2), log(3)], [0, 0], [0, 0], [0, 0]])
        a, b = np.array([1., 3., 2.]), np.array([3., 1., 2.])
        c = api["equilibrium_extent"](a, b, rates, np.full(3, 300.))
        np.testing.assert_allclose(c, 5*(a-c)*(b-c), atol=1e-12)
        cold = np.full(3, 100.)
        weak = np.array([[-80.], [300.], [80.], [0.]])
        low = api["equilibrium_extent"](a, b, weak, cold)
        self.assertTrue(np.all((0 < low) & (low < 1e-200)))
        high = api["equilibrium_extent"](a, b, weak[[2, 3, 0, 1]], cold)
        np.testing.assert_allclose(high, np.minimum(a, b))

    def test_heat_sign_units_and_one_sided_energy(self):
        v = binary()
        v.update(rear_resistance=None)
        v["layers"][0]["resistance_before"] = .05
        v["channels"][0].update(Er_kJ_mol=10, ln_Ar_per_s=log(.1)+10000/(300*feed["R"]))
        out = command(v)
        for knot in out["knots"][1:]:
            t = knot["temperature_K"][0]
            self.assertGreater(t, 300)
            self.assertLess(knot["net_in_J_m2"], 0)
            self.assertAlmostEqual(knot["net_in_J_m2"],
                                   200*(1.6*(t-300)-10*knot["extent_mol_kg"][0][0]), delta=1e-5)
        # The rear trace has no effect when insulated.
        for row in v["plates_s_K_K"]:
            row[2] += 50
        self.assertEqual(command(v), out)

    def test_linear_stoichiometric_case_and_long_staircase(self):
        v = binary()
        v["precursors"][1]["functionality"] = 2
        v["plates_s_K_K"] = [[i, 300+i//2, 300+i//2] for i in range(76)]
        v["probe_s"] = 1
        v["channels"][0].update(ln_Af_kg_mol_s=10, ln_Ar_per_s=-50)
        result = command(v)
        self.assertEqual(len(result["knots"]), 76)
        for case in result["cases"]:
            region = case["layers"]["film"]
            self.assertEqual(region["initially_above"], [False])
            self.assertEqual(region["events_by_cell"], [[]])
            self.assertEqual(set(region["gel_mass_fraction_at_knots"]), {0.})
            self.assertLessEqual(region["max_index"], 1.)

    def test_saved_inputs_survive_parameter_sweep(self):
        v = binary()
        v.update(illustrative_g=dict(a=10, b=10))
        r = simulate(v)
        v["layers"][0]["cells"] = 2
        v["illustrative_g"]["a"] = 40
        self.assertEqual(r["protocol"]["layers"][0]["cells"], 1)
        self.assertEqual(r["command"]["grams"]["a"], 10)

    def test_gel_mass_against_branch_iteration(self):
        for f, g, p, q in [(2, 2, 1, 1), (3, 2, .8, .8), (2, 4, .91, .63), (6, 5, .55, .36),
                            (2, 4, .6, .4), (2, 3, 1., 1.)]:
            u, v = 0., 0.
            if f == g == 2:
                u = v = 1.
            for _ in range(2000):
                u, v = 1-p+p*v**(g-1), 1-q+q*u**(f-1)
            self.assertAlmostEqual(api["gel_mass"](p, q, f, g, .6), 1-.6*u**f-.4*v**g, places=11)

    def test_same_inventory_control_and_refinement(self):
        v = study()
        v["ineffective"].append(1.)
        coarse = simulate(v)["command"]
        for layer in v["layers"]:
            layer["cells"] *= 2
        v["probe_s"] /= 2
        fine = simulate(v)["command"]
        for result in (coarse, fine):
            for run in result["layered"], result["pooled_control"]:
                grams = np.asarray(run["mass_g_m2"])*v["area_m2"]
                np.testing.assert_allclose(np.asarray(run["sites_mol_kg"]) @ grams * [.2, .25], [43, 67])
                self.assertLess(run["peak_abs_balance_J_m2"], .01)
                insensitive = run["cases"][-1]["layers"]["interface"]
                self.assertEqual(set(insensitive["gel_mass_fraction_at_knots"]), {0})
            for region in result["pooled_control"]["cases"][0]["layers"].values():
                self.assertGreater(region["min_index"], 1)
                self.assertFalse(any(region["events_by_cell"]))
        for i in (0, 1, 2):
            rows = [r["layered"]["cases"][i]["layers"]["interface"]["events_by_cell"]
                    for r in (coarse, fine)]
            for events in rows[0]+rows[1]:
                self.assertEqual([e["change"] for e in events], ["loss", "gain", "loss"])
            for k in range(3):
                times = [np.mean([ev[k]["time_s"] for ev in row]) for row in rows]
                self.assertAlmostEqual(*times, delta=.1)

    def test_absence_of_hold_and_history_matter(self):
        v = study()
        v["plates_s_K_K"] = [v["plates_s_K_K"][0], v["plates_s_K_K"][1],
                              [2412, 388.15, 388.15], [3012, 388.15, 388.15]]
        out = simulate(v)["command"]["layered"]
        # Independent Radau integration of the uniform heat stencil and two channel equations.
        # This synthetic model can recover without a dwell only at the lowest tested loss.
        expected = [[[357.98447, 1192.44148, 1924.41937], [358.67278, 1193.12076, 1924.86471]],
                    [[293.57586], [294.10914]], [[274.41466], [274.89510]]]
        for case, cells in zip(out["cases"], expected, strict=True):
            events = case["layers"]["interface"]["events_by_cell"]
            for row, times in zip(events, cells, strict=True):
                self.assertEqual([e["change"] for e in row], ["loss", "gain", "loss"][:len(times)])
                np.testing.assert_allclose([e["time_s"] for e in row], times, rtol=0, atol=.001)
        v["age_s"] = 0
        fresh = simulate(v)["command"]["layered"]
        self.assertGreater(min(out["knots"][0]["extent_mol_kg"][0]), 0)
        self.assertEqual(max(fresh["knots"][0]["extent_mol_kg"][0]), 0)


class CommandTests(unittest.TestCase):
    def test_invalid_protocol(self):
        for change in (lambda v: v.update(ineffective=[True, 0]),
                       lambda v: v.update(ineffective=[.1]),
                       lambda v: v.update(age_s=-1),
                       lambda v: v.update(probe_s=1e-9),
                       lambda v: v.update(probe_s=5e-324),
                       lambda v: v["layers"][0].update(name="body"),
                       lambda v: v.update(plates_s_K_K=[[0, 300, 300]]*129),
                       lambda v: v.update(unknown=1),
                       lambda v: v["layers"][0].update(cells=49),
                       lambda v: v["layers"][1].update(slots=v["layers"][0]["slots"]),
                       lambda v: v["material"].update(melt=[[300, 1]]),
                       lambda v: v["plates_s_K_K"][1].__setitem__(0, 0),
                       lambda v: v["channels"][0].update(Ef_kJ_mol=float("nan"))):
            v = study()
            change(v)
            with self.assertRaises(ValueError):
                simulate(v)

    def test_command_and_duplicate_key_refusal(self):
        def invoke(doc):
            p = subprocess.run([sys.executable, "-IB", "-W", "error", str(HERE/"reversible.py"), "/dev/stdin"],
                               input=doc, text=True, capture_output=True, check=False, timeout=30)
            self.assertEqual(p.stderr, "")
            try:
                return p.returncode, json.loads(p.stdout)
            except json.JSONDecodeError as err:
                self.fail(f"reversible.py exited {p.returncode} with invalid JSON at character {err.pos}")

        code, report = invoke((HERE/"reversible.json").read_text())
        self.assertEqual(code, 0)
        self.assertEqual(report["colour"], "Estimated")
        self.assertFalse(report["admitted"] or report["grants"])
        self.assertEqual(len(report["command"]["layered"]["knots"]), 5)
        v = study()
        v["track_from_knot"] = True
        code, err = invoke(json.dumps(v))
        self.assertEqual(code, 2)
        self.assertIn("track_from_knot", err["reason"])
        self.assertNotIn("command", err)
        code, err = invoke('{"age_s":1, "age_s":2}')
        self.assertEqual(code, 2)
        self.assertIn("duplicate", err["reason"])
        self.assertEqual(err["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertNotIn("command", err)


if __name__ == "__main__":
    unittest.main(verbosity=2)
