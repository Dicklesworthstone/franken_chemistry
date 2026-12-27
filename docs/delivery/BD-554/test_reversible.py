"""Run with python3 -IB -W error docs/delivery/BD-554/test_reversible.py."""
import json
import runpy
import subprocess
import sys
import unittest
from copy import deepcopy
from fractions import Fraction as F
from itertools import product
from math import exp, log, sqrt
from pathlib import Path
from random import Random
from unittest.mock import patch

import numpy as np
from scipy.integrate import BDF, quad, solve_ivp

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
                def hazard(t, i=i, j=j):
                    temp = [300., 410.][j]+slopes[j]*t
                    return exp(rates[2, i]-1000*rates[3, i]/(feed["R"]*temp))
                exact = bonds[i, j]*exp(-quad(hazard, 0., end)[0])
                self.assertAlmostEqual(history[i, j, -1], exact, places=12)
        self.assertEqual(starts, [0, 512, 1024])

    def test_retention_visits_every_gauss_node_once_per_block(self):
        sol = solve_ivp(lambda t, y: -0.1*y, (0, 1), [325., 375.], dense_output=True,
                        method=api["_FilmBDF"], rtol=1e-10, atol=1e-13)
        self.assertTrue(sol.success)
        times = np.linspace(0., 1., 521)**2
        rates = np.array([[0.], [0.], [30.], [102.]])
        with patch.object(sol, "sol", wraps=sol.sol) as dense:
            blocks = list(api["retention_history"](sol, times, rates, np.ones((1, 2))))
        self.assertEqual([(start, data.shape) for start, data in blocks],
                         [(0, (1, 2, 512)), (512, (1, 2, 8))])
        self.assertEqual(dense.call_count, len(blocks))
        actual = np.concatenate([call.args[0] for call in dense.call_args_list])
        nodes, _ = np.polynomial.legendre.leggauss(3)
        expected = times[:-1, None] + np.diff(times)[:, None]*(1+nodes)/2
        np.testing.assert_allclose(np.sort(actual), expected.ravel(), rtol=0., atol=3e-16)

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
    def test_real_newton_solve_pivots_and_refuses_invalid_vectors(self):
        matrix = np.array([[0., 2., 5.], [7., 1., 4.], [2., 3., 1.]])
        solver = api["_FilmBDF"](lambda t, y: -y, 0., np.ones(3), 1., jac=-np.eye(3))
        factors = solver.lu(matrix.copy())
        for expected in (np.array([1., -2., 3.]), np.array([0., 5., -1.])):
            answer = solver.solve_lu(factors, matrix @ expected)
            np.testing.assert_allclose(answer, expected, atol=1e-14, rtol=0.)
        for rhs in (np.ones((3, 1)), np.ones(2), np.array([1., 2., np.nan]), np.array([1., np.inf, 3.])):
            with self.subTest(rhs=rhs), self.assertRaisesRegex(ValueError, "right-hand side"):
                solver.solve_lu(factors, rhs)

    def test_isothermal_plate_limits_do_not_probe_outside_temperature_domain(self):
        # No activation energies or reaction heat. All three baths must
        # produce the same chemistry, including at the closed endpoints.
        v = binary()
        reference = command(v)
        v["illustrative_g"] = dict(a=10, b=10)
        for t in (100, 1499.99999, 1500):
            v["material"]["initial_K"] = t
            v["plates_s_K_K"] = [[s, t, t] for s, _, _ in v["plates_s_K_K"]]
            code, report = invoke_cli(self, json.dumps(v))
            self.assertEqual(code, 0, (t, report.get("reason")))
            result = report["command"]["layered"]
            for expected, actual in zip(reference["knots"], result["knots"], strict=True):
                self.assertEqual(actual["temperature_K"], [t])
                self.assertEqual(actual["net_in_J_m2"], 0)
                np.testing.assert_allclose(actual["extent_mol_kg"], expected["extent_mol_kg"], atol=1e-12)
        # An actually out-of-range boundary must still fail.
        v["plates_s_K_K"][-1][2] = 1500.00001
        code, error = invoke_cli(self, json.dumps(v))
        self.assertEqual(code, 2)
        self.assertIn("plate times and temperatures", error["reason"])
        self.assertNotIn("command", error)

    def test_coupled_jacobian_matches_complex_step_on_unequal_cells(self):
        v = study()
        for layer in v["layers"]:
            layer["cells"] = 1
        col, (a, b), _ = api["column"](v, v["illustrative_g"], False)
        f = np.array([[1., 2.], [.5, 4.]])
        r = np.array([[.1, .3], [.2, .05]])
        dh = np.array([-4., 7.])
        z = np.array([[.1, .2], [.25, .15]])
        alpha = np.array([[.3, .5], [.1, .2]])
        beta = np.array([[.2, .3], [.4, .5]])

        def rhs(state):
            dt = state[:2]
            bonds = state[2:-1].reshape(2, 2)
            total = bonds.sum(axis=0)
            rate = (f+alpha*dt)*(a-total)*(b-total)-(r+beta*dt)*bonds
            flux = -col.g*np.diff(np.r_[0, dt, 0])
            heat = (-np.diff(flux)/col.mass-dh@rate)/col.cp
            return np.r_[heat, rate.ravel(), flux[0]-flux[-1]]

        total = z.sum(axis=0)
        slope = -f*(a+b-2*total)
        thermal = alpha*(a-total)*(b-total)-beta*z
        base = np.r_[0., 0., z.ravel(), 0.]
        expected = np.array([rhs(base+1e-20j*d).imag/1e-20 for d in np.eye(len(base))]).T
        jac = api["_film_jacobian"]
        np.testing.assert_allclose(jac(col, slope, r, thermal, dh), expected, atol=1e-12, rtol=1e-12)
        np.testing.assert_allclose(jac(col, slope, r), expected[2:-1, 2:-1], atol=1e-12, rtol=1e-12)

    def test_parallel_channel_split_preserves_pulse_heat_and_survivors(self):
        v = study()
        v["plates_s_K_K"] = [[0, 298.15, 298.15], [10, 360, 290], [100, 360, 290]]
        split = deepcopy(v)
        split["channels"] = [dict(row, ln_Af_kg_mol_s=row["ln_Af_kg_mol_s"]-log(2))
                             for row in 2*v["channels"]]
        base, halves_run = simulate(v)["command"], simulate(split)["command"]
        for layout in ("layered", "pooled_control"):
            reference, actual = base[layout], halves_run[layout]
            for old, new in zip(reference["knots"], actual["knots"], strict=True):
                for field in ("extent_mol_kg", "surviving_mol_kg"):
                    halves = np.array(new[field])
                    np.testing.assert_allclose(halves[:2]+halves[2:], old[field], atol=5e-8, rtol=0)
                np.testing.assert_allclose(old["temperature_K"], new["temperature_K"], atol=1e-6, rtol=0)
                self.assertAlmostEqual(old["net_in_J_m2"], new["net_in_J_m2"], delta=.01)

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


def pulse_study(stop=150):
    v = feed["read"](HERE / "pulse-study.json")
    for plate in v["plates_s_K_K"][2:]:
        plate[0] += stop-150
    return v


def pulse_batches(v):
    """Two premixes, same total in each draw. Move one gram between the skin slots."""
    recipe, sample = fixture()
    masses = v.pop("illustrative_g")
    operations = []
    slots = []
    for layer in v["layers"]:
        operations.append(dict(kind="mix", label="premix", inputs=layer["slots"].copy()))
        for name, card in zip(layer["slots"], v["precursors"], strict=True):
            slot = deepcopy(recipe["slots"][0])
            slot.update(package=layer["name"], name=name)
            slot["ingredient"]["id"] = card["id"]
            slot["commanded_amount"]["value"] = str(masses[name])
            slots.append(slot)
    recipe.update(slots=slots, route=dict(operations=operations, operation_count=2,
                                           input_binding=None, final_streams=None))
    recipe["bases"]["feed"].update(total="110", fractions={k: str(F(g, 110)) for k, g in masses.items()})
    for i, row in enumerate(sample["reports"]):
        row["slots"] = [dict(slot=k, programmed_g=str(g), indicated=dict(lo=str(g-1), hi=str(g+1), unit="g"))
                        for k, g in masses.items()]
        row["corrected_total"].update(lo="106", hi="114")
        weights = dict(masses, skin_A=6+i, skin_B=16-i)
        points = [dict(slot=k, indicated_g=str(g), corrected_g=str(g), fraction=str(F(g, 110)))
                  for k, g in weights.items()]
        row["balance_point"].update(slots=points, corrected_total_g="110")
    return recipe, dict(sample=sample, counts={"row--2": 1, "row-2": 3}, source="illustrative counts")


def invoke_cli(test, doc, study_path="/dev/stdin", *extra):
    p = subprocess.run([sys.executable, "-IB", "-W", "error", str(HERE/"reversible.py"),
                        str(study_path), *extra],
                       input=doc, text=True, capture_output=True, check=False, timeout=30)
    test.assertEqual(p.stderr, "")
    try:
        return p.returncode, json.loads(p.stdout)
    except json.JSONDecodeError as err:
        test.fail(f"reversible.py exited {p.returncode} with invalid JSON at character {err.pos}")


class PulseTests(unittest.TestCase):
    criteria = dict(skin="interface", body="body", interrupt_knot=2,
                    minimum_skin_recovery=.5, minimum_body_retention=.1)

    def test_interruption_and_recovery_share_one_observation(self):
        v = pulse_study()
        request = deepcopy(self.criteria)
        result = simulate(v, pulse=request)
        pulse = result.pop("pulse")
        self.assertEqual(result, simulate(v))
        request["interrupt_knot"] = 0
        self.assertEqual(pulse["criteria"], self.criteria)
        self.assertEqual(pulse["first_shared_knot"], dict(layered=6, pooled_control=None, layered_only=6))
        self.assertEqual([r["since_interrupt_s"] for r in pulse["observations"]], [10, 7210, 18010, 36010])
        for point in pulse["observations"]:
            self.assertEqual(point["shared"]["layered"], point["knot"] == 6)
            for case in point["cases"]:
                self.assertNotIn("empirical_fraction", case)
                self.assertTrue(case["command"]["layered"]["all_skin_off"])
                self.assertFalse(case["command"]["pooled_control"]["passes"])
        # With this retention floor the weakest body cell has fallen below the
        # threshold by the first observation with sufficient skin recovery.
        strict = dict(self.criteria, minimum_body_retention=.36)
        score = api["pulse_observations"](result, strict, None)
        last = [r["cases"][-1]["command"]["layered"] for r in score["observations"]]
        self.assertTrue(last[-2]["body_retained"] and last[-1]["skin_recovered"])
        self.assertFalse(last[-2]["skin_recovered"] or last[-1]["body_retained"])
        self.assertIsNone(score["first_shared_knot"]["layered"])

    def test_original_strands_and_nonzero_reference_required_even_at_zero_floors(self):
        v = study()
        v["ineffective"] = [0, 1]
        v["track_from_knot"] = 1
        request = dict(self.criteria, minimum_skin_recovery=0, minimum_body_retention=0)
        result = simulate(v, pulse=request)
        pulse = result["pulse"]
        self.assertEqual(pulse["reference_s"], 252)
        alive, absent = pulse["observations"][0]["cases"]
        body = result["command"]["layered"]["cases"][0]["layers"]["body"]
        self.assertTrue(body["network_at_knots"][3]["all_cells_have_strands"])
        self.assertEqual(alive["command"]["layered"]["body_retention"], 0)
        self.assertFalse(alive["command"]["layered"]["body_retained"])
        missing = absent["command"]["layered"]
        self.assertIsNone(missing["skin_recovery"])
        self.assertIsNone(missing["body_retention"])
        self.assertFalse(missing["connected_at_reference"] or missing["passes"])

    def test_whole_batch_frequencies_exclude_nominal_and_pair_the_control(self):
        v = pulse_study()
        recipe, receipt = pulse_batches(v)
        result = simulate(v, recipe, empirical=receipt, pulse=self.criteria)
        pulse = result["pulse"]
        case = pulse["observations"][-1]["cases"][0]
        self.assertTrue(case["command"]["layered_only"])
        self.assertTrue(case["draws"]["row--2"]["layered_only"])
        self.assertFalse(case["draws"]["row-2"]["layered_only"])
        self.assertEqual(case["empirical_fraction"], dict(layered="1/4", pooled_control="0", layered_only="1/4"))
        self.assertIsNone(pulse["first_shared_knot"]["layered"])
        self.assertEqual([r["ineffective"] for r in pulse["observations"][-1]["cases"]], v["ineffective"])

    def test_invalid_pulse_before_integration(self):
        v = pulse_study()
        v["track_from_knot"] = 1
        for change in (dict(extra=1), dict(body="interface"), dict(skin=[]), dict(body="absent"),
                       dict(interrupt_knot=True), dict(interrupt_knot=1), dict(interrupt_knot=6),
                       dict(interrupt_knot=2.), dict(minimum_skin_recovery=float("nan")),
                       dict(minimum_body_retention=True), dict(minimum_skin_recovery=-.1),
                       dict(minimum_body_retention=1.01)):
            with self.subTest(change=change), self.assertRaises(ValueError):
                simulate(v, pulse=dict(self.criteria, **change))

    def test_refinement_catches_one_connected_cell_and_does_not_shift_the_plate_time(self):
        v = pulse_study()
        before = deepcopy(v)
        output = simulate(v, pulse=self.criteria, refine_by=2)
        self.assertEqual(v, before)
        comparison = output.pop("refinement")
        self.assertEqual(output, simulate(v, pulse=self.criteria))
        fine = comparison["refined"]
        self.assertEqual(comparison["factor"], 2)
        for layer in v["layers"]:
            layer["cells"] *= 2
        v["probe_s"] /= 2
        self.assertEqual(fine, simulate(v, pulse=self.criteria))
        skin = fine["command"]["layered"]["cases"][0]["layers"]["interface"]
        self.assertEqual(skin["network_at_knots"][2]["min_cell_strand_mol_kg"], 0)
        self.assertGreater(skin["network_at_knots"][2]["strand_mol_kg"], 0)
        joint = comparison["joint"]
        self.assertIsNone(joint["first_shared_knot"]["layered"])
        point = joint["observations"][-1]
        self.assertEqual(point["time_s"], 36160)
        self.assertEqual(point["cases"][0]["command"]["layered"],
                         dict(passes=False, changed=["all_skin_off", "passes"]))
        self.assertTrue(point["cases"][-1]["command"]["layered_only"])

    def test_shared_observation_can_pass_both_grids_and_fail_a_third(self):
        v = pulse_study(180)
        both = simulate(v, pulse=self.criteria, refine_by=2)["refinement"]["joint"]
        self.assertEqual(both["first_shared_knot"], dict(layered=6, pooled_control=None, layered_only=6))
        finer = simulate(v, pulse=self.criteria, refine_by=3)["refinement"]["joint"]
        self.assertIsNone(finer["first_shared_knot"]["layered_only"])
        cases = finer["observations"][-1]["cases"]
        self.assertEqual(cases[0]["command"]["layered"]["changed"], ["all_skin_off", "passes"])
        self.assertEqual(cases[-1]["command"]["layered"]["changed"], ["body_retained", "passes"])

    def test_joint_grid_counts_match_the_same_draw_in_both_layouts(self):
        v = pulse_study()
        record, receipt = pulse_batches(v)
        result = simulate(v, record, empirical=receipt, pulse=self.criteria, refine_by=2)
        grid = result["refinement"]
        self.assertEqual(result["empirical"], simulate(v, record, empirical=receipt)["empirical"])
        fine = grid["refined"]
        for name in receipt["counts"]:
            self.assertEqual(result["draws"][name]["grams"], fine["draws"][name]["grams"])
        for a, b, c in zip(result["pulse"]["observations"], fine["pulse"]["observations"],
                           grid["joint"]["observations"], strict=True):
            for base, more, joint in zip(a["cases"], b["cases"], c["cases"], strict=True):
                for layout in ("layered", "pooled_control", "layered_only"):
                    count = 0
                    for k, n in receipt["counts"].items():
                        pair = [r["draws"][k] for r in (base, more)]
                        if layout == "layered_only":
                            hit = all(p["layered"]["passes"] and not p["pooled_control"]["passes"] for p in pair)
                        else:
                            hit = all(p[layout]["passes"] for p in pair)
                        count += n*hit
                    self.assertEqual(F(joint["empirical_fraction"][layout]), F(count, 4))
        self.assertEqual(grid["joint"]["observations"][-1]["cases"][0]["empirical_fraction"]["layered"], "0")

    def test_combined_grid_work_limits(self):
        v = pulse_study()
        for factor in (True, 1, 2., 5, "2"):
            with self.subTest(factor=factor), self.assertRaisesRegex(ValueError, "refine_by"):
                simulate(v, pulse=self.criteria, refine_by=factor)
        with self.assertRaisesRegex(ValueError, "pulse"):
            simulate(v, refine_by=2)
        dense = deepcopy(v)
        dense["layers"][1]["cells"] = 23
        with self.assertRaisesRegex(ValueError, "48 cells"):
            simulate(dense, pulse=self.criteria, refine_by=2)
        # 2 layouts * 36160 s / 4 s = 18080 intervals on the base grid.
        # Each grid alone fits. The combined request exceeds 48000 intervals.
        with self.assertRaisesRegex(ValueError, "probe interval"):
            simulate(dict(v, probe_s=4), pulse=self.criteria, refine_by=2)
        record, receipt = pulse_batches(v)
        sample = receipt["sample"]
        for i in range(4):
            row = deepcopy(sample["reports"][0])
            row["balance_point"]["source"] = str(i)
            sample["reports"].append(row)
        with self.assertRaisesRegex(ValueError, "sample size"):
            simulate(v, record, sample=sample, pulse=self.criteria, refine_by=2)

    def test_pulse_ignores_stale_initial_bdf_difference(self):
        # Run the real solver. Plant a signaling NaN in its unused workspace
        # after allocation, before the film solver initializes that row.
        initial = BDF.__init__
        starts = []

        def plant(solver, *args, **kwargs):
            initial(solver, *args, **kwargs)
            starts.append(solver.t)
            solver.D[2].view(np.uint64).fill(0x7ff0000000000001)

        study = pulse_study()
        expected = simulate(study, pulse=self.criteria, refine_by=2)
        with patch.object(BDF, "__init__", plant), np.errstate(invalid="raise"):
            actual = simulate(study, pulse=self.criteria, refine_by=2)
        # One preparation and every plate interval, two grids, both layouts.
        self.assertEqual(len(starts), 4 * len(study["plates_s_K_K"]))
        self.assertEqual(actual, expected)

    def test_pulse_cli_and_duplicate_criteria_refusal(self):
        code, report = invoke_cli(self, "", HERE/"pulse-study.json", "--pulse", str(HERE/"pulse.json"),
                                  "--refine-by", "2")
        self.assertEqual(code, 0, report.get("reason"))
        self.assertFalse(report["admitted"] or report["grants"])
        self.assertEqual(report["colour"], "Estimated")
        self.assertEqual(report["pulse"]["criteria"], self.criteria)
        self.assertEqual(report["pulse"]["first_shared_knot"]["layered_only"], 6)
        self.assertIsNone(report["refinement"]["joint"]["first_shared_knot"]["layered_only"])
        code, error = invoke_cli(self, '{"body":"body","body":"interface"}', HERE/"reversible.json",
                                 "--pulse", "/dev/stdin")
        self.assertEqual(code, 2)
        self.assertIn("duplicate", error["reason"])
        self.assertEqual(error["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertNotIn("command", error)

    def test_preparation_reuse_keeps_inventory_and_stiffness_budget(self):
        v = dict(binary(), age_s=.1)
        rates = np.array([[0.], [0.], [log(.1)], [0.]])
        schedule = np.array(v["plates_s_K_K"][:2]).T
        prepared = {}

        def run(a, cache):
            return api["solve"](v, dict(a=a, b=50), False, rates, schedule, preparations=cache)

        first = run(50, prepared)
        self.assertEqual(len(prepared), 1)
        key = next(iter(prepared))
        base, calls = prepared[key]
        self.assertGreater(calls, 0)
        self.assertTrue(base.flags.owndata)
        self.assertEqual(run(50, prepared), first)
        different = run(45, prepared)
        self.assertEqual(len(prepared), 2)
        self.assertEqual(different, run(45, None))
        self.assertNotEqual(first["knots"][0]["extent_mol_kg"], different["knots"][0]["extent_mol_kg"])
        # Plant an exhausted preparation. The first heating evaluation must refuse.
        prepared[key] = (base, 50_000)
        with self.assertRaisesRegex(ValueError, "50000 kinetic evaluations"):
            run(50, prepared)

    def test_hold_search_integrates_each_shared_ramp_once_and_keeps_histories_separate(self):
        # The reference is in a two-interval prefix. Include the two measured
        # mass draws as well as the command, and the pooled layout as a control.
        study = pulse_study()
        study["plates_s_K_K"] = [[0, 298., 298.], [1, 302., 297.], [3, 312., 290.],
                                  [5, 312., 290.], [7, 298., 298.]]
        study["track_from_knot"] = 1
        study["age_s"] = 4.
        for layer in study["layers"]:
            layer["cells"] = 1
        criteria = dict(self.criteria, interrupt_knot=3)
        record, sample = pulse_batches(study)
        calls = []

        def counted(rhs, interval, *args, **kwargs):
            if kwargs.get("dense_output"):
                calls.append(tuple(interval))
            return solve_ivp(rhs, interval, *args, **kwargs)

        with patch.dict(simulate.__globals__, solve_ivp=counted):
            out = simulate(study, record, sample=sample["sample"], pulse=criteria, hold_ends_s=[5, 6])
        for interval in ((0, 1), (1, 3), (3, 5), (3, 6), (5, 7), (6, 8)):
            self.assertEqual(calls.count(interval), 6, interval)
        first, second = out["candidates"]
        for candidate in (first, second):
            single = simulate(candidate["protocol"], record, sample=sample["sample"], pulse=criteria)
            self.assertEqual(json.dumps(single), json.dumps(candidate))
        original = deepcopy(second)
        first["draws"]["row--2"]["layered"]["knots"][0]["temperature_K"][0] = -1.
        first["command"]["pooled_control"]["cases"][0]["layers"]["body"]["events_by_cell"][0].clear()
        self.assertEqual(second, original)

    def test_shared_ramp_carries_forward_kinetic_budget(self):
        v = dict(binary(), age_s=0)
        rates = np.array([[0.], [0.], [log(.1)], [0.]])
        schedule = np.array(v["plates_s_K_K"]).T
        saved = {}

        def run():
            return api["solve"](v, dict(a=50, b=50), False, rates, schedule, _ramp=(1, saved, "batch"))

        first = run()
        self.assertEqual(run(), first)
        state, calls, *history = saved["batch"]
        self.assertGreater(calls, 0)
        saved["batch"] = (state, 50_000, *history)
        with self.assertRaisesRegex(ValueError, "50000 kinetic evaluations"):
            run()

    def test_hold_search_matches_every_standalone_program(self):
        ends = [150, 180, 200]
        v = pulse_study()
        result = simulate(v, pulse=self.criteria, refine_by=2, hold_ends_s=ends)
        self.assertEqual(v, pulse_study())
        self.assertEqual(result["protocol"], v)
        self.assertFalse(result["admitted"] or result["grants"])
        for end, run in zip(ends, result["candidates"], strict=True):
            single = simulate(pulse_study(end), pulse=self.criteria, refine_by=2)
            self.assertEqual(run, single)
        expected = dict(hold_end_s=180, knot=6, time_s=36190)
        self.assertEqual(result["earliest"], dict(layered=expected, pooled_control=None, layered_only=expected))
        self.assertEqual([r["refinement"]["joint"]["first_shared_knot"]["layered"]
                          for r in result["candidates"]], [None, 6, None])

    def test_hold_search_keeps_misses_on_the_finer_grid(self):
        code, result = invoke_cli(self, "", HERE/"pulse-study.json", "--pulse", str(HERE/"pulse.json"),
                                  "--refine-by", "4", "--hold-ends-s", "150", "180", "200")
        self.assertEqual(code, 0, result.get("reason"))
        self.assertEqual(result["earliest"], dict(layered=None, pooled_control=None, layered_only=None))
        self.assertEqual(len(result["candidates"]), 3)
        for run in result["candidates"]:
            self.assertEqual(run["pulse"]["first_shared_knot"]["layered"], 6)
            self.assertIsNone(run["refinement"]["joint"]["first_shared_knot"]["layered"])

    def test_four_grid_search_from_cell_histories(self):
        screen = simulate(pulse_study(), pulse=self.criteria, refine_by=[2, 3, 4], hold_ends_s=[150, 180, 200])
        self.assertEqual(screen["earliest"], {"layered": None, "pooled_control": None, "layered_only": None})
        for run in screen["candidates"]:
            ref = run["refinement"]
            self.assertEqual([row["factor"] for row in ref["levels"]], [2, 3, 4])
            grids = [run, *(row["refined"] for row in ref["levels"])]
            for factor, grid in enumerate(grids, 1):
                self.assertEqual([v["cells"] for v in grid["protocol"]["layers"]], [2*factor, 8*factor])
                self.assertEqual(grid["protocol"]["probe_s"], 120/factor)
                self.assertEqual(grid["protocol"]["plates_s_K_K"], run["protocol"]["plates_s_K_K"])
                self.assertFalse(grid["admitted"] or grid["grants"])
            # Score directly from the physical histories, without using any single-grid pulse verdict.
            for point in ref["joint"]["observations"]:
                for i, case in enumerate(point["cases"]):
                    for layout in ("layered", "pooled_control"):
                        failures, skin, body = [], [], []
                        for factor, grid in enumerate(grids, 1):
                            layers = grid["command"][layout]["cases"][i]["layers"]
                            surface = layers["interface"]["network_at_knots"]
                            bulk = layers["body"]["surviving_network_at_knots"]
                            skin.append(surface[point["knot"]]["min_cell_strand_ratio_to_reference"])
                            body.append(bulk[point["knot"]]["min_cell_strand_ratio_to_reference"])
                            self.assertGreater(min(x[0]["min_cell_strand_mol_kg"] for x in (surface, bulk)), 0)
                            missed = []
                            if surface[2]["strand_mol_kg"] > 0:
                                missed.append("all_skin_off")
                            if skin[-1] < .5:
                                missed.append("skin_recovered")
                            if body[-1] < .1:
                                missed.append("body_retained")
                            if missed:
                                failures.append({"factor": factor, "conditions": missed})
                        result = case["command"][layout]
                        self.assertEqual(result["passes"], not failures)
                        self.assertEqual(result["failures"], failures)
                        self.assertEqual(result["min_skin_recovery"], min(skin))
                        self.assertEqual(result["min_body_retention"], min(body))
        middle = screen["candidates"][1]
        self.assertEqual(middle["pulse"]["first_shared_knot"]["layered"], 6)
        self.assertEqual([g["refined"]["pulse"]["first_shared_knot"]["layered"]
                          for g in middle["refinement"]["levels"]], [6, None, None])
        self.assertIsNone(middle["refinement"]["joint"]["first_shared_knot"]["layered"])

    def test_thermal_boundary_and_whole_batch_counterexample(self):
        v = pulse_study(180)
        v["layers"][1]["resistance_before"] = .001
        recipe, receipt = pulse_batches(v)
        # 3 intact batches x 2 layouts x 4 grids consumes the entire solve budget.
        run = simulate(v, recipe, empirical=receipt, pulse=self.criteria, refine_by=[2, 3, 4])
        joint = run["refinement"]["joint"]
        self.assertIsNone(joint["first_shared_knot"]["layered"])
        cases = joint["observations"][-1]["cases"]
        self.assertTrue(all(c["command"]["layered_only"] for c in cases))
        self.assertEqual([c["empirical_fraction"]["layered_only"] for c in cases], ["1/4", "1/4", "1"])
        self.assertEqual(cases[0]["draws"]["row-2"]["layered"]["failures"],
                         [{"factor": f, "conditions": ["all_skin_off"]} for f in (1, 2, 3, 4)])
        self.assertEqual(cases[1]["draws"]["row-2"]["layered"]["failures"],
                         [{"factor": f, "conditions": ["all_skin_off"]} for f in (2, 3, 4)])
        # A changed mass or a shifted plate clock is not a change of resolution.
        fine = run["refinement"]["levels"][0]["refined"]
        for path, key in ((fine["draws"]["row-2"]["grams"], "skin_A"),
                          (fine["protocol"]["plates_s_K_K"][2], 0)):
            before = deepcopy(fine)
            path[key] += 1
            with self.assertRaisesRegex(ValueError, "align pulse"):
                api["pulse_observations"](run, self.criteria, None, fine)
            path[key] -= 1
            self.assertEqual(before, fine)

    def test_pooled_miss_on_just_one_grid_does_not_establish_a_layered_advantage(self):
        v = pulse_study()
        v["illustrative_g"] = {"skin_A": 5.7, "skin_B": 16.3, "body_A": 24.3, "body_B": 63.7}
        v["layers"][1]["resistance_before"] = .001
        v["ineffective"] = [0, 1]
        run = simulate(v, pulse=self.criteria, refine_by=[2, 3, 4])
        present, absent = run["refinement"]["joint"]["observations"][-1]["cases"]
        pair = present["command"]
        self.assertTrue(pair["layered"]["passes"])
        self.assertEqual(pair["pooled_control"]["failures"], [{"factor": 4, "conditions": ["all_skin_off"]}])
        self.assertFalse(pair["pooled_control"]["passes"] or pair["layered_only"])
        for layout in ("layered", "pooled_control"):
            missing = absent["command"][layout]
            self.assertIsNone(missing["min_skin_recovery"])
            self.assertIsNone(missing["min_body_retention"])
            self.assertFalse(missing["passes"])

    def test_multi_grid_cli_preserves_success_and_reports_invalid_requests(self):
        v = pulse_study()
        v["layers"][1]["resistance_before"] = .001
        args = ("--pulse", str(HERE/"pulse.json"))
        code, result = invoke_cli(self, json.dumps(v), "/dev/stdin", *args,
                                  "--refine-by", "2,3", "--refine-by", "4", "--hold-ends-s", "180", "200")
        self.assertEqual(code, 0, result.get("reason"))
        self.assertEqual(result["earliest"]["layered_only"], {"hold_end_s": 180, "knot": 6, "time_s": 36190})
        self.assertIsNone(result["earliest"]["pooled_control"])
        for bad in ("2,2", "3,2", "2,,4", "2,3,5"):
            code, error = invoke_cli(self, json.dumps(v), "/dev/stdin", *args, "--refine-by", bad)
            self.assertEqual(code, 2)
            self.assertEqual(error["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            self.assertFalse(error["admitted"] or error["grants"])
            self.assertNotIn("command", error)

    def test_parallel_search_matches_serial_cells_and_refusals(self):
        # This short search exercises both the worker and the parent. The
        # serialized public result, including both cell histories, must agree.
        v = pulse_study()
        v["plates_s_K_K"] = [[0, 298., 298.], [1, 312., 290.], [3, 312., 290.], [6, 298., 298.]]
        v["age_s"] = 1.
        for layer in v["layers"]:
            layer["cells"] = 1
        args = ("--pulse", str(HERE/"pulse.json"), "--pulse-cells", "--refine-by", "2", "--hold-ends-s", "3", "4")
        expected = simulate(v, pulse=self.criteria, pulse_cells=True, refine_by=2, hold_ends_s=[3., 4.])
        for mode in ((), ("--serial",)):
            code, result = invoke_cli(self, json.dumps(v), "/dev/stdin", *args, *mode)
            self.assertEqual(code, 0, result.get("reason"))
            self.assertEqual(json.dumps(result), json.dumps(expected))
        v["area_m2"] = 0
        code, refused = invoke_cli(self, json.dumps(v), "/dev/stdin", *args)
        self.assertEqual(code, 2)
        self.assertIn("positive area", refused["reason"])
        self.assertEqual(refused["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertFalse(refused["admitted"] or refused["grants"])
        self.assertNotIn("candidates", refused)

    def test_one_plate_program_matches_serial_across_all_four_grids(self):
        v = pulse_study()
        v["plates_s_K_K"] = [[0, 298., 298.], [1, 316., 292.], [3, 316., 292.], [6, 298., 298.]]
        v["age_s"] = 1.
        for layer in v["layers"]:
            layer["cells"] = 1
        args = ("--pulse", str(HERE/"pulse.json"), "--pulse-cells", "--refine-by", "2,3,4")
        expected = simulate(v, pulse=self.criteria, pulse_cells=True, refine_by=[2, 3, 4])
        for mode in ((), ("--serial",)):
            code, result = invoke_cli(self, json.dumps(v), "/dev/stdin", *args, *mode)
            self.assertEqual(code, 0, result.get("reason"))
            self.assertEqual(json.dumps(result), json.dumps(expected))
        # Column failures must still be reported in the ordinary serial order.
        v["area_m2"] = 0
        refusal = invoke_cli(self, json.dumps(v), "/dev/stdin", *args)
        self.assertEqual(refusal[0], 2)
        self.assertEqual(refusal, invoke_cli(self, json.dumps(v), "/dev/stdin", *args, "--serial"))

    def test_multi_grid_preflight_charges_every_refinement_before_solving(self):
        v = pulse_study()
        for bad in ([], [True, 3], [2., 4], [4, 2], [2, 2], [2, 3, 4, 5]):
            with self.subTest(bad=bad), self.assertRaisesRegex(ValueError, "refine_by"):
                simulate(v, pulse=self.criteria, refine_by=bad)
        # An invalid area would fail inside solve. Budget must reject the whole request first.
        v["area_m2"] = 0
        with self.assertRaisesRegex(ValueError, "hold count"):
            simulate(v, pulse=self.criteria, refine_by=[2, 3, 4], hold_ends_s=[150, 170, 180, 200])
        with self.assertRaisesRegex(ValueError, "probe interval"):
            simulate(dict(v, probe_s=15), pulse=self.criteria, refine_by=[2, 3, 4])
        v["layers"][1]["cells"] = 11
        with self.assertRaisesRegex(ValueError, "48 cells"):
            simulate(v, pulse=self.criteria, refine_by=[2, 3, 4])

    def test_pulse_cells_locate_adjacent_failures_without_changing_the_search(self):
        study = pulse_study(180)
        code, screen = invoke_cli(self, json.dumps(study), "/dev/stdin", "--pulse", str(HERE/"pulse.json"),
                                  "--refine-by", "2,3,4", "--pulse-cells")
        self.assertEqual(code, 0)
        levels = [screen, *(row["refined"] for row in screen["refinement"]["levels"])]
        fine = levels[-1]["command"]["layered"]
        self.assertEqual(fine["cell_depth_um"][7:9], [187.5, 212.5])
        hot = fine["cases"][0]["layers"]["interface"]["network_at_knots"][2]
        self.assertEqual(hot["strand_mol_kg_by_cell"][:7], [0.]*7)
        self.assertGreater(hot["strand_mol_kg_by_cell"][7], 0)
        self.assertAlmostEqual(fine["knots"][2]["temperature_K"][7], 361.24, places=2)
        body = fine["cases"][2]["layers"]["body"]["surviving_network_at_knots"][-1]
        self.assertAlmostEqual(body["strand_ratio_to_reference_by_cell"][0], .08239757, places=7)
        for grid in levels:
            for layout in ("layered", "pooled_control"):
                data = grid["command"][layout]
                depths = data.pop("cell_depth_um")
                np.testing.assert_allclose(depths, (np.arange(len(depths))+.5)*1000/len(depths))
                for case in data["cases"]:
                    for name, key in (("interface", "network_at_knots"), ("body", "surviving_network_at_knots")):
                        for knot in case["layers"][name][key]:
                            counts = knot.pop("strand_mol_kg_by_cell")
                            ratios = knot.pop("strand_ratio_to_reference_by_cell")
                            self.assertEqual(min(counts), knot["min_cell_strand_mol_kg"])
                            self.assertAlmostEqual(sum(counts)/len(counts), knot["strand_mol_kg"])
                            self.assertEqual(min(ratios), knot["min_cell_strand_ratio_to_reference"])
        self.assertEqual(screen, simulate(study, pulse=self.criteria, refine_by=[2, 3, 4]))

    def test_pulse_cells_reference_nulls_and_intact_draws(self):
        v = pulse_study()
        v.update(track_from_knot=1, ineffective=[0, 1])
        recipe, receipt = pulse_batches(v)
        report = simulate(v, recipe, empirical=receipt, pulse=self.criteria, pulse_cells=True)
        for draw in [report["command"], *report["draws"].values()]:
            for layout in ("layered", "pooled_control"):
                data = draw[layout]
                self.assertEqual(data["cell_depth_um"], list(range(50, 1000, 100)))
                live, missing = data["cases"]
                skin = live["layers"]["interface"]["network_at_knots"]
                self.assertEqual(skin[0]["strand_ratio_to_reference_by_cell"], [None, None])
                self.assertEqual(skin[1]["strand_ratio_to_reference_by_cell"], [1., 1.])
                self.assertNotIn("strand_mol_kg_by_cell", live["layers"]["body"]["network_at_knots"][2])
                for name, key in (("interface", "network_at_knots"), ("body", "surviving_network_at_knots")):
                    values = missing["layers"][name][key][-1]
                    self.assertTrue(all(x is None for x in values["strand_ratio_to_reference_by_cell"]))
                    self.assertIsNone(values["min_cell_strand_ratio_to_reference"])
        def skin_counts(draw):
            return draw["layered"]["cases"][0]["layers"]["interface"]["network_at_knots"][2]["strand_mol_kg_by_cell"]

        self.assertNotEqual(skin_counts(report["command"]), skin_counts(report["draws"]["row-2"]))
        code, refusal = invoke_cli(self, "", HERE/"pulse-study.json", "--pulse-cells")
        self.assertEqual(code, 2)
        self.assertEqual(refusal["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertIn("--pulse-cells", refusal["reason"])

    def test_offline_pulse_page_preserves_the_json_and_escapes_input(self):
        v = pulse_study()
        v["source"] = 'Label </script><b id="injected">film</b> & μ {{summary}}'
        args = [sys.executable, "-IB", "-Werror", str(HERE/"reversible.py"), "/dev/stdin",
                "--pulse", str(HERE/"pulse.json"), "--refine-by", "2", "--pulse-html"]
        result = subprocess.run(args, input=json.dumps(v), capture_output=True, text=True, check=True, timeout=30)
        self.assertEqual(result.stderr, "")
        self.assertNotIn('<b id="injected">', result.stdout)
        self.assertIn("No shared recovery", result.stdout)
        data = result.stdout.split('<script type="application/json" id="report">', 1)[1].split("</script>", 1)[0]
        self.assertEqual(json.loads(data), simulate(v, pulse=self.criteria, refine_by=2))
        code, error = invoke_cli(self, "", HERE/"pulse-study.json", "--pulse-html")
        self.assertEqual(code, 2)
        self.assertEqual(error["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertIn("--pulse", error["reason"])

    def test_hold_search_preserves_draws_and_charges_all_programs(self):
        v = pulse_study()
        recipe, receipt = pulse_batches(v)
        # Three batches, two controls/layouts, two grids, two holds = 24 solves.
        out = simulate(v, recipe, empirical=receipt, pulse=self.criteria, refine_by=2, hold_ends_s=[150, 180])
        for run in out["candidates"]:
            for grid in (run, run["refinement"]["refined"]):
                self.assertEqual(set(grid["draws"]), set(receipt["counts"]))
                self.assertEqual(grid["draws"]["row-2"]["grams"]["skin_A"], 7)
            self.assertIsNone(run["refinement"]["joint"]["first_shared_knot"]["layered"])
        self.assertIsNone(out["earliest"]["layered"])
        with self.assertRaisesRegex(ValueError, "hold count"):
            simulate(v, recipe, empirical=receipt, pulse=self.criteria, refine_by=2, hold_ends_s=[150, 180, 200])
        # Each program separately fits the interval budget, their sum does not.
        with self.assertRaisesRegex(ValueError, "probe interval"):
            simulate(dict(pulse_study(), probe_s=5), pulse=self.criteria, refine_by=2, hold_ends_s=[150, 180])

    def test_hold_ranking_uses_total_elapsed_time_before_duration(self):
        def candidate(end, knot):
            return dict(protocol=pulse_study(end),
                        pulse=dict(interrupt_s=end, first_shared_knot=dict(layered=knot)))
        short = candidate(150, 6)      # completion at 36160
        tie = candidate(18150, 5)    # completion at 36160
        faster = candidate(200, 5)   # completion at 18210
        rank = api["earliest_observations"]
        self.assertEqual(rank([tie, short])["layered"], dict(hold_end_s=150, knot=6, time_s=36160))
        self.assertEqual(rank([short, faster])["layered"], dict(hold_end_s=200, knot=5, time_s=18210))

    def test_hold_search_rejects_ramps_and_unrepresentable_programs(self):
        v = pulse_study()
        for ends in ([], [True], [170, 150], [150, 150], [60], [float("inf")], [150, 80000], "180"):
            with self.subTest(ends=ends), self.assertRaises(ValueError):
                simulate(v, pulse=self.criteria, hold_ends_s=ends)
        with self.assertRaisesRegex(ValueError, "pulse"):
            simulate(v, hold_ends_s=[150])
        v["plates_s_K_K"][2][2] += .1
        with self.assertRaisesRegex(ValueError, "both plates"):
            simulate(v, pulse=self.criteria, hold_ends_s=[150])
        v = pulse_study()
        v["plates_s_K_K"][3][0] = 150+1e-12
        with self.assertRaisesRegex(ValueError, "increasing plate times"):
            simulate(v, pulse=self.criteria, hold_ends_s=[40000])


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
        code, report = invoke_cli(self, (HERE/"reversible.json").read_text())
        self.assertEqual(code, 0, report.get("reason"))
        self.assertEqual(report["colour"], "Estimated")
        self.assertFalse(report["admitted"] or report["grants"])
        self.assertEqual(len(report["command"]["layered"]["knots"]), 5)
        v = study()
        v["track_from_knot"] = True
        code, err = invoke_cli(self, json.dumps(v))
        self.assertEqual(code, 2)
        self.assertIn("track_from_knot", err["reason"])
        self.assertNotIn("command", err)
        code, err = invoke_cli(self, '{"age_s":1, "age_s":2}')
        self.assertEqual(code, 2)
        self.assertIn("duplicate", err["reason"])
        self.assertEqual(err["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertNotIn("command", err)


if __name__ == "__main__":
    unittest.main(verbosity=2)
