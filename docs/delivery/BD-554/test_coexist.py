"""Independent thermodynamic, partition and joint sample checks with synthetic inputs."""
from copy import deepcopy
from math import fsum, log
from pathlib import Path
from random import Random
import runpy
import unittest

c = runpy.run_path(str(Path(__file__).with_name("coexist.py")))
m, lib = c["melt"], c["mix"]
Mixture, Solid, R = lib["Mixture"], m["Solid"], c["R"]
a, b = Solid(100, 330, 20000, 23), Solid(140, 345, 32000, -12)


def inputs(modified=False):
    return dict(model="dortmund" if modified else "original", counts=[{"u": 2}, {"u": 1, "v": 1}],
                subgroups={"u": ["A", 1.1, .9], "v": ["B", .7, 1.5]},
                interaction_K={"A": {"B": [340, -.1, .001] if modified else 340},
                               "B": {"A": [-110, .5, -.002] if modified else -110}})


class MixingTests(unittest.TestCase):
    def test_excess_derivatives_and_pure_limits(self):
        for modified in (False, True):
            model = Mixture(**inputs(modified))
            for t in (280, 315, 349):
                for x in ([0., 1.], [1., 0.]):
                    for y in model.at(t)(x):
                        self.assertAlmostEqual(y, 0.)
                dt = .001
                for x in ([.03, .97], [.62, .38], [.99, .01]):
                    g, h, cp = model.at(t)(x)
                    plus, minus = [model.at(t+s)(x) for s in (dt, -dt)]
                    self.assertAlmostEqual(g - t*(plus[0]-minus[0])/(2*dt), h, delta=1e-5)
                    self.assertAlmostEqual((plus[1]-minus[1])/(2*dt), cp, delta=1e-7)

    def test_independent_activity_sum_and_permutation(self):
        p = inputs()
        original = lib["_common"]["Groups"](p["counts"], p["subgroups"], p["interaction_K"])
        x = [.22, .78]
        g = Mixture(**p).at(308)(x)[0]
        self.assertAlmostEqual(g, R*308*c["dot"](x, original.log_gamma(x, 308)))
        for mod in (False, True):
            p = inputs(mod)
            forward = Mixture(**p).at(308)(x)
            p["counts"].reverse()
            reverse = Mixture(**p).at(308)(x[::-1])
            for y, z in zip(forward, reverse):
                self.assertAlmostEqual(y, z)

    def test_no_imputed_interactions_or_invalid_compositions(self):
        p = inputs()
        for x in ([0., 0.], [1., -.2], [1.], [float("nan"), 1.]):
            with self.assertRaises(ValueError):
                Mixture(**p).at(300)(x)
        with self.assertRaises(ValueError):
            Mixture(**dict(p, model="dortmund"))
        p["interaction_K"]["B"] = {}
        with self.assertRaises(KeyError):
            Mixture(**p)

    def test_binary_split_and_homogeneous_control(self):
        activity = dict(counts=[{"a": 1}, {"b": 1}], subgroups={"a": ["a", 1, 2], "b": ["b", 1, 2]},
                        interaction_K={"a": {"b": 600}, "b": {"a": 600}})
        x = [.35, .65]
        result = c["liquid_split"](x, 300, activity)
        self.assertFalse(result["admitted"])
        low, high = result["phases"]
        self.assertAlmostEqual(low["x"][0], high["x"][1], places=5)
        self.assertLess(low["x"][0], .1)
        self.assertAlmostEqual(sum(p["mole_share"]*p["x"][0] for p in (low, high)), x[0])
        # The common tangent for a symmetric liquid should be horizontal.
        model = Mixture(**activity).at(300)

        def free(u):
            y = [u, 1-u]
            return model(y)[0] + R*300*fsum(v*log(v) for v in y)

        mid = low["x"][0]
        self.assertLess(free(mid), free(x[0]))
        self.assertAlmostEqual((free(mid+1e-6)-free(mid-1e-6))/2e-6, 0., delta=.1)
        activity["interaction_K"] = {"a": {"b": 0}, "b": {"a": 0}}
        one, = c["liquid_split"](x, 300, activity)["phases"]
        self.assertAlmostEqual(one["x"][0], x[0])


class PartitionTests(unittest.TestCase):
    def test_partial_melt_against_independent_ideal_solver(self):
        rng = Random(55402)
        for i in range(48):
            grams = [rng.uniform(5, 200), rng.uniform(5, 200)]
            t = rng.uniform(290, 355)
            energy, mass = m["equilibrium"]([a, b], grams, t)
            result = c["partition"]([a, b], grams, t)
            self.assertAlmostEqual(energy/sum(grams), result["excess_J_g"], delta=.02, msg=i)
            self.assertAlmostEqual(mass/sum(grams), result["liquid_mass_fraction"], delta=.0002, msg=i)

    def test_ternary_conservation_and_ideal_energy(self):
        solids = [a, b, Solid(185, 337, 39000)]
        grams = [23, 12, 82]
        state = c["partition"](solids, grams, 320)
        expected = m["equilibrium"](solids, grams, 320)[0]/sum(grams)
        self.assertAlmostEqual(expected, state["excess_J_g"], delta=.02)
        n = [v/s.g_mol for v, s in zip(grams, solids)]
        for j, amount in enumerate(n):
            got = fsum(p["mole_share"]*p["x"][j] for p in state["phases"])
            self.assertAlmostEqual(got, amount/sum(n))

    def test_dilute_solute_with_two_residual_crystals(self):
        # With one move per scale the 31-step mesh stalls at the wrong
        # liquid composition. Only species 2 dissolves completely.
        solids = [Solid(100, 1/(1/300 + R*log(s)/30000), 30000) for s in (.8721, .3, .04864)]
        result = c["partition"](solids, [93, 1, 6], 300)
        fraction = .01 / (1 - .8721 - .04864)
        self.assertAlmostEqual(result["liquid_mass_fraction"], fraction, delta=.00001)
        self.assertAlmostEqual(result["excess_J_g"], fraction*300, delta=.003)

    def test_ambiguous_endpoints_and_limits(self):
        with self.assertRaisesRegex(ValueError, "ambiguous"):
            c["partition"]([a], [5], 330)
        pure = Solid(100, 330, 20000)
        t = 1 / (1 / 330 + R * log(2) / 20000)
        with self.assertRaisesRegex(ValueError, "ambiguous"):
            c["partition"]([pure, pure], [1, 1], t)
        with self.assertRaises(ValueError):
            c["partition"]([a]*4, [1]*4, t)
        self.assertAlmostEqual(c["partition"]([a], [5], 350)["excess_J_g"], 204.6)

    def test_liquid_energy_and_nonideal_partition(self):
        model = Mixture(**inputs(True))
        state = c["partition"]([a, b], [50, 70], 380, model)
        expected = .5*(a.at(380)[1]+b.at(380)[1]) + model.at(380)([.5, .5])[1]
        self.assertAlmostEqual(state["excess_J_g"]*120, expected)
        self.assertAlmostEqual(state["liquid_mass_fraction"], 1.)
        ideal = c["partition"]([a, b], [50, 70], 321)
        actual = c["partition"]([a, b], [50, 70], 321, model)
        self.assertGreater(abs(actual["liquid_mass_fraction"]-ideal["liquid_mass_fraction"]), .001)


def fixture():
    def slot(name):
        return dict(name=name, ingredient=dict(id=name, kind="molecule"), volatile=False,
                    commanded_amount=dict(value="10", unit="g", mode="exact_command"),
                    package=None, stage=None, capsule_core_fraction=None)
    recipe = dict(schema="fchem.recipe.report.v1", ok=True, admitted=False, entry_basis=dict(kind="mass_g"),
                  route=None, formulation_id="id", input=dict(document_blake3="c"*64), slots=list(map(slot, "ab")),
                  bases=dict(feed=dict(amount_unit="g", total="20", fractions=dict(a="1/2", b="1/2"))))

    def interval(lo, hi, unit="g"):
        return dict(lo=str(lo), hi=str(hi), unit=unit)

    def row(i):
        point = dict(conditional=True, admitted=False, scale="1", offset_g="0", source=f"row-{i}",
                     corrected_total_g="20", slots=[dict(slot=k, indicated_g=str(g), corrected_g=str(g),
                     fraction=f"{g}/20") for k, g in zip("ab", (10+i, 10-i))])
        return dict(schema="fchem.weighed-feed.v1", formulation_id="id", recipe_blake3="c"*64,
                    source="synthetic", origin="illustrative", weighing_record_blake3="d"*64,
                    basis="dispensed-feed", ok=True, admitted=False, balance_point=point,
                    support="one shared scale and offset; box of net indications",
                    calibration=dict(source="test", scale=interval(1, 1, "1"), offset=interval(0, 0)),
                    slots=[dict(slot=k, programmed_g="10", indicated=interval(8, 12)) for k in "ab"],
                    corrected_total=interval(16, 24))
    return recipe, dict(source="synthetic pairs", origin="illustrative", weighing_record_blake3="d"*64,
                        reports=[row(-2), row(2)])


def regular_spec(ws, wl=0):
    return dict(model="regular", source="synthetic",
                pairs=[dict(ingredients=["a", "b"], solid_J_mol=ws, liquid_J_mol=wl)])


class RegularTests(unittest.TestCase):
    def test_diagram_composition_order_endpoints_and_missing_crossings(self):
        cards = dict(a=vars(a), b=vars(b))
        activity = regular_spec(8000)
        def sweep(x, low=280, high=370):
            report = c["diagram"](cards, activity, low, high, x)
            self.assertFalse(report["admitted"] or report["grants"])
            return report["curves"][0]["points"]
        first, point, last = sweep([1, .31, 0])
        self.assertEqual(first["solidus_K"], a.tm_K)
        self.assertEqual(last["liquidus_K"], b.tm_K)
        self.assertEqual(first["onset_jump_J_g"], a.fusion_J_mol/a.g_mol)
        self.assertGreater(point["onset_jump_J_g"], 0.)
        self.assertLess(point["solidus_K"], point["liquidus_K"])
        middle = (point["solidus_K"]+point["liquidus_K"])/2
        partial, = sweep([.31], low=middle)
        self.assertIsNone(partial["solidus_K"])
        self.assertIsNone(partial["onset_jump_J_g"])
        self.assertAlmostEqual(partial["liquidus_K"], point["liquidus_K"])
        activity["pairs"][0]["ingredients"].reverse()
        reverse, = sweep([.69])
        for key in ("solidus_K", "liquidus_K", "onset_jump_J_g"):
            self.assertAlmostEqual(point[key], reverse[key])
        for x in ([], [.5]*4097, [-.1], [True], [float("nan")], [1.1]):
            with self.assertRaises(ValueError):
                sweep(x)

    def test_ideal_solid_liquid_partition_and_orientation(self):
        # For ideal mixing in both phases, x_i(liquid) / x_i(solid) = x_i(saturation).
        model = c["Regular"](0, 0)
        t = 337.
        ka, kb = a.at(t)[0], b.at(t)[0]
        solid_a = (1-kb)/(ka-kb)
        liquid_a = ka*solid_a
        z = .4*solid_a + .6*liquid_a
        grams = [z*a.g_mol, (1-z)*b.g_mol]
        state = c["partition"]([a, b], grams, t, model)
        solid, liquid = state["phases"]
        self.assertEqual((solid["kind"], liquid["kind"]), ("crystal", "liquid"))
        self.assertAlmostEqual(solid["x"][0], solid_a)
        self.assertAlmostEqual(liquid["x"][0], liquid_a)
        self.assertAlmostEqual(liquid["mole_share"], .6)
        self.assertAlmostEqual(state["liquid_mass_fraction"],
                               .6*(liquid_a*a.g_mol + (1-liquid_a)*b.g_mol)/sum(grams))
        reverse = c["partition"]([b, a], grams[::-1], t, model)
        for key in ("excess_J_g", "gibbs_J_mol", "liquid_mass_fraction"):
            self.assertAlmostEqual(state[key], reverse[key])
        feed = model.bind([a, b], grams)
        bounds = feed.transitions(310, 370)
        self.assertLess(bounds["solidus_K"], t)
        self.assertGreater(bounds["liquidus_K"], t)
        for key, power in (("solidus_K", 1), ("liquidus_K", -1)):
            u = bounds[key]
            self.assertAlmostEqual(z*a.at(u)[0]**power + (1-z)*b.at(u)[0]**power, 1.)

    def test_miscibility_gap_and_invariant_limits(self):
        feed = c["Regular"](8000, 0).bind([a, b], [100, 140])
        left, right = feed.at(280).report()["phases"]
        self.assertEqual([left["kind"], right["kind"]], ["crystal", "crystal"])
        x = left["x"][0]
        self.assertLess(x, .1)
        self.assertAlmostEqual(x, right["x"][1])
        self.assertAlmostEqual(R*280*log(x/(1-x)) + 8000*(1-2*x), 0.)
        onset = feed.transitions(280, 370)["solidus_K"]
        state = feed.at(onset)
        with self.assertRaisesRegex(ValueError, "ambiguous"):
            state.report()
        low, high = (state.report(side) for side in ("lower", "upper"))
        self.assertAlmostEqual(low["gibbs_J_mol"], high["gibbs_J_mol"])
        self.assertEqual(low["liquid_mass_fraction"], 0.)
        self.assertTrue(.1 < high["liquid_mass_fraction"] < .9)
        for sign, expected in ((-1, low), (1, high)):
            actual = feed.at(onset+sign*1e-5).report()
            self.assertAlmostEqual(actual["excess_J_g"], expected["excess_J_g"], delta=.001)

    def test_stability_and_energy_against_independent_grid(self):
        # Direct convex hull, with no use of the analytic solver's support lines.
        import numpy as np
        rng = Random(55403)
        x = np.linspace(0., 1., 1025)
        p = x*(1-x)
        ideal = np.zeros_like(x)
        ideal[1:-1] = x[1:-1]*np.log(x[1:-1]) + (1-x[1:-1])*np.log1p(-x[1:-1])
        for i in range(48):
            z = rng.randrange(1, 1024)/1024
            t = rng.uniform(285, 360)
            ws, wl = rng.uniform(-3000, 14500), rng.uniform(-3500, 3500)
            feed = c["Regular"](ws, wl).bind([a, b], [a.g_mol*z, b.g_mol*(1-z)])
            state = feed.at(t).report()
            g = R*t*ideal + np.minimum(ws*p, wl*p - R*t*(x*a.fusion(t)[0]+(1-x)*b.fusion(t)[0]))
            weights, _ = c["binary_minimum"](z, g, x)
            difference = weights@g - state["gibbs_J_mol"]
            self.assertTrue(-1e-7 <= difference < .2, (i, difference))
            # Independent caloric check, H = G - T dG/dT at fixed feed.
            step = .0001
            future, past = (feed.at(t+s).report()["gibbs_J_mol"] for s in (step, -step))
            h = state["gibbs_J_mol"] - t*(future-past)/(2*step)
            self.assertAlmostEqual(state["excess_J_g"]*feed.mass, h, delta=.001, msg=i)

    def test_symmetric_limit_and_critical_point(self):
        p = Solid(100, 330, 20000)
        # Distinct but nearly equal melting points can fool a free-energy-only tie check.
        close = Solid(100, 330.0001, 20000)
        with self.assertRaisesRegex(ValueError, "narrow"):
            c["Regular"](0, 0).bind([p, close], [1, 1]).transitions(280, 370)
        for ws in (0, 2000, 2*R*300):
            feed = c["Regular"](ws, 0).bind([p, p], [1, 1])
            expected = 330*(1-ws/80000)
            for t in feed.transitions(290, 360).values():
                self.assertAlmostEqual(t, expected)
            self.assertEqual(len(feed.at(300).report()["phases"]), 1)
            self.assertAlmostEqual(feed.at(300).report()["excess_J_g"], ws/400)
            self.assertAlmostEqual(feed.at(360).report()["excess_J_g"], 200)
        # With strongly repelling solid components, recover separate crystals.
        near_pure = c["Regular"](100000, 0).bind([p, p], [1, 2])
        t = 1/(1/330 + R*log(2)/20000) + 1
        result = near_pure.at(t).report()
        energy, mass = m["equilibrium"]([p, p], [1, 2], t)
        self.assertAlmostEqual(result["liquid_mass_fraction"], mass/3)
        self.assertAlmostEqual(result["excess_J_g"], energy/3)

    def test_recipe_samples_and_invalid_pairs(self):
        recipe, sample = fixture()
        cards = dict(a=vars(a), b=vars(b))
        spec = regular_spec(8000, -1200)
        out = c["simulate"](recipe, cards, 280, 360, spec, sample)
        self.assertFalse(out["admitted"] or out["grants"])
        self.assertEqual(out["interactions"], spec)
        self.assertEqual(out["solid_model"], "regular")
        self.assertEqual(out["formulation_id"], recipe["formulation_id"])
        rows = list(out["sample"]["draws"].values())
        finish = [r["transitions_in_window"][0]["liquidus_K"] for r in rows]
        self.assertGreater(abs(finish[1]-finish[0]), 1.)
        for row in rows:
            self.assertAlmostEqual(row["window_J_g"], row["hot"]["excess_J_g"]-row["cold"]["excess_J_g"])
        pair, = spec["pairs"]
        for bad in (dict(spec, source=""), dict(spec, pairs=[pair, dict(pair, ingredients=["b","a"])]),
                    *(dict(spec, pairs=[dict(pair, **change)]) for change in (
                        dict(ingredients=["a","c"]), dict(solid_J_mol=True), dict(liquid_J_mol=float("nan")),
                        dict(liquid_J_mol=8000), dict(solid_J_mol=50000)))):
            with self.assertRaises(ValueError):
                c["simulate"](recipe, cards, 280, 360, bad)


class ReceiptTests(unittest.TestCase):
    def test_joint_rows_keep_both_endpoints_and_id(self):
        recipe, receipt = fixture()
        cards = dict(a=vars(a), b=vars(b))
        result = c["simulate"](recipe, cards, 300, 320, sample=receipt)
        self.assertEqual(result["formulation_id"], recipe["formulation_id"])
        self.assertFalse(result["admitted"])
        self.assertEqual(result["grants"], [])
        self.assertNotIn("sample", c["simulate"](recipe, cards, 300, 320))
        for row in receipt["reports"]:
            got = result["sample"]["draws"][row["balance_point"]["source"]]
            expected = m["simulate"](recipe, cards, 300, 320, row)["selected"]
            self.assertAlmostEqual(got["window_J_g"], expected["window_J_g"], delta=.02)

    def test_incomplete_or_mixed_samples_refuse(self):
        recipe, receipt = fixture()
        for edit in (lambda r: r.update(source=""), lambda r: r.update(reports=[]),
                     lambda r: r["reports"][0].update(recipe_blake3="a"*64),
                     lambda r: r["reports"][0].update(weighing_record_blake3="0"*64),
                     lambda r: r["reports"][0]["calibration"].update(source="other"),
                     lambda r: r["reports"][0]["balance_point"].update(admitted=True),
                     lambda r: r["reports"][0]["balance_point"].update(source="modeled-window-extreme"),
                     lambda r: r["reports"][0]["balance_point"].update(source="row-2"),
                     lambda r: r["reports"][0]["balance_point"]["slots"].pop(),
                     lambda r: r["reports"][0]["balance_point"]["slots"][0].update(corrected_g="12")):
            bad = deepcopy(receipt)
            edit(bad)
            with self.assertRaises(ValueError):
                c["simulate"](recipe, dict(a=vars(a), b=vars(b)), 300, 320, sample=bad)


class SearchTests(unittest.TestCase):
    def setUp(self):
        self.search = runpy.run_path(str(Path(__file__).with_name("screen.py")))["screen"]
        self.spec = dict(components=["a", "b"], parts=20, bounds=[[2, 18]], tolerance_parts=1,
                         window_K=[303, 320], shifts_K=[-1, 0, 1],
                         scenarios=[dict(a=vars(a), b=vars(b)),
                                    dict(a=vars(Solid(100, 331, 21500)), b=vars(b))])

    def test_search_against_direct_enumeration(self):
        result = self.search(**self.spec)
        self.assertFalse(result["admitted"])
        self.assertEqual(result["candidates"], 17)
        expected = {}
        for j in range(2, 19):
            scores = []
            for row in self.spec["scenarios"]:
                solids = [Solid(**row[k]) for k in ("a", "b")]
                for delta in (-1, 0, 1):
                    for v in (j-1, j, j+1):
                        low, high = (m["equilibrium"](solids, [20-v, v], t+delta)[0] for t in (303, 320))
                        scores.append((high-low)/20)
            expected[j] = min(scores)
        self.assertEqual(result["minimum_sampled_J_g"], max(expected.values()))
        self.assertEqual(result["command_parts"][1], max(expected, key=expected.get))
        self.assertEqual(sum(result["limiting_parts"]), 20)

    def test_invalid_scenarios_and_grid_refuse(self):
        for change in (dict(bounds=[[1, 14]]), dict(bounds=[[4, 19]]), dict(components=["a", "a"]),
                       dict(scenarios=[]), dict(shifts_K=[1]), dict(shifts_K=[-400, 0]),
                       dict(parts=200000, bounds=[[2, 100000]])):
            with self.assertRaises(ValueError):
                self.search(**dict(self.spec, **change))


if __name__ == "__main__":
    unittest.main(verbosity=2)
