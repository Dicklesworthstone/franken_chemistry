"""Thermal checks independent of the experimental outcomes. Run with python3 -IB."""
from copy import deepcopy
from math import exp, log, sqrt
from pathlib import Path
import runpy
import unittest

api = runpy.run_path(str(Path(__file__).with_name("exposure.py")))
slab, m = api["slab"], api["m"]
sweep = runpy.run_path(str(Path(__file__).with_name("contact_sweep.py")))
simulate, Layer = slab["simulate"], slab["Layer"]
# One gram per square metre. Thermal mass 1 J/(m² K), half resistance 1 m² K/W.
unit = dict(name="a", thickness_m=.001, cells=1, rho_kg_m3=1, cp_J_kgK=1000,
            k_W_mK=.0005, initial_K=300)
plateau = [[300, 0], [300, 10]]


class Thermal(unittest.TestCase):
    def test_correction_matches_the_banded_reference_with_and_without_pivoting(self):
        import numpy as np
        from scipy.linalg import solve_banded

        solve = sweep["correction"]
        rng = np.random.default_rng(554)
        for cells in (1, 2, 3, 10, 16, 73, 1024, 2048):
            for pivot in (False, True):
                bands = rng.uniform(-1., 0., (3, cells))
                bands[0, 0] = bands[2, -1] = 0.
                bands[1] += 4.
                if pivot and cells > 1:
                    bands[1, 0], bands[2, 0] = 0., -1.
                rhs = rng.normal(size=cells)
                expected = solve_banded((1, 1), bands, rhs)
                actual = solve(bands, rhs)
                self.assertEqual(actual.tobytes(), expected.tobytes())
        with self.assertRaises(np.linalg.LinAlgError):
            solve(np.zeros((3, 4)), np.ones(4))
        for array in (0, 1):
            for value in (np.nan, np.inf, -np.inf):
                system = (np.ones((3, 4)), np.ones(4))
                system[array].flat[1] = value
                with self.assertRaises(ValueError):
                    solve(*system)

    def test_distinct_resistances_keep_their_own_states_and_stopping_times(self):
        import numpy as np

        # The insulated lane has zero residual. Other lanes need different
        # numbers of Newton corrections as they cross the two plateaus.
        forcing = [[0, 310, 300], [4, 337, 300], [11, 292, 300], [18, 246, 300]]
        rules = (None, dict(melt_s=1.5, freeze_s=2., source="lagged"))
        for cells in (1, 3, 11):
            for rule in rules:
                layers = [dict(unit, cells=cells, resistance_before=r, initial_K=296,
                               melt=[[300, 0], [300, 9]], freeze=[[298, 0], [298, 9]], relaxation=rule)
                          for r in (0., .01, .7, 2., 17., 113.)]
                columns = [slab["Column"]([p], None, front_insulated=i == 5) for i, p in enumerate(layers)]
                single = [slab["Column"]([p], None, front_insulated=i == 5) for i, p in enumerate(layers)]
                expected = [slab["drive"](col, forcing, .625) for col in single]
                actual = sweep["drive_columns"](slab, columns, forcing, .625)
                self.assertEqual(actual, expected)
                self.assertEqual(actual[-1]["iterations"], actual[-1]["steps"])
                self.assertGreater(actual[0]["iterations"], actual[-1]["iterations"])
                for group, reference in zip(columns, single, strict=True):
                    for field in ("energy", "t", "q", "transfer"):
                        self.assertEqual(getattr(group, field).tobytes(), getattr(reference, field).tobytes())
                self.assertFalse(np.shares_memory(columns[0].energy, columns[1].energy))

    def test_sweep_checks_interpolated_faces_before_a_zero_flux_step(self):
        # Both supplied temperatures are positive. Interpolation loses the
        # unit at the endpoint. Insulation must not hide the invalid kelvin.
        for size in (1, 2):
            columns = [slab["Column"]([unit], None, front_insulated=True) for _ in range(size)]
            with self.assertRaisesRegex(ValueError, "boundary kelvin"):
                sweep["drive_columns"](slab, columns, [[0, 1e18, 300], [1, 1, 300]], 1)
            self.assertTrue(all(c.iterations == 0 for c in columns))

    def test_sweep_matches_each_sensible_column_at_each_report(self):
        import numpy as np

        forcing = [[0, 308, 291], [5, 322, 299], [17, 292, 305]]
        specs = [dict(unit, cells=4, resistance_before=r) for r in (0., .05, 1., 4., 13.)]
        single = [slab["Column"]([p], .8) for p in specs]
        grouped = [slab["Column"]([p], .8) for p in specs]
        results = sweep["drive_columns"](slab, grouped, forcing, .3)
        for row, actual, expected in zip(results, grouped, single, strict=True):
            self.assertEqual(row, slab["drive"](expected, forcing, .3))
            for field in ("energy", "t", "q", "transfer"):
                self.assertEqual(getattr(actual, field).tobytes(), getattr(expected, field).tobytes())
        self.assertFalse(np.shares_memory(grouped[0].energy, grouped[1].energy))

    def test_sweep_cannot_share_the_wrong_transition_or_skip_a_budget(self):
        schedule = [[0, 302, 300], [2, 302, 300]]
        first = dict(unit, melt=plateau, initial_J_g=0.)
        for patch in (dict(cells=2), dict(initial_K=299), dict(rho_kg_m3=2),
                      dict(cp_J_kgK=1500), dict(melt=[[300, 0], [300, 20]]),
                      dict(relaxation=dict(source="different lag", melt_s=1, freeze_s=1))):
            pair = [slab["Column"]([p], None) for p in (first, dict(first, **patch))]
            with self.assertRaisesRegex(ValueError, "sweep"):
                sweep["drive_columns"](slab, pair, schedule, 1)
            self.assertTrue(all(c.iterations == 0 and c.energy[0] == 0 for c in pair))
        cols = [slab["Column"]([unit], None) for _ in range(4)]
        with self.assertRaisesRegex(ValueError, "fresh"):
            sweep["drive_columns"](slab, [cols[0], cols[0]], schedule, 1)
        with self.assertRaisesRegex(ValueError, "total sweep"):
            sweep["drive_columns"](slab, cols, schedule, 2/90000)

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

def stage_budget(available, mass):
    def exact(x, unit):
        return dict(lo=x, hi=x, unit=unit)
    # Both test articles have 2 g core with 100 J/g of full melting capacity.
    return dict(available_total=exact(available, "J"), available_per_final_mass=exact(available/mass, "J/g-final-article"),
                unrecharged_total=exact(200-available, "J"),
                unrecharged_per_final_mass=exact((200-available)/mass, "J/g-final-article"),
                capacity_balance_residual=exact(0, "J"))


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
    cap = stage_budget(50., 10)
    end = dict(label="last", elapsed_s="100")
    body = dict(temperature_domain=dict(lo="300", hi="301", unit="K"), initial_temperature=dict(quantity=span(300, "K")),
                melting_onset=dict(quantity=span(301, "K")),
                sensible_heat_capacity=dict(quantity=span(10, "J/K")))
    last = dict(**end, temperature_k=300, crystallized_energy_fraction=.5, duration=dict(quantity=span(100, "s")),
                conductance=dict(quantity=span(1, "W/K")), bath_temperature=dict(quantity=span(290, "K")),
                numerical_diagnostics=dict(work_evaluations=10), released_crystallization_energy_j=80,
                energy_residual_j=0, boundary_heat_into_specimen_j=-80, sensible_energy_change_j=0,
                classes=[dict(name="b", crystallized_fraction=0), dict(name="a", crystallized_fraction=1)])
    classes = [dict(name=k, crystallization_energy_share="1/2", full_crystallization_energy_j="80") for k in ("a", "b")]
    core = dict(kind="molecule", id="test")
    shares = [dict(name="a", melting_capacity_share="1/4"), dict(name="b", melting_capacity_share="3/4")]
    report = dict(**link, **authority, ok=True, schema="fchem.weighed-article-coupled-recharge.v1",
                  authority="unadmitted", source_documents_verified=False, formulation_id="test",
                  origin="illustrative", capsule_slot="capsules", binding=dict(class_melting_shares=shares),
                  weighing=dict(scale=span(2, "1"), offset=span(0, "g"), indicated_article=span(5, "g")),
                  composition=dict(programmed_g={"capsules": "4", "carrier": "8"},
                                   selected_net_loss_g="2", selected_remainder_fraction="3/5"),
                  original_inventory=dict(capsule_core_share=span("1/2", "1")),
                  selected_realization=dict(scale="2", offset_g="0", indicated_article_g="5", article_mass_g="10",
                                            uncertainty_propagated_through_thermal_history=False, source="light",
                                            crystallization_j_per_g_core="80",
                                            capsule_core_share="1/2", core_mass_g="2", sensible_j_per_g_k="1",
                                            feed_readings=dict(capsules=reading(2), carrier=reading(4))),
                  specific_sensible_capacity=dict(quantity=span(1, "J/(g K)")),
                  melting_dsc=dict(core=core, branch="melting", enthalpy=dict(quantity=span(100, "J/g-core"))),
                  crystallization_dsc=dict(core=core, branch="crystallization", enthalpy=dict(quantity=span(80, "J/g-core"))),
                  selected_inventory=dict(crystallization_energy=dict(quantity=span(160, "J")),
                                          full_melting=span(200, "J"), sensible_capacity=dict(quantity=span(10, "J/K")),
                                          full_melting_per_finished_mass=span(20, "J/g-final-article")),
                  coupled=dict(**authority, stages=[last], thermal_body=body, initial_state="fully-remelted",
                               controls=dict(maximum_work=1000, energy_tolerance_j=1e-6), classes=classes,
                               physical_uncertainty_enclosure=False, crystallization_energy=dict(quantity=span(160, "J/specimen"))),
                  stage_capacities=[dict(**end, next_melt_capacity=deepcopy(cap))], final_next_melt_capacity=cap)
    return report, spec


class Meter(unittest.TestCase):
    def test_board_minimum_matches_eliminating_both_corrections_on_irregular_windows(self):
        from fractions import Fraction
        from itertools import combinations, product
        balance = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["board_balance"]
        board = dict(unit, initial_K=273.15)
        times, plate = [0, 1, 3, 7], [0, 1, 2, 1]

        def area(v, i, j):
            return sum(Fraction((times[k+1]-times[k])*(v[k]+v[k+1]), 2) for k in range(i, j))

        for flux in product((-2, 0, 1), repeat=4):
            windows = [(times[j]-times[i], area(plate, i, j), area(flux, i, j))
                       for i, j in combinations(range(4), 2)]
            # Eliminate the common flux bias between *all* window pairs.
            # Each line gives a lower bound on storage for a given gain.
            lines = [((t*a-u*x)/(t+u), (u*y-t*b)/(t+u))
                     for (t, x, y), (u, a, b) in product(windows, repeat=2)]
            # Eliminate the gain by intersecting opposite slopes.
            required = max([b for a, b in lines if a == 0]+[
                (a*d-c*b)/(a-c) for a, b in lines for c, d in lines if c < 0 < a])
            fit = balance(board, times, plate, [0]*4, flux)["least_storage"]
            self.assertAlmostEqual(fit["minimum_J_m2"], float(required), msg=flux)
            self.assertAlmostEqual(fit["multiple_of_limit"], float(required))
            gain, bias = fit["signed_conductance_W_m2K"], fit["flux_offset_W_m2"]
            peak = max(abs(y-gain*x-bias*t) for t, x, y in windows)
            self.assertAlmostEqual(peak, float(required), msg=flux)

    def test_least_board_storage_handles_signed_gain_bias_and_unexcited_boundaries(self):
        balance = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["board_balance"]
        board = dict(unit, initial_K=273.15)
        times = [0, 1, 2, 3]
        for sign in (-1, 1):
            q = [sign*v+5 for v in [0, 8, 16, -10]]
            fit = balance(board, times, times, [0]*4, q)["least_storage"]
            self.assertEqual(len(fit["witness_knots"]), 2)
            self.assertGreater(fit["multiple_of_limit"], 1)
            self.assertEqual(fit["signed_conductance_W_m2K"]*sign, -.5)
            self.assertEqual(fit["flux_offset_W_m2"], 5+sign*8.5)

        flat = balance(board, times, [0]*4, [0]*4, times)["least_storage"]
        self.assertIsNone(flat["multiple_of_limit"])
        self.assertEqual(flat["minimum_J_m2"], 1)
        self.assertEqual(len(flat["witness_knots"]), 1)
        exact = balance(board, times, times, [0]*4, [8]*4)["least_storage"]
        self.assertEqual(exact["minimum_J_m2"], 0)
        self.assertEqual(exact["signed_conductance_W_m2K"], 0)
        self.assertEqual(exact["witness_knots"], [])

    def test_board_conductivity_interval_preserves_offset_sign_and_unequal_times(self):
        balance = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["board_balance"]
        board = dict(unit, initial_K=273.15)
        # Linear 1 K/s rise and a meter with 4 W/(m² K) conductance.
        # At t=1 the departure from the 0..3 chord is -1 K s.
        for sign in (1, -1):
            for shift in (0, 80):
                q = [4*sign*t+shift for t in [0, 1, 3]]
                r = balance(board, [0, 1, 3], [0, 1, 3], [0]*3, q)
                self.assertEqual(r["storage_limit_J_m2"], 1.5)
                self.assertEqual(r["lower"]["drop_K_s"], -1)
                self.assertEqual(r["lower"]["flux_J_m2"], -4*sign)
                self.assertEqual(r["remaining_polarities"], ["positive_inward" if sign > 0 else "positive_outward"])
                self.assertAlmostEqual(r["lower"]["signed_k_W_mK"], .001*(sign*4-1.5))
                self.assertAlmostEqual(r["upper"]["signed_k_W_mK"], .001*(sign*4+1.5))

    def test_board_balance_detects_exact_decimal_cancellation_and_closed_equality(self):
        balance = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["board_balance"]
        board = dict(unit, initial_K=273.15)
        # The plate-to-interface drop is 0.20 K in both intervals even
        # though subtraction in binary64 gives different values.
        plate, inside = [.3, .4, .5], [.1, .2, .3]
        for q, impossible in (([0, .5, 1], False), ([0, .5, 1.01], True)):
            r = balance(board, [0, 1, 2], plate, inside, q)
            self.assertEqual(r["storage_limit_J_m2"], .25)
            self.assertIsNone(r["lower"])
            self.assertIsNone(r["upper"])
            if impossible:
                self.assertEqual(r["zero_drop_conflict"]["knots"], [0, 1, 2])
                self.assertEqual(r["zero_drop_conflict"]["drop_K_s"], 0)
                self.assertEqual(r["remaining_polarities"], [])
            else:
                self.assertIsNone(r["zero_drop_conflict"])
                self.assertEqual(len(r["remaining_polarities"]), 2)

    def test_board_balance_rejects_mutually_incompatible_three_point_constraints(self):
        balance = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["board_balance"]
        r = balance(dict(unit, initial_K=273.15), [0, 1, 2, 3], [0, 1, 2, 3], [0]*4, [0, 8, 16, -10])
        self.assertGreater(r["lower"]["signed_k_W_mK"], 0)
        self.assertLess(r["upper"]["signed_k_W_mK"], 0)
        self.assertNotEqual(r["lower"]["knots"], r["upper"]["knots"])
        self.assertEqual(r["remaining_polarities"], [])
        self.assertIsNone(r["zero_drop_conflict"])
        self.assertTrue(r["rounding"]["excluded"])

    def test_rounding_can_remove_a_nominal_board_contradiction(self):
        balance = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["board_balance"]
        board = dict(unit, initial_K=273.15)
        times = [0, 1, 2, 3, 4]
        # Each temperature can shift 0.004 K in opposite directions. At
        # conductance 1000, the resulting unrounded drops explain q exactly.
        for sign in (1, -1):
            flux = [sign*(1000*t+e) for t, e in zip(times, [8, 8, -8, -8, 8], strict=True)]
            r = balance(board, times, times, [0]*5, flux)
            self.assertEqual(r["remaining_polarities"], [])
            rounding = r["rounding"]
            self.assertFalse(rounding["excluded"])
            self.assertGreaterEqual(rounding["max_conductance_W_m2K"], 1000)
            expanded = rounding["relaxed"]
            self.assertLessEqual(expanded["lower"]["signed_k_W_mK"], sign)
            self.assertGreaterEqual(expanded["upper"]["signed_k_W_mK"], sign)
            # Nominal 2 J/m² plus 0.005 for the span, 0.01 for flux,
            # and 0.02 times the upper bound on conductance.
            self.assertAlmostEqual(expanded["storage_limit_J_m2"],
                                   2.015+.02*rounding["max_conductance_W_m2K"])

    def test_rounding_needs_a_resolved_temperature_contrast(self):
        balance = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["board_balance"]
        for drop in (0, .01):
            r = balance(dict(unit, initial_K=273.15), [0, 1, 2], [0, drop, 2*drop], [0]*3, [0, 10, 40])
            self.assertEqual(r["rounding"], dict(excluded=False, reason="insufficient temperature variation"))

    def test_board_balance_rejects_unrepresentable_inputs_before_integer_arithmetic(self):
        balance = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["board_balance"]
        for t, q in ((.5, 1), (1, 1.001), (172801, 1), (1, 100001), (1, False), (1, float("nan"))):
            with self.assertRaises(ValueError):
                balance(unit, [0, t], [1, 2], [1, 1], [0, q])
        for spec in (dict(unit, resistance_before=1), dict(unit, melt=plateau, initial_J_g=0),
                     dict(unit, cp_J_kgK=1e12)):
            with self.assertRaises(ValueError):
                balance(spec, [0, 1], [1, 2], [1, 1], [0, 1])

    def test_board_polarities_match_intersection_of_every_window_offset(self):
        from fractions import Fraction
        from itertools import combinations, product
        balance = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["board_balance"]
        board = dict(unit, initial_K=273.15)
        times = [0, 1, 3, 7]
        plate = [0, 1, 2, 1]
        # Independent elimination. Every pair of window constraints on
        # the same flux offset must intersect, including disjoint windows.
        for flux in product((-2, 0, 1), repeat=len(times)):
            def area(values, i, j):
                return sum(Fraction((times[k+1]-times[k])*(values[k]+values[k+1]), 2) for k in range(i, j))
            windows = [(times[j]-times[i], area(plate, i, j), area(flux, i, j))
                       for i, j in combinations(range(len(times)), 2)]
            lo, hi = -float("inf"), float("inf")
            for (t, x, y), (u, a, b) in product(windows, repeat=2):
                # (y-g*x-1)/t <= (b-g*a+1)/u, since the storage bound is 1.
                lhs, rhs = u*x-t*a, u*(y-1)-t*(b+1)
                if lhs > 0:
                    lo = max(lo, rhs/lhs)
                elif lhs < 0:
                    hi = min(hi, rhs/lhs)
                elif rhs > 0:
                    lo = float("inf")
            expected = []
            if lo <= hi and hi > 0:
                expected.append("positive_inward")
            if lo <= hi and lo < 0:
                expected.append("positive_outward")
            r = balance(board, times, plate, [0]*len(times), flux)
            self.assertEqual(r["remaining_polarities"], expected, flux)
            if expected:
                self.assertAlmostEqual(r["lower"]["signed_k_W_mK"], .001*lo)
                self.assertAlmostEqual(r["upper"]["signed_k_W_mK"], .001*hi)

    def test_separated_layers_match_a_steady_gradient_with_both_flux_orientations(self):
        run = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["separated"]
        # Steady conduction entirely above the melting ramp. Drive 30 W/m²
        # through both boards and the insert, with its center at 32 Celsius.
        board = .0125/.19
        insert = .001/.205+.009/((18*.2+.205)/19)
        a, b = 305.15+15*insert, 305.15-15*insert
        interfaces = [[t, a, b] for t in (0, 666, 172494)]
        plates = [[t, a+30*board, b-30*board] for t, _, _ in interfaces]
        for scale in (1, 2):
            outcome = run(True, plates, interfaces, scale)
            for key, value in dict(core=32, sensible=32, upper=30, lower=-30, upper_jump=0, lower_jump=0).items():
                self.assertEqual(len(outcome[key]), 3)
                for result in outcome[key]:
                    self.assertAlmostEqual(result, value, places=7)

    def test_measured_interfaces_decouple_the_boards_from_phase_and_the_core_from_plates(self):
        run = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["separated"]
        # At equal boundary ramps each face eventually supplies half the
        # board's sensible heat rate. The opposite board stays isothermal.
        interfaces = [[0, 298, 298], [36000, 302, 298]]
        base = run(False, interfaces, interfaces, 1)
        self.assertAlmostEqual(base["upper"][-1], .0125*720*1090*4/36000/2, places=7)
        self.assertAlmostEqual(base["lower"][-1], 0., places=7)
        different = run(False, [[0, 299, 297], [36000, 303, 297]], interfaces, 1)
        for key in ("core", "sensible"):
            self.assertEqual(list(different[key]), list(base[key]))
        for key, sign in (("upper", 1), ("lower", -1)):
            self.assertAlmostEqual(different[key][-1]-base[key][-1], sign*.19/.0125, places=7)
            self.assertAlmostEqual(different[key+"_jump"][-1]-base[key+"_jump"][-1], sign*.19/.0125, places=7)
        slow = run(False, interfaces, interfaces, 1, dict(melt_s=5000, freeze_s=5000, source="test"))
        for key in ("sensible", "upper", "lower"):
            self.assertEqual(list(base[key]), list(slow[key]))
        self.assertGreater(max(abs(base["core"]-slow["core"])), .001)

    def test_interface_score_retains_flux_signs_and_never_scores_boundary_inputs(self):
        meter = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))
        values = meter["np"].array([2., -3.])
        fields = dict(core=values+20, sensible=values+19, upper=values, lower=-values,
                      upper_jump=values, lower_jump=values)
        rows = [[21, 50, 60, -2, -2], [17, 55, 62, 3, 3]]
        fine = dict(fields, core=values+20.5)
        score = meter["interface_score"]
        result = score(fields, fine, rows)
        self.assertEqual(result["mesh_core_mae_K"], .5)
        r = result["branches"]
        self.assertEqual((r["core_mae_K"], r["peak_core_K"], r["core_bias_K"]), (.5, 1, .5))
        self.assertEqual((r["sensible_mae_K"], result["refined"]["core_mae_K"]), (.5, 1))
        for name, inward in (("upper", 5), ("lower", 0)):
            self.assertEqual(r[name], dict(magnitude_mae_W_m2=0, if_positive_inward_mae_W_m2=inward,
                                           if_positive_outward_mae_W_m2=5-inward, mean_abs_interface_jump_W_m2=2.5))
        self.assertEqual(result, score(fields, fine, [[a, 0, 0, b, c] for a, _, _, b, c in rows]))
        with self.assertRaises(ValueError):
            score(fields, fine, rows[:1])

    def test_separated_boundaries_require_aligned_clocks_and_kelvin(self):
        meter = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))
        valid = [[0, 299, 299], [900, 301, 301]]
        for row in ([1, 299, 300], [900, 0, 300], [900, 300, True], [900, 300], [900, 300, float("inf")]):
            with self.assertRaises(ValueError):
                meter["separated"](True, valid, [valid[0], row], 1)
        for rows in (valid[:1], valid[::-1], [valid[0], valid[0]], [valid[0], [172800, 299, 299]]):
            with self.assertRaises(ValueError):
                meter["separated"](True, rows, rows, 1)
        with self.assertRaises(ValueError):
            meter["interface_replay"]([valid]*4, [[[28]*5]]*4)

    def test_midpoint_integrates_outer_and_central_storage_independent_of_cells(self):
        budget = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["midpoint_budget"]
        # R=6. The three layers have mean weights 0.5, 1.25, 0.5.
        layers = [unit, dict(unit, name="core", melt=plateau, initial_J_g=0), dict(unit, name="b")]
        self.assertEqual(budget(layers, 299, 301), .5*2+1.25*12+.5*2)
        for n in (1, 4, 8):
            self.assertEqual(budget([dict(p, cells=n) for p in layers], 299, 301), 17)
        for bad in ([], layers[:2], [unit, unit, dict(unit, k_W_mK=.001)],
                    [dict(unit, resistance_before=.01)], [dict(unit, initial_K=302)]):
            with self.assertRaises(ValueError):
                budget(bad, 299, 301)

    def test_cancelling_core_errors_can_rule_out_every_constant_correction(self):
        meter = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))
        plates = [[t, 299, 301] for t in (0, 3, 6, 9, 12)]
        core = [299, 299, 300, 301, 301]
        self.assertEqual(meter["storage_check"]([unit], plates, core)["mean_plate_minus_core_K"], 0)
        out = meter["window_check"]([unit], plates, core)
        self.assertEqual(out["budget_K_s"], .5)
        self.assertEqual((out["windows"], out["violations_at_zero"]), (10, 8))
        self.assertEqual(out["lower"], dict(start=0, end=1, duration_s=3, correction_K=5/6))
        self.assertEqual(out["upper"], dict(start=3, end=4, duration_s=3, correction_K=-5/6))
        self.assertIsNone(out["interval_K"])

    def test_individually_compatible_panels_need_not_share_an_offset(self):
        meter = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))
        plates = [[[0, 290, 310], [1e6, 290, 310]]]*4
        targets = [[[300-273.15]]*2 for _ in plates]
        shared = meter["panel_windows"](plates, targets)
        lo, hi = shared["shared_interval_K"]
        self.assertLess(lo, 0)
        self.assertGreater(hi, 0)
        targets[1] = [[298-273.15]]*2
        targets[3] = [[302-273.15]]*2
        split = meter["panel_windows"](plates, targets)
        self.assertTrue(all(case["interval_K"] for case in split["cases"].values()))
        self.assertIsNone(split["shared_interval_K"])
        self.assertEqual((split["lower_case"], split["upper_case"]), ("RT28HC-6K", "SP26E-6K"))

    def test_window_bounds_use_elapsed_time_global_span_and_closed_intervals(self):
        run = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["window_check"]
        plates = [[1, 299, 301], [2, 300, 300], [5, 300, 300]]
        for sign in (-1, 1):
            out = run([unit], plates, [300-sign]*3)
            self.assertEqual(out["interval_K"], [sign-.125, sign+.125])
            self.assertEqual(out["violations_at_zero"], 3)
        out = run([unit], plates, [299, 300, 300])
        self.assertEqual(out["violations_at_zero"], 0)
        self.assertEqual(out["interval_K"], [0, 1/6])
        flat = run([unit], [[0, 300, 300], [1, 300, 300]], [300, 300])
        self.assertEqual(flat["interval_K"], [0, 0])
        self.assertEqual(flat["minimum_budget"], dict(knots=None, witness_K_s=0, correction_K=0, attained_K_s=0))

    def test_minimum_budget_is_invariant_to_constant_bias_and_sign(self):
        run = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["window_check"]
        plates = [[t, 299, 301] for t in (1, 3, 9)]
        # Areas 2 and -6 give a chord of slope -0.5 and an excursion of 3 K s.
        for sign in (1, -1):
            for shift in (0, 3):
                core = [300+shift+sign*d for d in (-2, 0, 2)]
                result = run([unit], plates, core)["minimum_budget"]
                self.assertEqual(result, dict(knots=[0, 1, 2], witness_K_s=3, correction_K=-.5*sign-shift,
                                              attained_K_s=3))
        self.assertEqual(run([unit], plates, [298]*3)["minimum_budget"],
                         dict(knots=None, witness_K_s=0, correction_K=2, attained_K_s=0))

    def test_minimum_budget_matches_every_chord_and_every_corrected_window(self):
        from itertools import combinations, product
        fn = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["minimum_budget"]
        times = [0, 1, 4, 5, 7, 11]
        for areas in product((-2, 0, 1), repeat=5):
            # Exhaust the triples without selecting hull edges.
            gap = max(abs(sum(areas[i:k])-sum(areas[i:j])*(times[k]-times[i])/(times[j]-times[i]))
                      for i, k, j in combinations(range(6), 3))
            result = fn(times, areas)
            bias = result["correction_K"]
            largest = max(abs(sum(areas[i:j])-bias*(times[j]-times[i])) for i, j in combinations(range(6), 2))
            self.assertAlmostEqual(result["witness_K_s"], gap, places=12)
            self.assertAlmostEqual(result["attained_K_s"], gap, places=12)
            self.assertAlmostEqual(largest, gap, places=12)

    def test_window_refuses_malformed_measurements_and_nonfinite_integrals(self):
        run = runpy.run_path(str(Path(__file__).with_name("heat_meter.py")))["window_check"]
        start, end = [0, 299, 301], [1, 299, 301]
        for samples in ([True, 300], [300], ["300", 300], [0, 300], [float("nan"), 300]):
            with self.assertRaises(ValueError):
                run([unit], [start, end], samples)
        for last in (start, [-1, 299, 301], [1, False, 301], [1, 299, 0], [1, 300], [1e308, 299, 301]):
            with self.assertRaises(ValueError):
                run([unit], [start, last], [297, 297])
        with self.assertRaises(ValueError):
            run([unit], [[t, 299, 301] for t in range(1025)], [300]*1025)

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


def counted_articles():
    """Two synthetic whole articles. The second has more mass but less recovered energy."""
    def span(lo, hi, unit):
        return dict(lo=lo, hi=hi, unit=unit)

    def exact(x, unit):
        return span(str(x), str(x), unit)

    first, spec = article()
    first["weighing"]["indicated_article"]["hi"] = "11/2"
    other = deepcopy(first)
    other["selected_realization"].update(source="heavy", indicated_article_g="11/2", article_mass_g="11")
    other["composition"].update(selected_net_loss_g="1", selected_remainder_fraction="7/11")
    other["selected_inventory"].update(full_melting_per_finished_mass=exact("200/11", "J/g-final-article"),
                                       sensible_capacity=dict(quantity=exact(11, "J/K")))
    other["coupled"]["thermal_body"]["sensible_heat_capacity"]["quantity"] = exact(11, "J/K")
    # Native rows charge solver work in label order, independent of JSON array order.
    first["coupled"]["controls"]["maximum_work"] = 990
    stage = other["coupled"]["stages"][0]
    stage["classes"][1]["crystallized_fraction"] = .5
    stage.update(temperature_k=300.5, crystallized_energy_fraction=.25, released_crystallization_energy_j=40,
                 boundary_heat_into_specimen_j=-34.5, sensible_energy_change_j=5.5)
    cap = stage_budget(25, 11)
    other["final_next_melt_capacity"] = cap
    other["stage_capacities"][0]["next_melt_capacity"] = deepcopy(cap)
    mean = dict(label="last", elapsed_s="100", temperature=span(300.375, 300.375, "K"),
                released_crystallization_energy=span(50, 50, "J"), available_total=span(31.25, 31.25, "J"),
                available_per_final_mass=span(65/22, 65/22, "J/g-final-article"))
    return dict(schema="fchem.counted-article-coupled-recharge.v1", ok=True, authority="unadmitted",
                admitted=False, grants=[], model_status="Estimated", source="synthetic counts",
                scope="declared finite sample only", capsule_slot="capsules", count=4, distinct=2,
                observations=[dict(source="light", count=1, report=first), dict(source="heavy", count=3, report=other)],
                mean_capsule_fraction=dict(feed="1/3", finished="41/110"), maximum_work=1000, work_evaluations=20,
                stage_means=[mean]), spec


class Recharged(unittest.TestCase):
    def test_rest_search_requires_every_member_and_grid_at_the_same_stage(self):
        sample, test = counted_articles()
        test.update(times_s=[0, 2])
        base = api["recharge"](sample, test, margin_K=1, targets=[.8, .1], refine_by=2, after_stage="last")
        out = api["recharge"](sample, test, margin_K=1, targets=[.8, .1], refine_by=2, select_above=1.9)
        self.assertIsNone(out["earliest_tested"])
        stage, = out["stages"]
        self.assertFalse(stage["meets_targets"])
        self.assertEqual([g["meets_targets"] for g in stage["grids"]], [False, True])
        for grid, direct in zip(stage["grids"], (base, base["refinement"]["report"]), strict=True):
            self.assertTrue(all(m["history"][-1]["incremental_front_J_m2"] > 1.9 for m in direct["scenario_means"]))
            self.assertEqual([v["source"] for v in grid["cases"]], ["heavy", "heavy", "light", "light"])
            self.assertEqual([v["incremental_front_J_m2"] for v in grid["cases"]],
                             [s["history"][-1]["incremental_front_J_m2"] for r in direct["observations"]
                              for s in r["report"]["scenarios"]])
        self.assertEqual(stage["grids"][0]["cases"][0]["checks"], dict(melt=True, recovery=True, gain=False))
        approved = api["recharge"](sample, test, margin_K=1, targets=[.8, .1], refine_by=2, select_above=1.8)
        self.assertEqual(approved["earliest_tested"], dict(label="last", elapsed_s="100"))
        self.assertEqual(approved["grants"], [])

    def test_rest_search_keeps_ambiguous_jumps_and_charges_every_bath(self):
        r, test = article()
        r["coupled"]["stages"][0]["duration"]["quantity"].update(lo="50", hi="50")
        for collection in (r["coupled"]["stages"], r["stage_capacities"]):
            early = deepcopy(collection[0])
            early.update(label="early", elapsed_s="50")
            collection.insert(0, early)
        search = dict(margin_K=4, targets=[.9, .25], select_above=0)
        result = api["recharge"](r, test, **search)
        self.assertIsNone(result["earliest_tested"])
        self.assertEqual([s["meets_targets"] for s in result["stages"]], [None, None])
        gain = result["stages"][0]["grids"][0]["cases"][0]["incremental_front_J_m2"]
        equal = api["recharge"](r, test, **dict(search, select_above=gain))
        self.assertFalse(equal["stages"][0]["meets_targets"])
        clear = api["recharge"](r, test, **dict(search, margin_K=3))
        self.assertEqual(clear["earliest_tested"], dict(label="early", elapsed_s="50"))
        self.assertEqual(len(clear["stages"]), 2)
        for change in (dict(after_stage="last"), dict(targets=None), dict(select_above=-1),
                       dict(select_above=True), dict(select_above=float("nan"))):
            with self.assertRaisesRegex(ValueError, "rest search"):
                api["recharge"](r, test, **dict(search, **change))
        with self.assertRaisesRegex(ValueError, "heating grid"):
            api["recharge"](r, dict(test, hot_K=0, times_s=[0, 50001]), **search)
        for collection in (r["coupled"]["stages"], r["stage_capacities"]):
            collection[0]["label"] = "last"
        with self.assertRaisesRegex(ValueError, "distinct nonempty"):
            api["recharge"](r, test, **search)

    def test_support_reaches_series_resistance_limit_and_can_return_heat(self):
        report, test = article()
        support = dict(temperature_K=299, resistance_m2K_W=1, source="synthetic")
        out = api["recharge"](report, test, support=support)["scenarios"][0]
        self.assertFalse(out["rear_insulated"])
        end = out["history"][-1]
        # 6 K between plates, 2 m² K/W in the film, 1 at the support.
        self.assertAlmostEqual(end["front_W_m2"], 2)
        self.assertAlmostEqual(end["rear_W_m2"], 2)
        self.assertAlmostEqual(end["layers"]["article"]["mean_K"], 303)
        self.assertAlmostEqual(end["sensible_J_m2"], 3)
        self.assertAlmostEqual(end["transition_J_m2"], 5)
        self.assertAlmostEqual(end["front_J_m2"]-end["rear_J_m2"], 8)
        self.assertGreater(end["rear_J_m2"], 90)
        warm = api["recharge"](report, test, support=dict(support, temperature_K=303))
        self.assertLess(warm["scenarios"][0]["history"][1]["rear_J_m2"], 0)
        for change in (dict(temperature_K=True), dict(temperature_K=0), dict(resistance_m2K_W=-1),
                       dict(source=" "), dict(resistance_m2K_W=float("inf")), dict(back_K=303)):
            with self.assertRaisesRegex(ValueError, "support"):
                api["recharge"](report, test, support=dict(support, **change))

    def test_probe_support_conserves_heat_by_article_and_in_the_mean(self):
        sample, test = counted_articles()
        probe = dict(cells=2, thickness_m=.001, k_W_mK=.0005, rho_kg_m3=1, cp_J_kgK=1000, source="synthetic")
        support = dict(temperature_K=299, resistance_m2K_W=0, source="thermostat")
        result = api["recharge"](sample, test, probe, support=support, refine_by=2, after_stage="last")
        for grid in (result, result["refinement"]["report"]):
            for i, mean in enumerate(grid["scenario_means"]):
                cases = [row["report"]["scenarios"][i] for row in grid["observations"]]
                for case in cases:
                    self.assertIsNone(case["equilibrium"])
                    self.assertFalse(case["rear_insulated"])
                    self.assertEqual(case["support"], support)
                    for s in case["history"]:
                        self.assertAlmostEqual(s["layers"]["article"]["rear_K"], 299)
                        self.assertAlmostEqual(305-s["probe_mean_K"], s["front_J_m2"])
                for j, v in enumerate(mean["history"]):
                    heavy, light = [case["history"][j] for case in cases]
                    for field in ("rear_J_m2", "sensible_J_m2", "incremental_front_J_m2", "control_rear_J_m2"):
                        self.assertAlmostEqual(v[field], (3*heavy[field]+light[field])/4)
                    self.assertAlmostEqual(v["front_J_m2"]-v["rear_J_m2"], v["sensible_J_m2"]+v["transition_J_m2"])
                    self.assertAlmostEqual(v["incremental_front_J_m2"], v["incremental_rear_J_m2"]
                                           +v["incremental_sensible_J_m2"]+v["transition_J_m2"])

    def test_earlier_stage_uses_its_own_temperature_and_melting_shares(self):
        for temp in (299.5, 300.5):
            r, test = article()
            r["coupled"]["thermal_body"]["temperature_domain"]["lo"] = "299"
            stages = r["coupled"]["stages"]
            prefix = deepcopy(stages[0])
            prefix["classes"][1]["crystallized_fraction"] = .25
            prefix.update(label="earlier", elapsed_s="40", temperature_k=temp, crystallized_energy_fraction=.125,
                          released_crystallization_energy_j=20, sensible_energy_change_j=10*(temp-300),
                          boundary_heat_into_specimen_j=10*(temp-300)-20)
            prefix["duration"]["quantity"].update(lo="40", hi="40")
            stages[0]["duration"]["quantity"].update(lo="60", hi="60")
            stages.insert(0, prefix)
            r["stage_capacities"].insert(0, dict(label="earlier", elapsed_s="40", next_melt_capacity=stage_budget(12.5, 10)))
            selected = api["recharge"](r, test, after_stage="earlier", margin_K=1)
            self.assertEqual(selected["after_stage"], {"label": "earlier", "elapsed_s": "40"})
            self.assertEqual(selected["recovered_fraction"], .0625)
            self.assertEqual(selected["scenarios"][0]["layers"][0]["initial_K"], temp)
            self.assertAlmostEqual(selected["scenarios"][0]["history"][-1]["transition_J_m2"], 1.25)
            self.assertEqual(api["recharge"](r, test)["recovered_fraction"], .25)
            only = deepcopy(r)
            only["coupled"]["stages"] = stages[:1]
            only["stage_capacities"] = r["stage_capacities"][:1]
            only["final_next_melt_capacity"] = stage_budget(12.5, 10)
            self.assertEqual(selected["scenarios"], api["recharge"](only, test, margin_K=1)["scenarios"])
            for bad in ("unknown", "EARLIER", "", 1):
                with self.assertRaisesRegex(ValueError, "unique cooling"):
                    api["recharge"](r, test, after_stage=bad)
            stages[-1]["label"] = "earlier"
            with self.assertRaisesRegex(ValueError, "unique cooling"):
                api["recharge"](r, test, after_stage="earlier")
            stages[-1]["label"] = "last"
            stages[-1]["boundary_heat_into_specimen_j"] = -20
            with self.assertRaisesRegex(ValueError, "stage heat"):
                api["recharge"](r, test, after_stage="earlier")

    def test_stage_selection_keeps_the_whole_counted_inventory(self):
        sample, test = counted_articles()
        expected = api["recharge"](sample, test)
        out = api["recharge"](sample, test, after_stage="last", refine_by=2)
        self.assertEqual(out["scenario_means"], expected["scenario_means"])
        for grid in (out, out["refinement"]["report"]):
            self.assertEqual(grid["after_stage"], {"label": "last", "elapsed_s": "100"})
            for item in grid["observations"]:
                self.assertEqual(item["report"]["after_stage"], grid["after_stage"])
        for field, value in (("unrecharged_total", 170), ("unrecharged_per_final_mass", 15),
                             ("capacity_balance_residual", -1)):
            bad = deepcopy(sample)
            r = bad["observations"][-1]["report"]
            for cap in (r["final_next_melt_capacity"], r["stage_capacities"][0]["next_melt_capacity"]):
                cap[field].update(lo=value, hi=value)
            with self.assertRaisesRegex(ValueError, "inventory|capacity balance"):
                api["recharge"](bad, test, after_stage="last")
        # Sorted label order is heavy, light. Change the second article in that order.
        sample["observations"][0]["report"]["coupled"]["stages"][0]["label"] = "different"
        with self.assertRaisesRegex(ValueError, "different weighing"):
            api["recharge"](sample, test, after_stage="last")

    def test_gf55_window_distinguishes_melt_and_recovery_and_leaves_jumps_open(self):
        # Synthetic 34 °C interface, 1 K margin and 30 min at 22 °C. All three
        # scan onsets exceed the return temperature. They cannot decide both counters.
        fast = 1-exp(-1800/60)
        mixed = (fast+1-exp(-1800/7500))/2
        self.assertAlmostEqual(mixed, .607, places=3)
        for onset, recovered, expected in ((312.15, fast, (False, True)), (300.15, fast, (True, True)),
                                           (300.15, mixed, (True, False))):
            result = api["operating_window"]([[onset, 0], [onset+2, 1]], recovered, 307.15, 1, [.9, .9])
            self.assertEqual((result["meets_melt"], result["meets_recovery"]), expected)

        r, test = article()
        a = api["recharge"](r, test, margin_K=4, targets=[.5, .5])["scenarios"][0]["operating_window"]
        self.assertEqual(a["melt_fraction_at_limit"], {"lo": 0, "hi": 1})
        self.assertIsNone(a["meets_melt"])
        self.assertFalse(a["meets_recovery"])  # .25 of melting capacity, .5 of crystallization heat
        self.assertEqual(a["first_full_interval_s"], [1, 2])
        self.assertEqual(a["peak_transition_J_m2"], 5)
        for args in (dict(margin_K=True), dict(margin_K=-1), dict(margin_K=400), dict(targets=[0, 0]),
                     dict(margin_K=0, targets=[1.1, .1]), dict(margin_K=1, targets=[0, True])):
            with self.assertRaises(ValueError):
                api["recharge"](r, test, **args)

    def test_surface_extrema_use_accepted_steps_and_the_pad_side(self):
        r, test = article()
        test.update(cells=4, times_s=[0, 50], step_s=.25, resistance_before=.2, melt_fraction=[[301, 0], [303, 1]])
        probe = dict(cells=4, thickness_m=.001, k_W_mK=.0005, rho_kg_m3=1, cp_J_kgK=1000, source="synthetic")
        sparse = api["recharge"](r, test, probe, margin_K=.2, targets=[.5, .2], refine_by=2)
        for factor, out in ((1, sparse), (2, sparse["refinement"]["report"])):
            mesh = dict(test, cells=4*factor, step_s=.25/factor, times_s=[i/(4*factor) for i in range(200*factor+1)])
            dense = api["recharge"](r, mesh, dict(probe, cells=4*factor))["scenarios"][0]["history"][1:]
            hottest = max(dense, key=lambda s: s["layers"]["article"]["front_K"])
            case = out["scenarios"][0]
            window = case["operating_window"]
            peak = window["hottest_contact"]
            self.assertNotIn("article_face_K", case["history"][0])
            self.assertLess(peak["time_s"], 50)
            self.assertEqual(peak["time_s"], hottest["time_s"])
            self.assertEqual(peak["article_face_K"], hottest["layers"]["article"]["front_K"])
            self.assertEqual(peak["opposing_face_K"], hottest["layers"]["probe"]["rear_K"])
            self.assertAlmostEqual(peak["opposing_face_K"]-peak["article_face_K"], .2*peak["front_W_m2"])
            self.assertAlmostEqual(window["peak_transition_J_m2"], max(r["transition_J_m2"] for r in dense))
            self.assertAlmostEqual(window["melt_fraction_at_limit"]["lo"], (peak["article_face_K"]-.2-301)/2)
            self.assertTrue(window["meets_recovery"])
            self.assertIsNone(window["first_full_interval_s"])
        sample, spec = counted_articles()
        paired = api["recharge"](sample, spec, margin_K=1, targets=[.5, .2])
        self.assertEqual([row["report"]["scenarios"][0]["operating_window"]["meets_recovery"]
                          for row in paired["observations"]], [False, True])

    def test_refinement_finds_a_missed_transition_on_each_boundary(self):
        r, test = article()
        test.update(step_s=.05, times_s=[0, .05, .1, .15, .2, .25, .5, 1, 2])
        probe = dict(cells=1, thickness_m=.001, k_W_mK=.0005, rho_kg_m3=1, cp_J_kgK=1000, source="synthetic")
        for plate in (None, probe):
            result = api["recharge"](r, test, plate, refine_by=4)
            refinement = result.pop("refinement")
            self.assertEqual(result, api["recharge"](r, test, plate))
            fine = api["recharge"](r, dict(test, cells=4, step_s=.0125), dict(plate, cells=4) if plate else None)
            self.assertEqual(refinement["report"], fine)
            self.assertEqual(refinement["factor"], 4)
            diffs, = refinement["differences"]
            self.assertEqual(diffs["source"], "light")
            for i, comparison in enumerate(diffs["scenarios"]):
                changes = comparison["transition_changes"]
                self.assertEqual(changes[0]["time_s"], .05)
                self.assertEqual(changes[0]["base_J_m2"], 0)
                self.assertGreater(changes[0]["refined_J_m2"], 0)
                rows = zip(result["scenarios"][i]["history"], fine["scenarios"][i]["history"], strict=True)
                self.assertEqual(comparison["max_gain_delta_J_m2"],
                                 max(abs(a["incremental_front_J_m2"]-b["incremental_front_J_m2"]) for a, b in rows))
                if plate:
                    self.assertEqual(result["scenarios"][i]["equilibrium"], fine["scenarios"][i]["equilibrium"])

    def test_refinement_keeps_counted_means_and_preflights_combined_work(self):
        sample, test = counted_articles()
        refined = api["recharge"](sample, test, refine_by=3)["refinement"]
        self.assertEqual(refined["report"], api["recharge"](sample, dict(test, cells=3, step_s=1/3)))
        self.assertEqual([row["source"] for row in refined["differences"]], ["heavy", "light"])
        for factor in (True, 1, 2., 5):
            with self.assertRaisesRegex(ValueError, "refine-by"):
                api["recharge"](sample, test, refine_by=factor)
        # The first three pairs exceed a step, cell-step or output limit only together.
        # The last case exceeds the layer cell cap on the finer grid alone.
        # hot_K=0 would fail for a different reason if either solver were started.
        for change in (dict(times_s=[0, 20000]), dict(cells=300, times_s=[0, 5000]),
                       dict(times_s=list(range(850))), dict(cells=513)):
            with self.assertRaisesRegex(ValueError, "counted heating grid"):
                api["recharge"](sample, dict(test, hot_K=0, **change), refine_by=2)

    def test_reaction_allocation_closes_before_escape(self):
        def span(lo, hi, unit):
            return dict(lo=lo, hi=hi, unit=unit)

        inputs = [dict(name=k, quantity=span("0", "1", "eq"))
                  for k in ("water_demand", "nonwater_demand", "supplied_nco")]
        mass = span("0", "5", "g")
        receipt = dict(authority="unadmitted", convention=dict(id="PU-CONV-1"), inputs=inputs, output=mass)
        gas = dict(generation_receipt=receipt, nonwater_demand=inputs[1]["quantity"], supplied_nco=inputs[2]["quantity"],
                   water_reaction="exhaust-limiting-reagent", loss_model="co2-only", water_extent=span("0", "1", "mol"),
                   retained_co2_fraction=dict(quantity=span("0", "1", "1")), generated_co2=mass, retained_co2=mass)
        reaction = dict(water_demand_eq="0.2", nonwater_demand_eq="0.175", supplied_nco_eq="0.335",
                        water_extent_mol="0.09", retained_fraction="0.5", reacted_nonwater_eq="0.155",
                        remaining_nco_eq="0", generated_co2_g="3.96081", retained_co2_g="1.980405", escaped_co2_g="1.980405")
        escaped = api["rational"]("396081/200000")
        check = api["check_reaction"]
        check(gas, reaction, escaped)
        # Excess supply leaves 0.025 eq NCO after consuming every demand.
        check(gas, dict(reaction, water_demand_eq="0.18", supplied_nco_eq="0.38",
                        reacted_nonwater_eq="0.175", remaining_nco_eq="0.025"), escaped)
        for k, v in (("water_demand_eq", "0.17"), ("nonwater_demand_eq", "0.15"),
                     ("supplied_nco_eq", "0.32"), ("water_extent_mol", "0.1"), ("remaining_nco_eq", "0.001"),
                     ("retained_fraction", "0.6"), ("retained_co2_g", "1.9804050000000000001"),
                     ("generated_co2_g", "3.96082"), ("escaped_co2_g", "1.980404")):
            with self.subTest(field=k), self.assertRaises(ValueError):
                check(gas, dict(reaction, **{k: v}), escaped)

    def recipe_article(self):
        weighed, test = article()
        expected = api["recharge"](weighed, test)
        test.pop("weighing_record_blake3")
        test["capsule_slot"] = "capsules"
        issued = dict(ok=True, authority="unadmitted")
        loss = dict(lo="1", hi="3", unit="g")
        share = weighed["original_inventory"]["capsule_core_share"]
        core = dict(kind="molecule", id="test")
        model = dict(name="capsules", role="pcm-capsule",
                     ingredient=dict(kind="pcm-subassembly", core=core, core_mass_fraction=share))
        ingredient = dict(kind="pcm-subassembly", id="core", subassembly=dict(core_mass_fraction=share))
        masses = weighed["composition"]["programmed_g"]
        slots = [dict(name=k, commanded_amount=dict(value=v, unit="g"), ingredient=ingredient if k == "capsules" else {})
                 for k, v in masses.items()]
        doc = dict(**issued, admitted=False, schema="fchem.recipe.report.v1", formulation_id="test", slots=slots,
                   entry_basis=dict(amount_unit="g"), input=dict(document_blake3="a"*64, source_documents_verified=False))
        design = dict(**issued, grants=[], recipe_document=doc, recipe=dict(id="test", slots=[model]),
                      physical_batch=dict(weighed=False, grams_per_entry_unit="1", mass_g="12"))
        bound = dict(**issued, design=design, expected_formulation="test", batch_mass_g="12", slot_masses_g=masses)
        support = dict(escaped_co2_mass=loss, capsule_core_share=share, law=None)
        composition = dict(basis="final-after-co2", capsule_slot="capsules", feed_mass_g="12", capsule_mass_g="4",
                           joint_support=support)
        scan = dict(weighed["melting_dsc"], document_blake3="d"*64)
        card = dict(scan, enthalpy=scan["enthalpy"]["quantity"])
        latent = dict(authority="unadmitted", point=None, joint_segment=None, core=scan["core"], card=card)
        foam = dict(**issued, schema="fchem.foam.v1", bound_pu=bound, composition=composition, point=None,
                    gas=dict(escaped_co2=loss), latent_budget=latent)
        parts = dict(capsule_core_share="1/2", final_mass_g="10", core_mass_g="2", shell_mass_g="2", matrix_mass_g="6")
        selected = dict(**parts, source="synthetic selection", escaped_co2_mass_g="2", original_supports_retained=True,
                        uncertainty_propagated_through_thermal_history=False, specific_sensible_capacity_j_per_g_k="1",
                        crystallization_enthalpy_j_per_g_core="80")
        inv = dict(weighed["selected_inventory"])
        inv.update(selected_full_melting_capacity=inv.pop("full_melting"),
                   selected_full_melting_per_final_mass=inv.pop("full_melting_per_finished_mass"))
        report = {k: weighed[k] for k in ("admitted", "grants", "model_status", "coupled", "specific_sensible_capacity",
                                          "crystallization_dsc", "final_next_melt_capacity", "stage_capacities")}
        report.update(**issued, schema="fchem.recipe-coupled-recharge.v1", foam=foam, source_documents_verified=False,
                      binding=dict(weighed["binding"], formulation_id="test", capsule_slot="capsules", capsule_id="core"),
                      capsule_state=dict(conserved_core_is_a_model_assumption=True), selected_realization=selected,
                      melting_dsc=scan, thermal_inventory=inv)
        return report, test, expected

    def test_recipe_reheat_binds_core_gas_and_thermal_selection(self):
        report, test, expected = self.recipe_article()
        foam, selected = report["foam"], report["selected_realization"]
        design = foam["bound_pu"]["design"]
        doc, core = design["recipe_document"], design["recipe"]["slots"][0]["ingredient"]["core"]
        card, support = foam["latent_budget"]["card"], foam["composition"]["joint_support"]
        direct = api["recharge"](report, test)
        self.assertEqual(direct["scenarios"], expected["scenarios"])
        self.assertEqual(direct["origin"], "computed")
        self.assertIsNone(direct["reaction"])
        self.assertNotIn("weighing_record_blake3", direct)
        foam["point"] = dict(selected, escaped_co2_g="2", capsule_fraction="2/5", core_fraction="1/5",
                             shell_fraction="1/5", matrix_fraction="3/5")
        self.assertEqual(api["recharge"](report, test), direct)
        for obj, key, value in ((design["physical_batch"], "weighed", True), (doc["input"], "document_blake3", "b"*64),
                                (core, "id", "other"), (card, "document_blake3", "a"*64),
                                (support, "law", "uniform"), (foam["point"], "shell_fraction", "0.20000000000000001"),
                                (selected, "core_mass_g", "3"), (selected, "escaped_co2_mass_g", "1"),
                                (selected, "source", ""), (test, "capsule_slot", "different")):
            old, obj[key] = obj[key], value
            with self.subTest(field=key), self.assertRaises(ValueError):
                api["recharge"](report, test)
            obj[key] = old
        with self.assertRaises(ValueError):
            api["recharge"](report, dict(test, weighing_record_blake3="b"*64))

    def test_reheat_selects_joint_heat_before_applying_crystallized_shares(self):
        report, test, expected = self.recipe_article()
        foam, selected = report["foam"], report["selected_realization"]
        latent, scan = foam["latent_budget"], report["melting_dsc"]
        inv, card = report["thermal_inventory"], latent["card"]
        foam["composition"]["joint_support"]["capsule_core_share"].update(lo="1/4", hi="3/4")
        scan.update(revision="synthetic", declared_tier="T-QUARANTINE", scan_rate_k_per_min="10",
                    cycle_index=2, thermal_history="second heating")
        scan["enthalpy"]["source"] = "synthetic melting"
        card.update(scan, source=scan["enthalpy"]["source"], cycle=2, enthalpy=scan["enthalpy"]["quantity"])
        card["enthalpy"].update(lo="90", hi="110")
        inv["original_full_melting_capacity"] = dict(lo="90", hi="330", unit="J")
        latent["total_batch"] = deepcopy(inv["original_full_melting_capacity"])
        # At 1/2 the interpolated core mass is 2 g and melting heat is 100 J/g.
        # Multiplying them gives 200 J. Interpolating endpoint energies would give 190 J.
        segment = dict(support_kind="closed-line-segment", authority="unadmitted", law=None,
                       source="synthetic paired states", denominator_lower_g="9",
                       start=dict(escaped_co2_g="1", core_share="1/4", enthalpy_j_per_g_core="110"),
                       end=dict(escaped_co2_g="3", core_share="3/4", enthalpy_j_per_g_core="90"),
                       total_batch=dict(bounds=dict(lo="110", hi="270", unit="J"),
                                        method="quadratic-stationary-point"),
                       per_final_mass=dict(bounds=dict(lo="10", hi="30", unit="J/g-final-article"),
                                           method="rational-interval-subdivision"))
        for row in (segment["total_batch"], segment["per_final_mass"]):
            row.update(attained=dict(row["bounds"]), status="Exact", residual_gap="0", subdivisions=1)
        latent["joint_segment"] = segment
        choice = dict(source=segment["source"], coordinate="1/2", enthalpy_j_per_g_core="100")
        selected["melting_segment"] = choice
        replay = api["recharge"](report, test)
        self.assertEqual(replay["scenarios"], expected["scenarios"])
        self.assertEqual(replay["full_J_g"], (20., 20.))
        self.assertEqual(replay["joint_segment"], segment)
        self.assertEqual(replay["recovered_fraction"], .25)
        for obj, key, value in (
                (choice, "coordinate", "0.50000000000000001"), (choice, "enthalpy_j_per_g_core", "110"),
                (segment, "law", "uniform"), (segment, "authority", "verified"), (segment, "source", "another"),
                (segment["start"], "core_share", "1/3"), (segment["end"], "escaped_co2_g", "2"),
                (card, "cycle", 3), (segment, "denominator_lower_g", "10"),
                (segment["total_batch"]["bounds"], "hi", "201"), (latent["total_batch"], "hi", "270"),
                (segment["per_final_mass"]["bounds"], "lo", "19"),
                (segment["total_batch"], "subdivisions", True),
                (selected, "melting_segment", None), (latent, "joint_segment", None),
                (inv["selected_full_melting_capacity"], "lo", "180")):
            old, obj[key] = obj[key], value
            with self.subTest(field=key), self.assertRaises(ValueError):
                api["recharge"](report, test)
            obj[key] = old
        # Both altered endpoints still average to the selected point but lie
        # outside the DSC support. Checking the selected point alone would pass.
        segment["start"]["enthalpy_j_per_g_core"] = "111"
        segment["end"]["enthalpy_j_per_g_core"] = "89"
        with self.assertRaisesRegex(ValueError, "support"):
            api["recharge"](report, test)

    def test_joint_projection_certifies_interior_heat_and_attainment(self):
        from fractions import Fraction
        masses, heats = (Fraction(1), Fraction(2)), (Fraction(3), Fraction(1))

        def verify(denominator, method, upper, attained, gap="0", status="Exact"):
            lo = str(Fraction(2, denominator[1]))
            row = dict(bounds=dict(lo=lo, hi=upper, unit="u"), attained=dict(lo=lo, hi=attained, unit="u"),
                       method=method, status=status, residual_gap=gap, subdivisions=1)
            api["check_projection"](row, "u", masses, heats, denominator)

        # (1+t)(3-2t) peaks at 1/4. Both endpoints and the midpoint miss the peak.
        quadratic = "quadratic-stationary-point"
        verify((1, 1), quadratic, "25/8", "25/8")
        with self.assertRaisesRegex(ValueError, "excludes"):
            verify((1, 1), quadratic, "3", "3")
        # Dividing by 4+t shifts the maximum to an irrational coordinate.
        varying = "rational-interval-subdivision"
        verify((4, 5), varying, "7/9", "3/4", "1/36", "Conservative")
        with self.assertRaisesRegex(ValueError, "excludes"):
            verify((4, 5), varying, "3/4", "3/4")
        with self.assertRaisesRegex(ValueError, "unattainable"):
            verify((4, 5), varying, "7/9", "7/9")
        for gap, status in (("1/37", "Conservative"), ("1/36", "Exact")):
            with self.assertRaisesRegex(ValueError, "enclosure"):
                verify((4, 5), varying, "7/9", "3/4", gap, status)
        masses = (Fraction(2), Fraction(2))
        verify((4, 5), "linear-fractional-endpoints", "3/2", "3/2")

    def test_finite_probe_stops_on_plateau_and_matches_the_sensible_limit(self):
        report, test = article()
        probe = dict(cells=1, thickness_m=.001, k_W_mK=.0005, rho_kg_m3=1, cp_J_kgK=1000, source="synthetic")
        result = api["recharge"](report, test, probe)
        for scenario in result["scenarios"]:
            last = scenario["history"][-1]
            # Each body has an areal heat capacity of 1 J/(m² K). The probe gives
            # up four joules, one heats the article and three go into the plateau.
            self.assertAlmostEqual(last["probe_mean_K"], 301)
            self.assertAlmostEqual(last["sensible_control_probe_mean_K"], 302.5)
            self.assertAlmostEqual(last["front_J_m2"], 4)
            self.assertAlmostEqual(last["transition_J_m2"], 3)
            self.assertAlmostEqual(last["incremental_front_J_m2"], 1.5)
            limit = scenario["equilibrium"]
            self.assertAlmostEqual(limit["temperature_K"], 301)
            self.assertAlmostEqual(limit["transition_J_m2"], 3)
            self.assertAlmostEqual(limit["fraction_of_recovered"], .6)
            self.assertAlmostEqual(limit["minimum_probe_thickness_for_full_melt_m"], .0015)
        below = api["recharge"](report, dict(test, hot_K=300.8), probe)
        end = below["scenarios"][0]["history"][-1]
        self.assertAlmostEqual(end["probe_mean_K"], 300.4)
        self.assertEqual(end["incremental_front_J_m2"], 0)
        self.assertEqual(end["transition_J_m2"], 0)
        self.assertIsNone(below["scenarios"][0]["equilibrium"]["minimum_probe_thickness_for_full_melt_m"])
        for bad in (dict(source=""), dict(cells=True), dict(cp_J_kgK=0), dict(initial_K=400),
                    dict(resistance_before=.02), dict(melt=[[300, 0], [301, 1]])):
            with self.assertRaisesRegex(ValueError, "probe"):
                api["recharge"](report, test, dict(probe, **bad))

    def test_analytic_probe_limit_on_a_ramp_and_without_recovered_heat(self):
        report, test = article()
        probe = dict(cells=4, thickness_m=.001, k_W_mK=.01, rho_kg_m3=1, cp_J_kgK=1000, source="synthetic")
        test.update(times_s=[0, 1, 500], melt_fraction=[[301, 0], [303, 1], [310, 1]])
        result = api["recharge"](report, test, probe)
        case = result["scenarios"][0]
        # 5 = 2*(T-300) + 5*(T-301)/2. The chart is already saturated at 303 K.
        q = case["equilibrium"]
        self.assertAlmostEqual(q["temperature_K"], 301+2/3)
        self.assertAlmostEqual(q["fraction_of_recovered"], 1/3)
        self.assertAlmostEqual(q["minimum_probe_thickness_for_full_melt_m"], .004)
        self.assertAlmostEqual(q["temperature_K"], case["history"][-1]["probe_mean_K"])
        for thickness, fraction in ((.00399, False), (.004, True), (.00401, True)):
            out = api["recharge"](report, test, dict(probe, thickness_m=thickness))
            self.assertEqual(out["scenarios"][0]["equilibrium"]["fraction_of_recovered"] == 1, fraction)
        stage = report["coupled"]["stages"][0]
        stage["classes"][1]["crystallized_fraction"] = 0
        stage.update(crystallized_energy_fraction=0, released_crystallization_energy_j=0, boundary_heat_into_specimen_j=0)
        for cap in (report["final_next_melt_capacity"], report["stage_capacities"][0]["next_melt_capacity"]):
            cap.update(stage_budget(0, 10))
            self.assertEqual(cap["available_total"]["hi"], 0)
        empty = api["recharge"](report, test, probe, margin_K=1)["scenarios"][0]
        self.assertIsNone(empty["operating_window"]["first_full_interval_s"])
        self.assertIsNone(empty["operating_window"]["peak_transition_s"])
        self.assertNotIn("meets_melt", empty["operating_window"])
        self.assertIsNone(empty["equilibrium"]["fraction_of_recovered"])
        self.assertIsNone(empty["equilibrium"]["minimum_probe_thickness_for_full_melt_m"])
        self.assertTrue(all(r["incremental_front_J_m2"] == 0 for r in empty["history"]))

    def test_counted_probe_conserves_each_article_and_shares_only_its_own_control(self):
        sample, test = counted_articles()
        test.update(cells=5, resistance_before=.05)
        probe = dict(cells=4, thickness_m=.001, k_W_mK=.001, rho_kg_m3=1, cp_J_kgK=2000, source="synthetic")
        result = api["recharge"](sample, test, probe)
        for row in result["observations"]:
            direct = next(r["report"] for r in sample["observations"] if r["source"] == row["source"])
            self.assertEqual(row["report"], api["recharge"](direct, test, probe))
            for run in row["report"]["scenarios"]:
                self.assertEqual(run["cells"], 9)
                for state in run["history"]:
                    sensor = state["layers"]["probe"]
                    pad = state["layers"]["article"]
                    q = state["front_J_m2"]
                    self.assertAlmostEqual(q, 2*(305-sensor["mean_K"]))
                    self.assertAlmostEqual(q, pad["sensible_J_m2"]+pad["transition_J_m2"])
                    self.assertAlmostEqual(sensor["rear_K"]-pad["front_K"], .05*state["front_W_m2"])
                    self.assertEqual((sensor["front_J_m2"], pad["rear_J_m2"]), (0, 0))
        for mean in result["scenario_means"]:
            for s in mean["history"]:
                self.assertAlmostEqual(s["incremental_front_J_m2"],
                                       2*(s["sensible_control_probe_mean_K"]-s["probe_mean_K"]))
        with self.assertRaisesRegex(ValueError, "counted heating grid"):
            api["recharge"](sample, dict(test, hot_K=0, times_s=[0, 10000]), dict(probe, cells=700))

    def test_counted_reheat_matches_separate_articles_and_normalizes_before_averaging(self):
        sample, test = counted_articles()
        before = deepcopy((sample, test))
        out = api["recharge"](sample, test)
        self.assertEqual((sample, test), before)
        self.assertEqual(out["colour"], "Estimated")
        self.assertFalse(out["admitted"] or out["grants"])
        self.assertEqual(out["count"], 4)
        light, heavy = [api["recharge"](r["report"], test) for r in sample["observations"]]
        self.assertEqual([r["report"] for r in out["observations"]], [heavy, light])
        self.assertEqual([r["recovered_fraction"] for r in (light, heavy)], [.25, .125])
        self.assertEqual([m["melting_endpoint"] for m in out["scenario_means"]], ["lo", "hi"])
        for i, mean in enumerate(out["scenario_means"]):
            for j, row in enumerate(mean["history"]):
                a, b = [x["scenarios"][i]["history"][j] for x in (light, heavy)]
                for k in ("front_J_m2", "incremental_front_J_m2", "transition_J_m2"):
                    self.assertAlmostEqual(row[k], (a[k]+3*b[k])/4)
                self.assertAlmostEqual(row["transition_J_g_finished"],
                                       (a["transition_J_m2"]/10+3*b["transition_J_m2"]/11)*10/4)
            self.assertAlmostEqual(mean["history"][-1]["transition_J_g_finished"], 65/22)
            self.assertNotAlmostEqual(mean["history"][-1]["transition_J_g_finished"], (50+75)/(10+33))
        sample["observations"].reverse()
        self.assertEqual(out, api["recharge"](sample, test))

    def test_counted_reheat_refuses_mixed_histories_and_oversized_work_before_solving(self):
        sample, test = counted_articles()
        for path, value in (("count", 3), ("distinct", True), ("admitted", True), ("work_evaluations", 11),
                            ("observations.1.source", "light"), ("observations.0.count", True),
                            ("mean_capsule_fraction.finished", "16/43"), ("stage_means.0.temperature.lo", 300),
                            ("stage_means.0.elapsed_s", "99"), ("stage_means.0.available_per_final_mass.hi", 3),
                            ("observations.1.report.formulation_id", "other"),
                            ("observations.1.report.coupled.stages.0.temperature_k", 300.25),
                            ("observations.1.report.coupled.stages.0.bath_temperature.quantity.hi", "291"),
                            ("observations.1.report.coupled.stages.0.released_crystallization_energy_j", 39),
                            ("observations.1.report.coupled.controls.maximum_work", 999),
                            ("observations.1.report.selected_realization.source", "light"),
                            ("observations.1.report.selected_realization.core_mass_g", "1"),
                            ("observations.1.report.selected_realization.crystallization_j_per_g_core", "81"),
                            ("observations.1.report.coupled.grants", ["pass"])):
            bad = deepcopy(sample)
            obj = bad
            *keys, leaf = path.split(".")
            for k in keys:
                obj = obj[int(k) if k.isdigit() else k]
            obj[leaf] = value
            with self.subTest(path=path), self.assertRaises(ValueError):
                api["recharge"](bad, test)
        with self.assertRaisesRegex(ValueError, "counted heating grid"):
            api["recharge"](sample, dict(test, hot_K=0, times_s=[0, 50001]))

    def test_class_weighted_available_inventory_and_cold_control(self):
        r, spec = article()
        result = api["recharge"](r, spec)
        self.assertEqual(result["recovered_fraction"], .25)
        cold = api["recharge"](r, dict(spec, hot_K=300.9))
        for hot, below in zip(result["scenarios"], cold["scenarios"], strict=True):
            self.assertAlmostEqual(hot["history"][-1]["transition_J_m2"], 5.)
            self.assertEqual(below["history"][-1]["transition_J_m2"], 0.)

    def test_inconsistent_report(self):
        r, spec = article()
        r["coupled"]["stages"][0].update(energy_residual_j=1, boundary_heat_into_specimen_j=-81)
        with self.assertRaisesRegex(ValueError, "residual exceeds tolerance"):
            api["recharge"](r, spec)
        for path, value in (("admitted", True), ("coupled.grants", ["pass"]), ("capsule_id", "other"),
                            ("coupled.classes.1.full_crystallization_energy_j", "81"),
                            ("coupled.stages.0.boundary_heat_into_specimen_j", -78),
                            ("coupled.stages.0.duration.quantity.lo", "98"),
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
