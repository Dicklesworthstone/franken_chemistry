"""Independent contact solutions, conservation and reversal tests."""
from copy import deepcopy
import runpy
import unittest
from math import pi, sqrt
from pathlib import Path

import numpy as np

c = runpy.run_path(str(Path(__file__).with_name("cycles.py")))
sensor = runpy.run_path(str(Path(__file__).with_name("sensor.py")))
replay = runpy.run_path(str(Path(__file__).with_name("contact_replay.py")))
s = c["slab"]
unit = dict(cells=1, thickness_m=.001, k_W_mK=.0005, rho_kg_m3=1, cp_J_kgK=1000)
sample = dict(unit, name="pad", initial_K=300)


def protocol(**params):
    result = dict(probe=unit, strain=0, pressure_Pa=1000, loaded_k_W_mK={"pad": .0005},
                  contact_resistance=0, probe_back_resistance=None, contact_rear_resistance=None,
                  ambient_K=300, rest_s=10, rest_step_s=1, rest_front_resistance=None,
                  rest_rear_resistance=None, cycles=2, cell_size_m=.001, source="synthetic")
    return dict(result, **params)


class ContactTests(unittest.TestCase):
    def test_face_sweep_replays_each_contact_probe_and_carried_inventory_separately(self):
        pad = dict(sample, cells=4, melt=[[302, 0], [302, 4]], freeze=[[301, 0], [301, 4]],
                   relaxation=dict(melt_s=1.3, freeze_s=4, source="finite test"))
        parameters = protocol(probe=dict(unit, cells=3), strain=.18, cycles=3, record_probe=True,
                              rest_front_resistance=.003, rest_step_s=.6)
        faces = [.08, .001, .04, .2, .07]
        original = deepcopy((pad, parameters, faces))
        args = [pad], 340, [0, .2, 3, 10], .7
        solo = [c["history"](*args, **dict(parameters, contact_resistance=r)) for r in faces]
        for order in (faces, faces[::-1]):
            combined = c["surface_histories"](*args, order, **parameters)
            self.assertEqual(combined, solo if order == faces else solo[::-1])
        self.assertNotEqual(solo[0][-1], solo[1][-1])
        self.assertEqual(original, (pad, parameters, faces))
        for invalid in ([], [0, -1], [0, float("nan")], [0]*33):
            with self.assertRaisesRegex(ValueError, "resistance sweep"):
                c["surface_histories"](*args, invalid, **parameters)

    def test_transition_accounting_preserves_signed_rest_and_carried_energy(self):
        # Delayed melting continues during an insulated rest. On reuse the
        # denominator includes stored energy from the previous contact.
        pad = dict(sample, melt=[[302, 0], [302, 4]],
                   relaxation=dict(melt_s=100, freeze_s=30, source="finite test"))
        history = c["history"]([pad], 340, [0, 10], 1, **protocol())
        a, b = c["phase_history"](history)
        self.assertLess(a["recharged_J_m2"], 0)
        self.assertLess(a["recharge_fraction"], 0)
        self.assertEqual(b["start_inventory_J_m2"], a["after_rest_inventory_J_m2"])
        self.assertGreater(b["end_inventory_J_m2"], b["transition_J_m2"])
        for row in (a, b):
            self.assertAlmostEqual(row["recharged_J_m2"], -row["rest"]["transition_J_m2"])
            self.assertAlmostEqual(row["recharge_fraction"], row["recharged_J_m2"]/row["end_inventory_J_m2"])
        summary, passed = c["phase_score"]({"pad": [a, b]}, c["phase_targets"](None, 0), "point")
        self.assertFalse(passed["pad"])
        self.assertEqual(summary["recharge_limit"], {"point": "pad", "after_use": 1})

    def test_transition_and_recharge_keep_their_own_denominators_and_last_use(self):
        score = c["phase_score"]
        targets = c["phase_targets"](5, .75)
        rows = [dict(transition_J_m2=6, recharge_fraction=.75),
                dict(transition_J_m2=5, recharge_fraction=-.5)]
        summary, passed = score({"pad": rows}, targets, "point")
        self.assertTrue(passed["pad"])
        self.assertEqual(summary["minimum_recharge_fraction"], .75)
        self.assertEqual(summary["transition_limit"], {"point": "pad", "use": 2})
        rows[-1]["transition_J_m2"] = 4.99
        self.assertFalse(score({"pad": rows}, targets, "point")[0]["meets_targets"])
        rows.append(dict(transition_J_m2=6, recharge_fraction=1))
        summary, _ = score({"pad": rows}, c["phase_targets"](None, 0), "point")
        self.assertFalse(summary["meets_targets"])
        self.assertEqual(summary["recharge_limit"]["after_use"], 2)

    def test_unresolved_inventory_and_inconsistent_stages(self):
        for pad in (sample, dict(sample, melt=[[301, 0], [301, 1e-9]])):
            sessions = c["history"]([pad], 340, [0, 10], 1, **protocol())
            rows = c["phase_history"](sessions)
            self.assertIsNone(rows[0]["recharge_fraction"])
            summary, _ = c["phase_score"]({"x": rows}, c["phase_targets"](1, None), "point")
            self.assertIsNone(summary["minimum_recharge_fraction"])
            self.assertFalse(summary["meets_targets"])
            with self.assertRaisesRegex(ValueError, "resolved transition inventory"):
                c["phase_score"]({"x": rows}, c["phase_targets"](None, 0), "point")
        for change, message in (
            (lambda s: s[0]["after_rest"].update(front_J_m2=1), "heat balance"),
            (lambda s: s[0]["contact"][-1].update(rear_J_m2=1), "heat balance"),
            (lambda s: s[0]["contact"][-1].update(transition_J_m2=1, rear_J_m2=-1), "inventory"),
            (lambda s: s[1]["contact"][0].update(inventory_J_m2=1), "between uses"),
            (lambda s: s[1]["after_rest"].update(remaining_chart_J_m2=2), "capacity"),
        ):
            bad = deepcopy(sessions)
            change(bad)
            with self.subTest(message=message), self.assertRaisesRegex(ValueError, message):
                c["phase_history"](bad)

    def test_total_preserves_joint_draw_across_contacts(self):
        def draw(values):
            return dict(sessions=[dict(contact=[dict(front_J_m2=v, incremental_front_J_m2=v-3,
                                                     rate_effect_front_J_m2=-v)]) for v in values])
        totals = c["paired_totals"]({"left": draw([1, 10]), "right": draw([9, 1])})
        self.assertEqual(totals["front_J_m2"]["minimum"], 10)
        self.assertEqual(totals["front_J_m2"]["min_point"], "right")
        self.assertEqual(totals["rate_effect_front_J_m2"]["min_point"], "left")
        self.assertEqual(totals["incremental_front_J_m2"]["maximum"], 5)

    def test_zero_delay_matches_branch_model_and_carries_both_stages(self):
        law = dict(melt_s=0., freeze_s=0., source="instant")
        pad = dict(sample, melt=[[302, 0], [302, 4]], freeze=[[301, 0], [301, 4]])
        params = protocol(rest_front_resistance=0, rest_s=8, rest_step_s=.5)
        for layer in (pad, dict(pad, freeze=None)):
            r = c["compare"]([dict(layer, relaxation=law)], 340, [0, 1, 5], .5, params)
            for stage in r["sessions"]:
                for v in stage["contact"]:
                    self.assertEqual(v["rate_effect_front_J_m2"], 0.)
        slow = c["compare"]([dict(pad, relaxation=dict(law, freeze_s=1000))], 340, [0, 1, 5], .5, params)
        first, second = slow["sessions"]
        self.assertGreater(first["after_rest"]["inventory_J_m2"], 3.9)
        self.assertEqual(first["after_rest"]["inventory_J_m2"], second["contact"][0]["inventory_J_m2"])
        self.assertLess(second["contact"][-1]["rate_effect_front_J_m2"], 0.)

    def test_two_insulated_cells(self):
        # Unit heat capacity per area on both sides. Each has half-cell R=1.
        # Backward Euler for dt=1 halves their difference. Rest is insulated.
        out = c["compare"]([sample], 308, [0, 1], 1, protocol())
        self.assertFalse(out["admitted"] or out["grants"])
        for trial, expected in zip(out["sessions"], (2, 1.5), strict=True):
            start, end = trial["contact"]
            self.assertNotIn("front_W_m2", start)
            self.assertAlmostEqual(end["probe_sensible_J_m2"], -expected)
            self.assertAlmostEqual(end["front_J_m2"], expected)
            self.assertAlmostEqual(end["sensible_J_m2"], expected)
            self.assertAlmostEqual(end["probe_face_K"], end["article_face_K"])
            self.assertTrue(end["cell_scale_unresolved"])
            self.assertEqual(end["incremental_front_J_m2"], 0)
            self.assertEqual(trial["after_rest"]["front_J_m2"], 0)

    def test_semi_infinite_contact(self):
        # Plan §16.2 and annex contact.rs. Equal alpha=1e-6 m²/s. Boundaries
        # ten diffusion lengths away. Effusivities 4000 and 1000 in SI.
        cold = dict(sample, k_W_mK=1, rho_kg_m3=1000, thickness_m=.01, cells=200)
        hot = dict(unit, k_W_mK=4, rho_kg_m3=4000, thickness_m=.01, cells=200)
        config = protocol(probe=hot, loaded_k_W_mK={"pad": 1}, cycles=1)
        end = c["history"]([cold], 308, [0, 1], .002, **config)[0]["contact"][-1]
        q = 8*800/sqrt(pi)
        self.assertAlmostEqual(end["front_W_m2"]/q, 1., delta=.002)
        self.assertAlmostEqual(end["front_J_m2"]/(2*q), 1., delta=.002)
        self.assertAlmostEqual(end["article_face_K"], 306.4, places=7)
        self.assertAlmostEqual(end["probe_sensible_J_m2"]+end["front_J_m2"], 0, delta=1e-5)

    def test_resistive_jump_and_supported_probe(self):
        settings = protocol(contact_resistance=2, probe_back_resistance=0, contact_rear_resistance=2)
        trials = c["history"]([sample], 308, [0, 1, 10], 1, **settings)
        for r in trials[0]["contact"][1:]:
            self.assertAlmostEqual(r["probe_face_K"]-r["article_face_K"], 2*r["front_W_m2"])
            self.assertGreater(r["rear_J_m2"], 0)
            self.assertGreater(r["probe_supply_J_m2"], 0)
            self.assertAlmostEqual(r["front_J_m2"]+r["probe_sensible_J_m2"], r["probe_supply_J_m2"])
            self.assertAlmostEqual(r["front_J_m2"]-r["rear_J_m2"], r["sensible_J_m2"])

    def test_probe_back_resistance_in_series(self):
        # Unit capacities, dt=1. The probe drops p kelvin and the article
        # gains a. The reservoir supplies p/(1+R), so a=p+p/(1+R).
        # The two touching half cells give a=(8-p-a)/2.
        for resistance, drop, gain in ((0., 8/7, 16/7), (1., 16/11, 24/11), (None, 2., 2.)):
            with self.subTest(resistance=resistance):
                settings = protocol(probe_back_resistance=resistance, cycles=1)
                end = c["history"]([sample], 308, [0, 1], 1, **settings)[0]["contact"][-1]
                self.assertAlmostEqual(end["probe_sensible_J_m2"], -drop)
                self.assertAlmostEqual(end["front_J_m2"], gain)
                self.assertAlmostEqual(end["probe_supply_J_m2"], gain-drop)

    def test_compression_preserves_mass_and_inventory(self):
        p = dict(sample, melt=[[301, 0], [301, 2]], freeze=[[297, 0], [297, 2]], initial_J_g=0)
        settings = protocol(strain=.6, rest_s=100, rest_front_resistance=0)
        first, second = c["history"]([p], 310, [0, 30], .25, **settings)
        self.assertAlmostEqual(first["contact"][-1]["transition_J_m2"], 2.)
        self.assertAlmostEqual(first["after_rest"]["inventory_J_m2"], 2.)
        self.assertAlmostEqual(first["after_rest"]["article_face_K"], 300.)
        self.assertAlmostEqual(second["contact"][0]["inventory_J_m2"], 2.)
        self.assertAlmostEqual(second["contact"][-1]["transition_J_m2"], 0.)
        eq = dict(p, freeze=None)
        reset = c["history"]([eq], 310, [0, 30], .25, **settings)
        self.assertAlmostEqual(reset[0]["after_rest"]["transition_J_m2"], -2.)
        self.assertAlmostEqual(reset[1]["contact"][-1]["transition_J_m2"], 2.)

    def test_spatial_memory_at_handoff(self):
        layers = [dict(sample, cells=5, melt=[[300, 0], [300, 2]], initial_J_g=0.)]
        old = s["Column"](layers, None)
        s["drive"](old, [[0, 302, 300], [.1, 302, 300]], .01)
        self.assertGreater(old.q[0], old.q[-1])
        new = s["Column"]([dict(layers[0], thickness_m=.0005, rho_kg_m3=2)], None)
        new.carry(old, ["pad"])
        self.assertEqual(list(old.q), list(new.q))
        self.assertEqual(list(old.energy), list(new.energy))
        r = new.report(0., 300, 300)
        for k in ("sensible_J_m2", "transition_J_m2", "front_J_m2", "rear_J_m2"):
            self.assertEqual(r[k], 0)
        for patch in (dict(rho_kg_m3=2), dict(cells=4), dict(melt=[[300, 0], [300, 3]]),
                      dict(cp_J_kgK=1001), dict(initial_K=299)):
            bad = s["Column"]([dict(layers[0], **patch)], None)
            with self.assertRaisesRegex(ValueError, "stage changed"):
                bad.carry(old, ["pad"])

    def test_independent_layer_strains_conserve_each_cell_on_release(self):
        layers = [dict(sample, cells=4, melt=[[300, 0], [300, 2]], initial_J_g=0.),
                  dict(sample, name="back", cells=3, resistance_before=.2)]
        k = {"back": .003, "pad": .001}
        loaded = c["assembly"](layers, unit, 310, {"back": .25, "pad": .5}, k, .3)
        self.assertEqual(loaded[0]["thickness_m"], unit["thickness_m"])
        self.assertEqual([p["resistance_before"] for p in loaded[1:]], [.3, .2])
        self.assertEqual([p["thickness_m"] for p in loaded[1:]], [.0005, .00075])
        self.assertEqual([p["rho_kg_m3"] for p in loaded[1:]], [2., 4/3])
        self.assertEqual([p["k_W_mK"] for p in loaded[1:]], [.001, .003])
        active, released = s["Column"](loaded, None), s["Column"](layers, None)
        s["drive"](active, [[0, 310, 300], [.25, 310, 300]], .01)
        self.assertGreater(active.q[1], active.q[-1])
        released.carry(active, ["pad", "back"])
        for field in ("mass", "q", "energy", "t"):
            np.testing.assert_array_equal(getattr(active, field)[1:], getattr(released, field))
        self.assertEqual(c["assembly"](layers, unit, 310, .25, k, 0),
                         c["assembly"](layers, unit, 310, dict.fromkeys(k, .25), k, 0))
        for strain in ({}, {"pad": .1}, dict.fromkeys([*k, "probe"], .1),
                       *({"pad": .2, "back": v} for v in (1, -.1, True, float("nan"), "0.1"))):
            with self.subTest(strain=strain), self.assertRaisesRegex(ValueError, "strain"):
                c["assembly"](layers, unit, 310, strain, k, 0)
        for invalid in ({"pad": True, "back": 1}, list(k), dict(k, back=0)):
            with self.assertRaisesRegex(ValueError, "conductivity"):
                c["assembly"](layers, unit, 310, 0, invalid, 0)

    def test_invalid_geometry_and_schedule(self):
        for bad in (dict(strain=1.), dict(strain=-.1), dict(loaded_k_W_mK={"wrong": 1}),
                    dict(pressure_Pa=0), dict(cell_size_m=0), dict(contact_resistance=-1),
                    dict(cycles=0), dict(cycles=21), dict(rest_s=1e6), dict(source="")):
            with self.assertRaises(ValueError):
                c["history"]([sample], 310, [0, 1], 1, **protocol(**bad))
        with self.assertRaisesRegex(ValueError, "contact"):
            c["compare"]([dict(sample, resistance_before=2)], 310, [0, 1], 1, protocol())

    def test_rejected_transfer_leaves_entire_destination_untouched(self):
        layers = [sample, dict(sample, name="other")]
        old = s["Column"](layers, None)
        s["drive"](old, [[0, 310, 300], [1, 310, 300]], 1)
        dest = s["Column"]([sample, dict(layers[1], cp_J_kgK=999)], None)
        for names in (["pad", "other"], ["pad", "pad"]):
            with self.assertRaises(ValueError):
                dest.carry(old, names)
            np.testing.assert_array_equal(dest.t, dest.initial)
            np.testing.assert_array_equal(dest.energy, [0., 0.])
        dest.carry(old, ["pad"])
        self.assertAlmostEqual(dest.t[0], old.t[0])
        self.assertAlmostEqual(dest.t[1], 300.)

    def test_full_chart_has_no_negative_remaining_capacity(self):
        for n in (6, 15, 20):
            layer = dict(sample, cells=n, melt=[[280, 0], [280, .1]])
            trial = c["history"]([layer], 300, [0, 1], 1, **protocol(cycles=1))[0]
            for row in [*trial["contact"], trial["after_rest"]]:
                self.assertEqual(row["remaining_chart_J_m2"], 0.)
        with self.assertRaises(ValueError):
            c["history"]([dict(sample, resistance_before=False)], 300, [0, 1], 1, **protocol())


class SensorTests(unittest.TestCase):
    def test_resistance_limits_are_continuous(self):
        # Equal effusivities give e=1. Check both ends of the same solution.
        ideal = sensor["response"]([1.], 2, 2, 0., 0.)
        with np.errstate(over="raise", divide="raise", invalid="raise"):
            almost = sensor["response"]([1.], 2, 2, 1e-317, 0.)
        for a, b in zip(ideal, almost, strict=True):
            self.assertAlmostEqual(a[0], b[0])
        # As R increases, the interface approaches a constant flux of 1/R.
        for resistance in (1e9, 1e15, 1e18):
            drop, flux, energy = sensor["response"]([1.], 2, 2, resistance, 0.)
            self.assertAlmostEqual(drop[0]*resistance, 1/sqrt(pi), places=8)
            self.assertAlmostEqual(flux[0]*resistance, 1., places=8)
            self.assertAlmostEqual(energy[0]*resistance, 1., places=8)

    def test_input_numbers_and_scaled_outputs(self):
        for times, t in (([True, 2.], 300), (["1"], 300), ([1], True)):
            with self.assertRaises(ValueError):
                sensor["predict"](times, t, 310, 1000, 300, 0., 0.)
        with self.assertRaises((ValueError, ArithmeticError)):
            sensor["predict"]([1.], 1e308, 310, 1000, 300, 0., 0.)

    def test_replay_requires_paired_traces_before_arithmetic(self):
        trace = np.full(1000, 301.)
        methods = dict.fromkeys(("primary", "metal", "rough", "ideal", "unchanged", "nominal"), trace.tolist())
        score = replay["metrics"]({"t": methods}, {"t": trace}, ["t"])
        self.assertEqual(score["primary"]["mae"], 0.)
        for predicted, actual in (([301.], trace), (trace, np.array([301.])), (trace, 301.)):
            with self.assertRaisesRegex(ValueError, "unpaired"):
                replay["metrics"]({"t": dict(methods, primary=predicted)}, {"t": actual}, ["t"])
        with self.assertRaises(ValueError):
            replay["metrics"]({"t": methods}, {"t": trace}, ["t", "t"])
        with self.assertRaises(ValueError):
            replay["metrics"]({"t": methods}, {"t": ["301"]*1000}, ["t"])

    def test_replay_keeps_numerical_drift_distinct_from_a_frozen_pass(self):
        materials = ["M"]*60+["W"]*90+["CW"]*90
        trials = {i: dict(material=m) for i, m in enumerate(materials)}
        observed = dict.fromkeys(trials, np.full(1000, 300.))
        others = dict.fromkeys(("metal", "ideal", "rough", "unchanged", "nominal"), np.full(1000, 300.4))
        pred = {i: dict(others, primary=np.full(1000, 300.2 if m != "CW" else 300.35))
                for i, m in enumerate(materials)}
        score = replay["score_conditions"]
        result = score(pred, observed, trials, True)
        self.assertEqual([result[k]["passes"] for k in ("M", "W", "CW", "all")],
                         [True, True, False, None])
        drift = score(pred, observed, trials, False)
        self.assertTrue(all(row["passes"] is None for row in drift.values()))
        self.assertEqual(drift["all"]["primary"], result["all"]["primary"])
        trials[0]["material"] = "W"
        with self.assertRaisesRegex(ValueError, "counts"):
            score(pred, observed, trials, True)

    def test_ideal_boundary_and_heat(self):
        times = [.1, 1., 10.]
        result = sensor["predict"](times, 305, 300, 1000, 4000, 0, 0)
        self.assertEqual(result["sensor_K"], [301.]*3)
        for i, t in enumerate(times):
            expected = 4000/sqrt(pi*t)
            self.assertAlmostEqual(result["flux_W_m2"][i], expected)
            self.assertAlmostEqual(result["transferred_J_m2"][i], 2*t*expected)
        opposite = sensor["predict"](times, 300, 305, 4000, 1000, 0, 0)
        self.assertEqual(opposite["sensor_K"], result["sensor_K"])
        self.assertEqual(opposite["flux_W_m2"], [-q for q in result["flux_W_m2"]])

    def test_buried_probe_against_finite_column(self):
        # alpha = 1e-6. Probe center is buried 0.8 mm from contact.
        def piece(name, depth, cells, e, t):
            return dict(name=name, thickness_m=depth, cells=cells, initial_K=t,
                        k_W_mK=e*.001, cp_J_kgK=1000, rho_kg_m3=e)

        layers = [piece("back", .012, 240, 1000, 306), piece("probe", .0016, 32, 1000, 306),
                  dict(piece("target", .012, 240, 400, 300), resistance_before=.001)]
        column = s["Column"](layers, None, front_insulated=True)
        times = [.25, .5, 1.]
        rows = s["drive"](column, [[t, 306, 300] for t in [0, *times]], .001)["history"]
        expected = sensor["predict"](times, 306, 300, 1000, 400, .001, .4)
        for i, r in enumerate(rows[1:]):
            probe = r["layers"]["probe"]
            self.assertAlmostEqual(probe["center_K"], expected["sensor_K"][i], delta=.002)
            self.assertAlmostEqual(probe["rear_J_m2"]/expected["transferred_J_m2"][i], 1., delta=.003)
            self.assertAlmostEqual(probe["rear_W_m2"]/expected["flux_W_m2"][i], 1., delta=.003)

    def test_finite_flux_at_short_time(self):
        f, q, energy = sensor["response"]([1e-14, 1e-10], 1000, 500, .1, .5)
        self.assertEqual(f[0], 0.)
        self.assertAlmostEqual(q[0], 10., places=6)
        self.assertAlmostEqual(energy[0]/1e-14, 10., places=6)

    def test_fit_transfers_across_effusivities(self):
        t = [.01, .1, .2, .5, 1, 2, 3, 4, 5]
        def trace(e):
            return sensor["predict"](t, 310, 292, 800, e, .002, .3)["sensor_K"]
        rows = [dict(source=str(e), target_effusivity=e, probe_K=310, target_K=292, observed_K=trace(e))
                for e in (500, 5000)]
        fit = sensor["fit"](t, 800, rows)
        self.assertAlmostEqual(fit["resistance"], .002)
        self.assertAlmostEqual(fit["beta"], .3)
        self.assertFalse(fit["at_bound"])
        # Temperatures from an unsigned data logger still have signed differences.
        unsigned = [dict(row, probe_K=np.uint16(310), target_K=np.uint16(292)) for row in rows]
        with np.errstate(over="raise"):
            self.assertEqual(sensor["fit"](t, 800, unsigned), fit)
        for bad in ([], rows*2, [dict(rows[0], observed_K=[0.]*9)], [dict(rows[1], target_K=310)],
                    [*rows, dict(rows[0], source=rows[0]["source"]+" ")]):
            with self.assertRaises(ValueError):
                sensor["fit"](t, 800, bad)

    def test_invalid_thermal_properties(self):
        for args in (([0], 1, 1, 0, 0), ([1, 1], 1, 1, 0, 0), ([1], 0, 1, 0, 0),
                     ([1], 1, 1, -1, 0), ([1], 1, 1, 0, float("nan"))):
            with self.assertRaises(ValueError):
                sensor["response"](*args)


if __name__ == "__main__":
    unittest.main(verbosity=2)
