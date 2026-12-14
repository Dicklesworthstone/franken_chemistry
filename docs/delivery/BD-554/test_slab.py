"""Thermal checks independent of the experimental outcomes. Run with python3 -IB."""
from copy import deepcopy
from math import exp, log, sqrt
from pathlib import Path
import runpy
import unittest

api = runpy.run_path(str(Path(__file__).with_name("exposure.py")))
slab, m = api["slab"], api["m"]
simulate, Layer = slab["simulate"], slab["Layer"]
# One gram per square metre. Thermal mass 1 J/(m² K), half resistance 1 m² K/W.
unit = dict(name="a", thickness_m=.001, cells=1, rho_kg_m3=1, cp_J_kgK=1000,
            k_W_mK=.0005, initial_K=300)
plateau = [[300, 0], [300, 10]]


class Thermal(unittest.TestCase):
    def test_cooling_step_lands_between_two_plateaus(self):
        spec = dict(unit, initial_K=285, melt=[[300, 0], [300, 80]], freeze=[[295, 0], [295, 80]],
                    relaxation=dict(source="sharp transition", melt_s=5, freeze_s=0))
        col = slab["Column"]([spec], None)
        self.assertTrue(col.step(6, 341, 300))
        t, q = col.t[0], col.q[0]
        expected = (t+48*298.5)/49
        self.assertTrue(295 < expected < 300)
        self.assertTrue(col.step(48, 298.5, 300))
        self.assertAlmostEqual(col.q[0], q)
        self.assertAlmostEqual(col.t[0], expected)
        self.assertAlmostEqual(col.transfer[0], expected-285+q)

    def test_separate_relaxation_times_and_energy_conservation(self):
        # Whole steps entirely beyond their respective isothermal transitions.
        # In these regions the phase equation decouples exactly from temperature.
        state = dict(unit, melt=[[302, 0], [302, 10]], freeze=[[298, 0], [298, 10]],
                     initial_J_g=0., relaxation=dict(source="test", melt_s=2, freeze_s=4))
        col = slab["Column"]([state], None)
        self.assertTrue(col.step(1, 340, 300))
        q = 10*(1-exp(-.5))
        t = (300+340-q)/2
        self.assertAlmostEqual(col.q[0], q)
        self.assertAlmostEqual(col.t[0], t)
        self.assertTrue(col.step(1, 250, 300))
        self.assertAlmostEqual(col.q[0], q*exp(-.25))
        self.assertAlmostEqual(col.t[0], (t+250+q*(1-exp(-.25)))/2)
        self.assertAlmostEqual(col.transfer[0], col.t[0]-300+col.q[0])

    def test_relaxation_at_plateau_and_in_insulation(self):
        state = dict(unit, melt=[[302, 0], [302, 10]],
                     relaxation=dict(source="test", melt_s=1, freeze_s=1))
        col = slab["Column"]([state], None)
        # Heat delivered is 4 J. A fixed-temperature update that added
        # 6.32 J of latent heat here would overshoot the isothermal plateau.
        self.assertTrue(col.step(1, 306, 300))
        self.assertAlmostEqual(col.t[0], 302)
        self.assertAlmostEqual(col.q[0], 2)
        self.assertTrue(col.step(1, 330, 300))
        sealed = slab["Column"]([state], None, front_insulated=True)
        sealed.carry(col, ["a"])
        self.assertTrue(sealed.step(.5, 300, 300))
        self.assertAlmostEqual(sealed.q[0], 10-(10-col.q[0])*exp(-.5))
        self.assertAlmostEqual(sealed.energy[0], col.energy[0])
        self.assertLess(sealed.t[0], col.t[0])
        changed = dict(state, relaxation=dict(state["relaxation"], melt_s=2))
        with self.assertRaises(ValueError):
            slab["Column"]([changed], None).carry(col, ["a"])

    def test_relaxation_requires_a_sourced_phase_law(self):
        law = dict(source="illustrative", melt_s=0., freeze_s=10)
        for invalid in (dict(law, melt_s=-1.), dict(law, source=" "), dict(law, freeze_s=True),
                        dict(law, melt_s=float("inf")), dict(law, unknown=1), {}, False):
            with self.assertRaises(ValueError):
                Layer(**unit, melt=plateau, initial_J_g=0., relaxation=invalid)
        with self.assertRaises(ValueError):
            Layer(**unit, relaxation=law)

    def test_finite_slope_converges_to_coupled_temperature_balance(self):
        # With an insulated cell, H = T - 300 + q is constant. On the
        # 300..310 K ramp, dq/dt = (H-2q)/tau after contact.
        state = dict(unit, melt=[[300, 0], [310, 10]],
                     relaxation=dict(source="analytic ramp", melt_s=4, freeze_s=1))
        hot = slab["Column"]([state], None)
        self.assertTrue(hot.step(1, 312, 300))
        h, start = hot.energy[0], hot.q[0]
        exact = h/2+(start-h/2)*exp(-2)
        errors = []
        for n in (4, 8, 16, 32):
            sealed = slab["Column"]([state], None, front_insulated=True)
            sealed.carry(hot, ["a"])
            for _ in range(n):
                self.assertTrue(sealed.step(4/n, 300, 300))
            errors.append(abs(sealed.q[0]-exact))
        self.assertTrue(all(b < .6*a for a, b in zip(errors, errors[1:])), errors)
        self.assertLess(errors[-1], .023)

    def test_reject_coercions_and_out_of_bounds_inventory(self):
        for patch in (dict(resistance_before=False), dict(melt=[["300", 0], [301, 1]]),
                      dict(melt=[[300, False], [301, 1]]),
                      *(dict(melt=plateau, initial_J_g=q) for q in (True, -1e-12, 10+1e-12))):
            with self.assertRaises(ValueError, msg=patch):
                Layer(**dict(unit, **patch))
        for forcing, rear in (([[False, 300, 300], [1, 302, 300]], None),
                              ([[0, 300, 300], [1, 302, 300]], True)):
            with self.assertRaises(ValueError):
                simulate([unit], forcing, 1, rear)

    def test_positive_duration_cannot_skip_the_whole_interval(self):
        result = simulate([unit], [[0, 300, 300], [5e-324, 301, 300]], 2)
        self.assertEqual(result["steps"], 1)

    def test_bad_step_cannot_change_history(self):
        col = slab["Column"]([unit], None)
        for dt, front, rear in ((-.1, 310, 300), (0, 310, 300), (1., -1, 300), (1., 310, True)):
            with self.assertRaises(ValueError):
                col.step(dt, front, rear)
            self.assertEqual(col.iterations, 0)
            self.assertEqual(col.t[0], 300)
            self.assertEqual(col.energy[0], 0)

    def test_isothermal_charge_reversal(self):
        layer = dict(unit, melt=plateau, initial_J_g=0)
        result = simulate([layer], [[0, 302, 300], [2, 302, 300], [3, 298, 300]], 1)
        self.assertEqual(result["colour"], "Estimated")
        self.assertFalse(result["admitted"] or result["grants"])
        for r, heat in zip(result["history"], (0., 4., 2.), strict=True):
            self.assertEqual(r["transition_J_m2"], heat)
            self.assertEqual(r["front_J_m2"], heat)
            self.assertEqual(r["sensible_J_m2"], 0)
            self.assertEqual(r["rear_J_m2"], 0)

    def test_memory_partial_cycle(self):
        layer = dict(unit, melt=plateau, freeze=[[296, 0], [296, 10]], initial_J_g=3)
        rows = simulate([layer], [[i, v, 300] for i, v in enumerate((302, 302, 298, 301, 294, 292))], 1)
        # Backward Euler with unit conductance and heat capacity. At t=4,
        # T=297. At t=5, -4 J enters, including -3 J in the transition.
        for r, temp, q in zip(rows["history"], (300, 300, 299, 300, 297, 296), (3, 5, 5, 5, 5, 2), strict=True):
            self.assertAlmostEqual(r["layers"]["a"]["center_K"], temp)
            self.assertAlmostEqual(r["layers"]["a"]["inventory_J_m2"], q)
            self.assertAlmostEqual(r["residual_J_m2"], 0.)

    def test_steady_two_material_contact(self):
        # Total resistance 1+2+3+4+2. At unit flux the two centers are 310 and 304 K.
        a = dict(unit, initial_K=310, resistance_before=1)
        b = dict(unit, name="b", initial_K=304, k_W_mK=.00025, resistance_before=3)
        result = simulate([a, b], [[0, 312, 300], [90, 312, 300]], 6, rear_resistance=2)
        for r in result["history"]:
            self.assertEqual(r["layers"]["a"]["rear_K"] - r["layers"]["b"]["front_K"], 3)
            for part in (r, *r["layers"].values()):
                self.assertEqual(part["front_J_m2"], r["time_s"])
                self.assertEqual(part["rear_J_m2"], r["time_s"])
                self.assertEqual(part["residual_J_m2"], 0)

    def test_uniform_subdivision_and_convergence(self):
        forcing = [[0, 302, 290], [1, 302, 290], [3, 302, 290]]
        prev = 1.
        for steps in (2, 4, 8, 16):
            result = simulate([unit], forcing, 1/steps)
            final = result["history"][-1]
            self.assertAlmostEqual(final["front_J_m2"], 2*(1-(1+1/steps)**(-3*steps)))
            err = abs(final["front_J_m2"] - 2*(1-exp(-3)))
            self.assertLess(err, prev)
            prev = err

    def test_similarity_limits(self):
        # Plan §38.1 GF-11 and GF-54. Insulated rear far beyond penetration depth.
        for subcool, front, latent, flux, through in (
                (0, 16394.3, 15619.6, 473.263, 0), (8, 21798., 11664.8, 629.255, 4165.5)):
            layer = dict(unit, thickness_m=.01, cells=40, k_W_mK=.035, rho_kg_m3=50,
                         cp_J_kgK=1500, initial_K=300-subcool, melt=[[300, 0], [300, 60]], initial_J_g=0)
            rear = dict(layer, name="b", thickness_m=.09, cells=360)
            result = simulate([layer, rear], [[0, 304, 300], [300, 304, 300]], .125)
            r = result["history"][-1]
            self.assertAlmostEqual(r["front_J_m2"]/front, 1., delta=.005)
            self.assertAlmostEqual(r["transition_J_m2"]/latent, 1., delta=.005)
            self.assertAlmostEqual(r["front_W_m2"]*sqrt(300)/flux, 1., delta=.02)
            self.assertAlmostEqual(r["layers"]["a"]["rear_J_m2"], through, delta=max(.001, .005*through))
            for part in (r, *r["layers"].values()):
                self.assertAlmostEqual(part["residual_J_m2"], 0., delta=1e-5)

    def test_ambiguous_and_unphysical_inputs(self):
        for spec in (dict(melt=plateau), dict(melt=plateau, initial_J_g=11),
                     dict(melt=plateau, freeze=[[301, 0], [301, 10]], initial_J_g=0),
                     dict(melt=[[300, 0], [301, 2], [302, 1]]), dict(cells=0),
                     dict(k_W_mK=0), dict(cp_J_kgK=-1), dict(resistance_before=-1)):
            with self.assertRaises(ValueError):
                Layer(**dict(unit, **spec))
        for t in (0, -1, float("nan"), 100001):
            with self.assertRaises(ValueError):
                simulate([unit], [[0, 300, 300], [t, 300, 300]], 1)


class Recipes(unittest.TestCase):
    def test_layer_rounding_preserves_grid_and_is_independent_of_order(self):
        for n, shares in ((5, [.5, .5]), (4, [.05, .05, .9]), (7, [.45, .45, .1])):
            stack = [(str(i), v, []) for i, v in enumerate(shares)]
            def build(parts):
                layers = api["article_layers"](300, .01, .04, n, 0, 50, 1000, parts)
                self.assertEqual(sum(x["cells"] for x in layers), n)
                for x, (_, share, _) in zip(layers, parts, strict=True):
                    self.assertEqual(x["thickness_m"], .01*share)
                    self.assertGreaterEqual(x["cells"], 1)
                return {x["name"]: x["cells"] for x in layers}
            self.assertEqual(build(stack), build(stack[::-1]))

    def test_layer_fractions_must_close(self):
        with self.assertRaises(ValueError):
            api["article_layers"](300, .01, .04, 5, 0, 50, 1000, [("a", .6, []), ("b", .5, [])])

    def test_layer_order_and_joint_point(self):
        # Both packages have one species. Only A can melt in the window.
        def slot(name, grams):
            return dict(name=name, ingredient=dict(id=name, kind="molecule"), package=name.lower(),
                        commanded_amount=dict(unit="g", mode="exact_command", value=grams),
                        volatile=False, stage=None, capsule_core_fraction=None)

        ops = [dict(kind="mix", label="premix", inputs=[k]) for k in "AB"]
        record = dict(schema="fchem.recipe.report.v1", ok=True, admitted=False, entry_basis=dict(kind="mass_g"),
                      formulation_id="unchanged", input=dict(document_blake3="a"*64),
                      slots=[slot("A", "1"), slot("B", "3")],
                      bases=dict(feed=dict(amount_unit="g", total="4", fractions=dict(A="1/4", B="3/4"))),
                      route=dict(operations=ops, operation_count=2, input_binding=None, final_streams=None))
        cards = {k: dict(g_mol=100, tm_K=t, fusion_J_mol=20000) for k, t in zip("AB", (301, 310))}
        spec = dict(initial_K=300, hot_K=304, times_s=[0, 1, 100], step_s=.25, thickness_m=.001,
                    k_W_mK=.0005, cells=12, resistance_before=0, rho_kg_m3=1,
                    cp_J_kgK=1000, active_mass_fraction=.1, grid_K=.1)
        front, back, even = [api["blend"](record, cards, dict(spec, front_to_back=order))
                             for order in (["a", "b"], ["b", "a"], None)]
        self.assertGreater(front["history"][1]["front_J_m2"], back["history"][1]["front_J_m2"])
        for r in (front, back, even):
            self.assertAlmostEqual(r["history"][-1]["transition_J_m2"], 5)
        for bad in (["a"], ["a", "a"], ["b", "c"]):
            with self.assertRaisesRegex(ValueError, "premix"):
                api["blend"](record, cards, dict(spec, front_to_back=bad))
        weighing = dict(schema="fchem.weighed-feed.v1", ok=True, admitted=False, origin="illustrative",
                        basis="dispensed-feed", formulation_id="unchanged", recipe_blake3="a"*64,
                        support="one shared scale and offset; box of net indications",
                        weighing_record_blake3="b"*64, corrected_total=dict(lo="4", hi="4", unit="g"),
                        calibration=dict(scale=dict(lo="1", hi="1", unit="1"), offset=dict(lo="0", hi="0", unit="g")),
                        slots=[dict(slot=k, programmed_g=g, indicated=dict(lo="2", hi="2", unit="g"))
                               for k, g in zip("AB", ("1", "3"))],
                        balance_point=dict(scale="1", offset_g="0", corrected_total_g="4", source="synthetic",
                                           admitted=False, conditional=True,
                                           slots=[dict(slot=k, indicated_g="2", corrected_g="2", fraction="1/2")
                                                  for k in "AB"]))
        actual = api["blend"](record, cards, dict(spec, front_to_back=["a", "b"]), weighing)
        self.assertEqual(actual["formulation_id"], front["formulation_id"])
        self.assertAlmostEqual(actual["layers"][0]["thickness_m"], .0005)
        self.assertAlmostEqual(actual["history"][-1]["transition_J_m2"], 10)
        cycles = runpy.run_path(str(Path(__file__).with_name("cycles.py")))
        protocol = dict(probe=dict(cells=1, thickness_m=.01, k_W_mK=.01, rho_kg_m3=1, cp_J_kgK=1000),
                        ambient_K=300, strain=.2, pressure_Pa=900, cell_size_m=.0001, cycles=2,
                        loaded_k_W_mK={"a": .0005, "b": .0005}, rest_step_s=1, rest_s=120,
                        probe_back_resistance=None, contact_rear_resistance=None, source="synthetic",
                        rest_front_resistance=0, rest_rear_resistance=0)
        weighing.update(source="test feed")
        weighing["calibration"]["source"] = "test balance"
        receipt = dict(weighing_record_blake3="b"*64, source="trial", origin="illustrative", reports=[weighing])
        cfg = dict(spec, front_to_back=["a", "b"])
        result = cycles["sample"](record, cards, cfg, protocol, 2., receipt)
        draw = result["draws"]["synthetic"]
        self.assertEqual(draw["masses_g"], actual["masses_g"])
        self.assertEqual(draw["formulation_id"], front["formulation_id"])
        self.assertAlmostEqual(draw["sessions"][0]["contact"][-1]["transition_J_m2"], 10, delta=.01)
        self.assertAlmostEqual(draw["sessions"][1]["contact"][-1]["transition_J_m2"], 0, delta=.01)
        self.assertEqual(result["finite_sample_front"][1]["min_point"], "synthetic")
        # Only a melts in the specified range. Changing the time law must
        # keep this draw's actual masses, command identity and paired controls.
        rates = {"a": dict(melt_s=200, freeze_s=40, source="example")}
        moving = cycles["sample"](record, cards, cfg, protocol, 2., receipt, relaxation=rates)
        point = moving["draws"]["synthetic"]
        self.assertEqual(point["formulation_id"], draw["formulation_id"])
        self.assertEqual(point["masses_g"], draw["masses_g"])
        effect = 0.
        for trial, ref in zip(point["sessions"], draw["sessions"], strict=True):
            row = trial["contact"][-1]
            self.assertEqual(row["instant_control_front_J_m2"], ref["contact"][-1]["front_J_m2"])
            effect += row["front_J_m2"]-row["instant_control_front_J_m2"]
        self.assertLess(point["sessions"][0]["contact"][-1]["transition_J_m2"], 5)
        self.assertAlmostEqual(moving["paired_totals"]["rate_effect_front_J_m2"]["minimum"], effect)
        for invalid in ({}, {"b": rates["a"]}, {"a": None}):
            with self.assertRaisesRegex(ValueError, "relaxation"):
                cycles["sample"](record, cards, cfg, protocol, 2., receipt, relaxation=invalid)
        with self.assertRaisesRegex(ValueError, "distinct"):
            cycles["sample"](record, cards, cfg, protocol, 2., dict(receipt, reports=[weighing, weighing]))
        with self.assertRaisesRegex(ValueError, "mixed"):
            cycles["sample"](record, cards, cfg, protocol, 2., dict(receipt, weighing_record_blake3="c"*64))
        weighing["balance_point"]["slots"][0]["corrected_g"] = "1"
        with self.assertRaisesRegex(ValueError, "inconsistent"):
            api["blend"](record, cards, spec, weighing)

    def test_sampled_nonideal_single_species(self):
        p = m["Solid"](100, 330, 20000)
        activity = dict(counts={"a": {"u": 1}}, subgroups={"u": ["A", 1., 1.]},
                        interaction_K={}, model="original")
        curve = api["blend_curve"]([[(p, [0])]], [1.], ["a"], 329, 331, .25, .75, activity)
        self.assertEqual(len(curve), 4)
        self.assertAlmostEqual(curve[1][1], 0.)
        self.assertAlmostEqual(curve[2][1], 50.)

    def test_regular_shared_onset_and_congruent_jump(self):
        p = m["Solid"](100, 330, 20000)
        cells = [[(p, [0]), (p, [1])], [(p, [2]), (p, [3])]]
        activity = dict(model="regular", source="synthetic",
                        pairs=[dict(ingredients=["b", "a"], solid_J_mol=6000, liquid_J_mol=0)])
        curve = api["blend_curve"](cells, [25, 75, 50, 50], list("abab"), 290, 360, .25, 10, activity)
        # Two different feeds meet the same three-phase line. Only one of
        # them melts completely there. Tiny differences in root rounding must
        # not apply this jump twice or lower the enthalpy on the next knot.
        (onset,) = [x for x, y in zip(curve, curve[1:]) if x[0] == y[0]]
        self.assertTrue(305 < onset[0] < 307)
        self.assertTrue(all(y[1] >= x[1] for x, y in zip(curve, curve[1:])))
        self.assertTrue(40 < curve[-1][1] < 50)
        api["slab"]["chart"](curve, 1., 290)
        activity["pairs"][0]["solid_J_mol"] = 2000
        def equal(cold):
            return api["blend_curve"](cells[:1], [50, 50], ["a", "b"], cold, 360, .25, 10, activity)
        # Symmetric congruent transition, H = fusion - omega_s/4 per mole.
        self.assertIn([321.75, 0.], equal(290))
        self.assertIn([321.75, 48.75], equal(290))
        with self.assertRaisesRegex(ValueError, "ambiguous"):
            equal(321.75)

    def test_regular_issued_recipe_to_repeated_contact(self):
        folder = Path(__file__).with_name("counted")
        recipe, cards, spec, control, activity = (m["read"](folder/(name+".json")) for name in
            ("recipe", "synthetic-cards", "article", "protocol", "regular"))
        equilibrium = runpy.run_path(str(folder.parent/"coexist.py"))
        whole = equilibrium["simulate"](recipe, cards, spec["initial_K"], spec["hot_K"], activity)
        expected = spec["active_mass_fraction"] * whole["command"]["window_J_g"]
        heat = api["blend"](recipe, cards, spec, activity=activity)
        self.assertAlmostEqual(heat["layers"][0]["melt"][-1][1], expected)
        self.assertEqual(heat["interactions"], activity)
        cycles = runpy.run_path(str(folder.parent/"cycles.py"))
        out = cycles["blend"](recipe, cards, spec, control, 0, activity=activity)
        baseline = cycles["blend"](recipe, cards, spec, control, 0)
        self.assertEqual(out["layers"][0]["melt"], heat["layers"][0]["melt"])
        self.assertFalse(out["admitted"] or out["grants"])
        self.assertEqual(len(out["sessions"]), 2)
        for r, ref in zip(out["sessions"], baseline["sessions"], strict=True):
            end = r["contact"][-1]
            self.assertGreater(abs(end["front_J_m2"]-ref["contact"][-1]["front_J_m2"]), 1.)
            self.assertAlmostEqual(end["front_J_m2"], -end["probe_sensible_J_m2"], delta=1e-5)

    def test_eutectic_limits_and_loading(self):
        p = m["Solid"](100, 330, 20000)
        cold = 1/(1/330 + m["R"]*log(2)/20000)
        cells = [[(p, [0]), (p, [1])]]
        for masses, jump in (([50, 50], 50), ([25, 75], 25)):
            curve = api["blend_curve"](cells, masses, ["a", "b"], 280, 350, .25, .5, None)
            pairs = [(t, v-q) for (s, q), (t, v) in zip(curve, curve[1:]) if t == s]
            self.assertEqual(len(pairs), 1)
            self.assertAlmostEqual(pairs[0][0], cold)
            self.assertAlmostEqual(pairs[0][1], jump)
            self.assertAlmostEqual(curve[-1][1], 50)
        separated = [[(p, [0])], [(p, [1])]]
        self.assertFalse(api["blend_curve"](separated, [50, 50], [], 290, 310, .25, 1, None))
        chart = api["blend_curve"](separated, [50, 50], [], 310, 350, .25, 1, None)
        self.assertEqual([q for t, q in chart if t == 330], [0, 50])
        with self.assertRaisesRegex(ValueError, "ambiguous"):
            api["blend_curve"](separated, [50, 50], [], 330, 350, .25, 1, None)

    def test_increment_is_distinct_from_transition(self):
        result = api["heating"](299, 303, [0, 1, 2, 100], 1, .001, .0005, 1, 0, 1, 1000,
                                [("article", 1., plateau)])
        a, b = result["history"][2:]
        self.assertLess(a["incremental_front_J_m2"], a["transition_J_m2"])
        self.assertAlmostEqual(b["incremental_front_J_m2"], 10)

def article():
    def span(x, unit):
        return dict(lo=str(x), hi=str(x), unit=unit)

    def reading(mass):
        return dict(selected_g=str(mass), indicated_support=span(mass, "g"))

    link = dict(recipe_blake3="a"*64, weighing_record_blake3="b"*64, capsule_id="core")
    spec = dict(**link, hot_K=305, times_s=[0, 2, 50], step_s=1, thickness_m=.001, area_m2=10,
                resistance_before=0, k_W_mK=.0005, cells=1, heating_source="synthetic",
                cp_J_kgK=1000, melt_fraction=[[301, 0], [301, 1]])
    # 4 g capsules at 50% loading in 10 g. Melting 100 J/g core.
    # Only class A has crystallized. It has 1/4 of melting capacity.
    authority = dict(model_status="Estimated", admitted=False, grants=[])
    cap = dict(available_total=dict(lo=50., hi=50., unit="J"),
               available_per_final_mass=dict(lo=5., hi=5., unit="J/g-final-article"))
    end = dict(label="last", elapsed_s="100")
    body = dict(temperature_domain=span(300, "K"), melting_onset=dict(quantity=span(301, "K")),
                sensible_heat_capacity=dict(quantity=span(10, "J/K")))
    last = dict(**end, temperature_k=300, crystallized_energy_fraction=.8,
                classes=[dict(name="b", crystallized_fraction=0), dict(name="a", crystallized_fraction=1)])
    shares = [dict(name="a", melting_capacity_share="1/4"), dict(name="b", melting_capacity_share="3/4")]
    report = dict(**link, **authority, ok=True, schema="fchem.weighed-article-coupled-recharge.v1",
                  origin="illustrative", capsule_slot="capsules", binding=dict(class_melting_shares=shares),
                  weighing=dict(scale=span(2, "1"), offset=span(0, "g"), indicated_article=span(5, "g")),
                  composition=dict(programmed_g={"capsules": "4", "carrier": "8"},
                                   selected_net_loss_g="2", selected_remainder_fraction="3/5"),
                  original_inventory=dict(capsule_core_share=span("1/2", "1")),
                  selected_realization=dict(scale="2", offset_g="0", indicated_article_g="5", article_mass_g="10",
                                            uncertainty_propagated_through_thermal_history=False,
                                            capsule_core_share="1/2", core_mass_g="2", sensible_j_per_g_k="1",
                                            feed_readings=dict(capsules=reading(2), carrier=reading(4))),
                  specific_sensible_capacity=dict(quantity=span(1, "J/(g K)")),
                  melting_dsc=dict(branch="melting", enthalpy=dict(quantity=span(100, "J/g-core"))),
                  selected_inventory=dict(full_melting=span(200, "J"), sensible_capacity=dict(quantity=span(10, "J/K")),
                                          full_melting_per_finished_mass=span(20, "J/g-final-article")),
                  coupled=dict(**authority, stages=[last], thermal_body=body),
                  stage_capacities=[dict(**end, next_melt_capacity=deepcopy(cap))], final_next_melt_capacity=cap)
    return report, spec


class Meter(unittest.TestCase):
    def test_storage_offset_and_time_weights(self):
        diagnostic = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["storage_check"]
        # R=2, 2 J/m² sensible span and 10 J/m² transition over 12 s.
        forcing = [[0, 299, 301], [3, 299, 301], [12, 299, 301]]
        spec = dict(unit, melt=plateau, initial_J_g=0)
        result = diagnostic([spec], forcing, [299, 299, 300])
        self.assertEqual(result["storage_limit_K"], .5)
        self.assertEqual(result["mean_plate_minus_core_K"], .625)
        self.assertEqual(result["excess_K"], .125)
        other = diagnostic([dict(spec, cells=12)], forcing, [301, 301, 300])
        self.assertEqual(other["excess_K"], result["excess_K"])
        self.assertEqual(diagnostic([spec], forcing, [300]*3)["excess_K"], 0)
        with self.assertRaisesRegex(ValueError, "initial state"):
            diagnostic([dict(unit, initial_K=302)], forcing, [300]*3)

    def test_two_criteria_and_magnitude(self):
        meter = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))
        observed = [[20, 19, 20, 3, 4]]
        forecasts = {k: [[21, 19, 20, -3, -4]] for k in meter["METHODS"]}
        # Meets 1 K but falls short on relative improvement.
        self.assertFalse(meter["score"](forecasts, observed)["meets_both"])
        forecasts["sensible"][0][0] = 22
        result = meter["score"](forecasts, observed)
        self.assertTrue(result["meets_both"])
        self.assertEqual(result["branches"]["mae"]["upper_magnitude_W_m2"], 0)
        forecasts["branches"][0][0] = 21.5
        self.assertFalse(meter["score"](forecasts, observed)["meets_both"])
        with self.assertRaisesRegex(ValueError, "unpaired"):
            meter["score"](forecasts, observed*2)
        for invalid in ("20", True):
            with self.assertRaises(ValueError):
                meter["score"](forecasts, [[invalid, 19, 20, 3, 4]])

    def test_panel_drift_keeps_errors_without_claiming_frozen_passes(self):
        meter = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))
        targets = [[[20+i, 19, 20, 3, 4]] for i in range(4)]
        forecasts = {i: {k: [[i+(22 if k == "sensible" else 21), 19, 20, -3, -4]]
                         for k in meter["METHODS"]} for i in reversed(range(4))}
        for match in (True, False):
            cases, pooled, count = meter["score_panels"](forecasts, targets, match)
            self.assertEqual(count, 4 if match else None)
            self.assertEqual(len(cases), 4)
            for part in [pooled, *cases.values()]:
                self.assertIs(part["meets_both"], True if match else None)
                self.assertEqual(part["branches"]["mae"]["core_K"], 1.)
        with self.assertRaises(ValueError):
            meter["score_panels"](forecasts, targets[:-1], True)


class Recharged(unittest.TestCase):
    def test_class_weighted_available_inventory_and_cold_control(self):
        r, spec = article()
        result = api["recharge"](r, spec)
        self.assertEqual(result["recovered_fraction"], .25)
        cold = api["recharge"](r, dict(spec, hot_K=300.9))
        for hot, below in zip(result["scenarios"], cold["scenarios"], strict=True):
            self.assertAlmostEqual(hot["history"][-1]["transition_J_m2"], 5.)
            self.assertEqual(below["history"][-1]["transition_J_m2"], 0.)

    def test_inconsistent_report(self):
        for path, value in (("admitted", True), ("coupled.grants", ["pass"]), ("capsule_id", "other"),
                            ("selected_realization.scale", "1"), ("selected_realization.core_mass_g", "3"),
                            ("composition.selected_net_loss_g", "5"), ("melting_dsc.branch", "freezing"),
                            ("selected_inventory.full_melting.unit", "J/g-core"),
                            ("coupled.stages.0.classes.1.name", "b"),
                            ("coupled.stages.0.classes.1.crystallized_fraction", .8),
                            ("binding.class_melting_shares.0.melting_capacity_share", "1/2"),
                            ("final_next_melt_capacity.available_total.lo", 40)):
            r, spec = article()
            keys = path.split(".")
            obj = r
            for k in keys[:-1]:
                obj = obj[int(k) if k.isdigit() else k]
            obj[keys[-1]] = value
            with self.assertRaises(ValueError, msg=path):
                api["recharge"](r, spec)

    def test_inconsistent_heating(self):
        r, spec = article()
        for bad in (dict(heating_source=""), dict(melt_fraction=[[300, 0], [303, 1]]),
                    dict(melt_fraction=[[301, 0], [303, .7]]), dict(hot_K=298), dict(area_m2=0)):
            with self.assertRaises(ValueError):
                api["recharge"](r, dict(spec, **bad))


if __name__ == "__main__":
    unittest.main(verbosity=2)
