"""Check the pinned published inputs and the paired foam simulations."""
import json
import runpy
import unittest
from copy import deepcopy
from math import pi, sqrt
from pathlib import Path

HERE = Path(__file__).parent
foam = runpy.run_path(str(HERE/"foam_contact.py"))


def short_case():
    case = foam["cycles"]["read"](HERE/"foam_contact.json")
    case.update(times_s=[0, 2, 20], cells=8)
    case["protocol"].update(rest_s=20, cycles=2)
    return case


def pu_case(pressure=50000):
    case = foam["cycles"]["read"](HERE/"foam_pu.json")
    case.update(cells=8, times_s=[0, 50, 150], step_s=2)
    case["protocol"].update(pressure_Pa=pressure, cycles=2, rest_s=20)
    return case, foam["cycles"]["read"](HERE/"foam_compression.json")


class PublishedFoam(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report = foam["inventory"]()

    def simulate(self, name, **params):
        return foam["simulate"](self.report, name, **params)

    def test_pure_compression_endpoints_and_initial_slope(self):
        for pressure in (1., 50000., 55000.):
            test, options = pu_case(pressure)
            for curve in ("secant", "rational"):
                out = self.simulate("PUF-PCM5.0", **test, compression=dict(options, curve=curve))
                self.assertFalse(out["admitted"] or out["grants"])
                self.assertEqual(out["colour"], "Estimated")
                for key, name, stress, modulus, load in (
                        ("filled", "PUF-PCM5.0", 167000, 2079000, "load"),
                        ("plain", "PUF", 55000, 643000, "foil_load")):
                    grade = out["compression"][key]
                    self.assertEqual(grade["specimen"], name)
                    rows = out["evidence"]["inputs"][name]
                    props = {p["property"] for p in rows}
                    self.assertIn("compressive_stress_10pct", props)
                    self.assertEqual("compressive_young_modulus" in props, curve == "rational")
                    e = out[load]["strain"]["article"]
                    self.assertEqual(e, grade["strain"])
                    self.assertAlmostEqual(out[load]["loaded_thickness_m"], .01*(1-e))
                    if curve == "rational":
                        self.assertAlmostEqual(modulus*e/(1+(modulus/stress-10)*e), pressure)
                        if pressure == 1.:
                            self.assertAlmostEqual(pressure/e/modulus, 1., delta=1e-5)
                    else:
                        self.assertAlmostEqual(e*10*stress, pressure)
                    if pressure == stress:
                        self.assertEqual(e, .1)

    def test_direct_foil_and_recovery_use_their_own_loads(self):
        test, opts = pu_case()
        opts.update(curve="secant", transport="fixed_diffusivity")
        before = deepcopy((test, opts))
        out = self.simulate("PUF-PCM5.0", **test, compression=opts)
        relaxed = self.simulate("PUF-PCM5.0", **test)
        self.assertNotIn("compression", relaxed)
        self.assertNotEqual(out["sessions"][0]["contact"][-1]["front_J_m2"],
                            relaxed["sessions"][0]["contact"][-1]["front_J_m2"])
        for layer, field, e, k in ((out["layers"][0], "front_J_m2", 5/167, .037),
                                   (out["foil_layer"], "foil_front_J_m2", 5/55, .035)):
            protocol = dict(test["protocol"], strain=e, loaded_k_W_mK={"article": k/(1-e)})
            direct = foam["cycles"]["history"]([layer], 303.15, test["times_s"], 2, **protocol)
            for actual, expected in zip(out["sessions"], direct, strict=True):
                self.assertAlmostEqual(actual["contact"][-1][field], expected["contact"][-1]["front_J_m2"])
        search = foam["recovery"](self.report, "PUF-PCM5.0", test, [20, 40], compression=opts)
        for key in ("compression", "load", "foil_load"):
            self.assertEqual(search[key], out[key])
        contacts = search["schedules"][0]["histories"][0]["contacts"]
        for v, session in zip(contacts, out["sessions"], strict=True):
            self.assertEqual(v, {k: session["contact"][-1][k] for k in v})
        self.assertEqual((test, opts), before)

    def test_compressed_mixture_uses_local_volumes_and_keeps_mass(self):
        test, opts = pu_case()
        design = {"source": "test", "parts": 4, "uniform": 2, "interface_m2K_W": [0],
                  "profiles": {"grade": [3, 1], "front": [4, 0]}}
        for sharing in ("equal_stress", "equal_strain"):
            for transport in ("fixed_k", "fixed_diffusivity"):
                law = dict(opts, sharing=sharing, curve="secant", transport=transport)
                out = foam["layouts"](self.report, "PUF-PCM5.0", test, design, compression=law)
                self.assertAlmostEqual(out["inventory"]["mass_kg_m2"], .005*(91.9+43.8))
                self.assertAlmostEqual(out["inventory"]["latent_J_m2"], .005*91.9*5242)
                front = out["designs"]["front"]["cases"]
                self.assertEqual(front[0]["contacts"], front[1]["contacts"])
                for i, ref in enumerate(out["uniform"]):
                    for case, profile in ((ref, [.5]), (front[i], [1., 0.]),
                                          (out["designs"]["grade"]["cases"][i], [.75, .25])):
                        depth = 0.
                        for j, a in enumerate(profile):
                            b = 1-a
                            ea, eb = 5/167, 5/55
                            if sharing == "equal_strain":
                                ea = eb = 5/(167*a+55*b)
                            d = a*(1-ea)+b*(1-eb)
                            depth += .01*d/len(profile)
                            ka, kb = .037, .035
                            if transport == "fixed_diffusivity":
                                ka, kb = ka/(1-ea), kb/(1-eb)
                            x = a*(1-ea)/d
                            k = x*ka+(1-x)*kb if ref["mixing"] == "parallel" else 1/(x/ka+(1-x)/kb)
                            region = f"region-{j}"
                            self.assertAlmostEqual(case["load"]["strain"][region], 1-d)
                            self.assertAlmostEqual(case["load"]["loaded_k_W_mK"][region], k)
                        self.assertAlmostEqual(case["load"]["loaded_thickness_m"], depth)
                        for row in case["contacts"]:
                            self.assertAlmostEqual(row["front_J_m2"], row["sensible_J_m2"]+row["transition_J_m2"]
                                                   +row["rear_J_m2"], delta=.001)

    def test_rational_load_sharing_and_actual_two_layer_heat(self):
        case, opts = pu_case()
        opts.update(sharing="equal_strain")
        design = {"source": "test", "parts": 2, "uniform": 1, "interface_m2K_W": [.01, 0],
                  "profiles": {"front": [2, 0]}}
        out = foam["layouts"](self.report, "PUF-PCM5.0", case, design, compression=opts)
        strain = out["uniform"][0]["load"]["strain"]["region-0"]
        stresses = [m*strain/(1+(m/s-10)*strain) for m, s in ((2079000, 167000), (643000, 55000))]
        self.assertAlmostEqual(sum(stresses)/2, 50000)
        single = self.simulate("PUF-PCM5.0", **dict(case, cells=4, thickness_m=.005))
        layers = [dict(single["layers"][0], name="top"), dict(single["foil_layer"], name="base",
                                                             resistance_before=.01)]
        e = {name: 50000/(m-50000*(m/s-10)) for name, m, s in
             (("top", 2079000, 167000), ("base", 643000, 55000))}
        protocol = dict(case["protocol"], strain=e, loaded_k_W_mK={"top": .037, "base": .035})
        direct = foam["cycles"]["history"](layers, 303.15, case["times_s"], 2, **protocol)
        self.assertGreater(direct[0]["after_rest"]["inventory_J_m2"], 0)
        rows = [r for r in out["designs"]["front"]["cases"] if r["interface_m2K_W"] == .01]
        self.assertEqual(len(rows), 2)
        for row in rows:
            for v, session in zip(row["contacts"], direct, strict=True):
                self.assertAlmostEqual(v["front_J_m2"], session["contact"][-1]["front_J_m2"])
                self.assertAlmostEqual(v["after_rest_available_J_m2"],
                                       session["after_rest"]["remaining_chart_J_m2"])

    def test_surface_resistance_is_separate_from_join_and_uniform_control(self):
        test, opts = pu_case()
        design = {"source": "test", "parts": 2, "uniform": 1, "interface_m2K_W": [0, .01],
                  "profiles": {"front": [2, 0], "back": [0, 2]}}
        faces = {"front": .02, "back": test["protocol"]["contact_resistance"]}
        different = dict(design, face_resistance_m2K_W=faces)
        before = deepcopy((test, different))
        for compression in (None, opts):
            base = foam["layouts"](self.report, "PUF-PCM5.0", test, design, compression=compression)
            run = foam["layouts"](self.report, "PUF-PCM5.0", test, different, compression=compression)
            higher = dict(test, protocol=dict(test["protocol"], contact_resistance=.02))
            direct = foam["layouts"](self.report, "PUF-PCM5.0", higher, design, compression=compression)
            self.assertEqual(base["uniform"], run["uniform"])
            self.assertNotEqual(direct["uniform"], run["uniform"])
            self.assertEqual(base["designs"]["back"], run["designs"]["back"])
            self.assertEqual(direct["designs"]["front"]["cases"], run["designs"]["front"]["cases"])
            self.assertNotEqual(base["designs"]["front"]["cases"], run["designs"]["front"]["cases"])
            self.assertEqual((test, different), before)
        for invalid in (None, {"front": .02}, dict(faces, uniform=.01), dict(faces, back=True),
                        dict(faces, back=-1), dict(faces, front=float("inf"))):
            with self.assertRaisesRegex(ValueError, "probe contact resistance"):
                foam["layouts"](self.report, "PUF-PCM5.0", test, dict(design, face_resistance_m2K_W=invalid))

    def test_refuse_unsupported_pressure_model_and_bad_anchors(self):
        test, opts = pu_case()
        with self.assertRaisesRegex(ValueError, "paired PU"):
            self.simulate("PW05", **short_case(), compression=opts)
        for patch in ({"source": " "}, {"sharing": "auto"}, {"curve": ""}, {"transport": "constant"},
                      {"strain": 0}):
            with self.assertRaisesRegex(ValueError, "compression curve"):
                self.simulate("PUF-PCM5.0", **test, compression=dict(opts, **patch))
        for pressure in (0, True, 55000.1, float("nan"), -1):
            with self.assertRaisesRegex(ValueError, "positive pressure"):
                self.simulate("PUF-PCM5.0", **pu_case(pressure)[0], compression=opts)
        for patch in ({"unit": "kPa"}, {"model": "inferred"}, {"method": "tensile"},
                      {"value": True}, {"observation": "obs-27"}, {"specimen": "unpaired"}):
            report = deepcopy(self.report)
            source = next(s for s in report["sources"] if s["pack"] == foam["PU"])
            row = next(r for r in source["rows"] if r["specimen"] == "PUF"
                       and r["property"] == "compressive_young_modulus")
            row.update(patch)
            with self.assertRaisesRegex(ValueError, "compressive_young_modulus"):
                foam["simulate"](report, "PUF-PCM5.0", **test, compression=opts)

    def test_volume_mixing_preserves_each_material_and_separate_interfaces(self):
        case = short_case()
        loaded, plain, *_ = foam["materials"](self.report, "PW05", .01, 8, case["hot_K"],
                                              case["protocol"], case["relaxation"], None)
        # 5 mm each at the two published densities. Heat is quoted per gram of PW05.
        expected = dict(thickness_m=.01, mass_kg_m2=.005*(80+128),
                        sensible_J_m2K=.005*(80*1720+128*1240), latent_J_m2=.005*80*25100)
        for law in ("series", "parallel"):
            for profile in ([4, 4, 0, 0], [3, 3, 2, 0], [2, 2, 2, 2]):
                stack = foam["foam_stack"](loaded, plain, profile, 4, law, .01, 33)
                self.assertEqual(sum(p["cells"] for p in stack), 8)
                self.assertEqual([p["resistance_before"] for p in stack], [0.]+[.01]*(len(stack)-1))
                self.assertEqual(len(stack), len(set(profile)))
                for key, value in foam["layout_inventory"](stack).items():
                    self.assertAlmostEqual(value, expected[key])
            region, = stack
            self.assertEqual(region["relaxation"]["freeze_s"], 33)
            self.assertAlmostEqual(region["melt"][-1][1], 25.1*80/(80+128))
            self.assertEqual(region["melt"][-1][1], region["freeze"][-1][1])
            k = (.054+.073)/2 if law == "parallel" else 2/(1/.054+1/.073)
            self.assertAlmostEqual(region["k_W_mK"], k)
            with self.assertRaisesRegex(ValueError, "changed material inventory"):
                foam["layout_contacts"]([dict(region, thickness_m=.011)], case, expected)

    def test_two_layer_early_heat_matches_semi_infinite_top_material(self):
        # Both faces are many diffusion lengths from the buried interface.
        # Stay below first melting. Only the top material enters this analytic comparison.
        case = short_case()
        probe = dict(cells=400, thickness_m=.01, k_W_mK=.4, rho_kg_m3=1000, cp_J_kgK=3500)
        case["protocol"].update(probe=probe, ambient_K=300, contact_resistance=0, cycles=1)
        case.update(hot_K=306, times_s=[0, 2], step_s=.002)
        loaded, plain, *_ = foam["materials"](self.report, "PW05", .02, 800, 306,
                                              case["protocol"], case["relaxation"], None)
        for profile, effusivity in (([1, 0], sqrt(.054*80*1720)), ([0, 1], sqrt(.073*128*1240))):
            stack = foam["foam_stack"](loaded, plain, profile, 1, "series", .01, 0)
            end, = foam["layout_contacts"](stack, case, foam["layout_inventory"](stack))
            expected = 2*6*sqrt(2/pi)/(1/effusivity+1/sqrt(.4*1000*3500))
            self.assertAlmostEqual(end["front_J_m2"]/expected, 1., delta=.002)
            self.assertEqual(end["transition_J_m2"], 0)

    def test_matched_layout_scores_and_recharge_over_repeated_use(self):
        case = short_case()
        case.update(times_s=[0, 50, 300], step_s=3)
        case["protocol"].update(rest_step_s=6, cycles=3)
        design = foam["cycles"]["read"](HERE/"foam_layout.json")
        design["profiles"] = {"front": [4, 4, 0, 0], "back": [0, 0, 4, 4]}
        initial = deepcopy((case, design))
        out = foam["layouts"](self.report, "PW05", case, design, [1200, 60])
        self.assertEqual(initial, (case, design))
        self.assertEqual(out["choice_by_minimum_paired_heat"], "uniform")
        self.assertFalse(out["grants"] or out["admitted"])
        self.assertEqual(out["colour"], "Estimated")
        self.assertEqual(len(out["uniform"]), 4)
        self.assertEqual(out["evidence"]["pack"], foam["PE"])
        for option in out["designs"].values():
            self.assertEqual(len(option["cases"]), 8)
            for key, field in (("front_J_m2", "worst_contact"),
                               ("after_rest_available_J_m2", "worst_available_after_rest")):
                scores = []
                for index, row in enumerate(option["cases"]):
                    reference = out["uniform"][row["uniform_index"]]["contacts"]
                    available = out["inventory"]["latent_J_m2"]
                    for use, (a, b) in enumerate(zip(row["contacts"], reference, strict=True), 1):
                        scores.append((a[key]-b[key], index, use))
                        self.assertAlmostEqual(a["front_J_m2"], a["sensible_J_m2"]+a["transition_J_m2"]
                                               +a["rear_J_m2"], delta=.001)
                        available += a["recharged_J_m2"]-a["transition_J_m2"]
                        self.assertAlmostEqual(a["after_rest_available_J_m2"], available)
                witness = option[field]
                self.assertEqual((witness["difference_J_m2"], witness["case_index"], witness["use"]), min(scores))
        case["protocol"]["rest_s"] = 1200
        long_rest = foam["layouts"](self.report, "PW05", case, design, [1200, 60])
        self.assertEqual(long_rest["choice_by_minimum_paired_heat"], "front")

    def test_layout_direct_polyurethane_stack_and_reversed_boundaries(self):
        case = short_case()
        case["protocol"].update(ambient_K=293.15, contact_rear_resistance=.07)
        case.update(hot_K=303.15, freeze_shift_K=2, times_s=[0, 60])
        design = dict(source="test", parts=2, uniform=1, interface_m2K_W=[.02, 0],
                      profiles={"front": [2, 0], "back": [0, 2]})
        out = foam["layouts"](self.report, "PUF-PCM5.0", case, design)
        separate = self.simulate("PUF-PCM5.0", **dict(case, cells=4, thickness_m=.005))
        filled, blank = separate["layers"][0], separate["foil_layer"]
        for key, pair in (("front", (filled, blank)), ("back", (blank, filled))):
            layers = [dict(pair[0], name="a"), dict(pair[1], name="b", resistance_before=.02)]
            protocol = dict(case["protocol"], strain=0., loaded_k_W_mK={"a": pair[0]["k_W_mK"],
                                                                      "b": pair[1]["k_W_mK"]})
            direct = foam["cycles"]["history"](layers, 303.15, [0, 60], case["step_s"], **protocol)
            for row in out["designs"][key]["cases"]:
                if row["interface_m2K_W"] == .02:
                    for answer, expected in zip(row["contacts"], direct, strict=True):
                        self.assertAlmostEqual(answer["front_J_m2"], expected["contact"][-1]["front_J_m2"])
                        self.assertGreater(answer["rear_J_m2"], 0.)

    def test_layout_refuses_extra_material_and_unsupported_assumptions(self):
        case = short_case()
        design = foam["cycles"]["read"](HERE/"foam_layout.json")
        for change in (dict(profiles={"excess": [4, 1]}), dict(profiles={"same": [2, 2]}),
                       dict(profiles={"uniform": [0, 4]}), dict(profiles={"a": [1, 3], "b": [1, 3]}),
                       dict(profiles={"a": [4, 0], "b": [4, 4, 0, 0]}), dict(profiles={"a": [True, 3]}),
                       dict(profiles={"a": [0, 2, 4]}), dict(source=" "), dict(interface_m2K_W=[.1]),
                       dict(interface_m2K_W=[0, -1]), dict(interface_m2K_W=[0, 0]), dict(k_W_mK=.12)):
            with self.assertRaises(ValueError):
                foam["layouts"](self.report, "PW05", case, dict(design, **change))
        for change in (dict(protocol=dict(case["protocol"], strain=.2)), dict(times_s=[0, 1]),
                       dict(protocol=dict(case["protocol"], rest_s=1e8)), dict(cells=0), dict(stack=[]),
                       dict(thickness_m=True)):
            with self.assertRaises(ValueError):
                foam["layouts"](self.report, "PW05", dict(case, **change), design)

    def test_recovery_grid_matches_independent_runs_at_every_use_and_rate(self):
        case = short_case()
        original = deepcopy(case)
        result = foam["recovery"](self.report, "PW1", case, [40, 10], [600, 0])
        self.assertEqual(case, original)
        self.assertEqual(json.loads(json.dumps(result, allow_nan=False))["foil"], "P1")
        self.assertFalse(result["admitted"] or result["grants"])
        self.assertEqual(result["colour"], "Estimated")
        self.assertEqual([r["rest_s"] for r in result["schedules"]], [10, 40])
        for row in result["schedules"]:
            gains, retained = [], []
            for history, rate in zip(row["histories"], [0, 600], strict=True):
                self.assertEqual(history["freeze_s"], rate)
                spec = deepcopy(case)
                spec["protocol"]["rest_s"] = row["rest_s"]
                spec["relaxation"]["freeze_s"] = rate
                direct = self.simulate("PW1", **spec)
                self.assertEqual(result["evidence"], direct["evidence"])
                contacts = [r["contact"][-1] for r in direct["sessions"]]
                for i, (got, end) in enumerate(zip(history["contacts"], contacts, strict=True), 1):
                    self.assertEqual(got, {k: end[k] for k in got})
                    gains.append((end["front_J_m2"]-end["foil_front_J_m2"], rate, i))
                    retained.append((end["front_J_m2"]/contacts[0]["front_J_m2"], rate, i))
            self.assertEqual(min(gains), (row["minimum_minus_foil_J_m2"], row["limiting_freeze_s"],
                                          row["limiting_use"]))
            self.assertEqual(min(retained), (row["minimum_fraction_of_first"], row["fraction_limiting_freeze_s"],
                                             row["fraction_limiting_use"]))

    def test_recovery_keeps_the_paired_load_and_phase_history_for_every_rate(self):
        case, model = pu_case()
        original = deepcopy(case)
        for curve, transport in (("secant", "fixed_diffusivity"), ("rational", "fixed_k")):
            compression = dict(model, curve=curve, transport=transport)
            result = foam["recovery"](self.report, "PUF-PCM5.0", case, [90, 20], [1200, 0, 60],
                                      compression=compression, minimum_transition=1, recharge_fraction=.1)
            for row in result["schedules"]:
                transitions, released = [], []
                for history in row["histories"]:
                    rate = history["freeze_s"]
                    duty = dict(case, protocol=dict(case["protocol"], rest_s=row["rest_s"]),
                                relaxation=dict(case["relaxation"], freeze_s=rate))
                    run = self.simulate("PUF-PCM5.0", **duty, compression=compression)
                    for key in ("load", "foil_load", "compression"):
                        self.assertEqual(result[key], run[key])
                    for use, (session, actual, phase) in enumerate(zip(
                        run["sessions"], history["contacts"], history["phase_by_use"], strict=True
                    ), 1):
                        end, rest = session["contact"][-1], session["after_rest"]
                        self.assertEqual(actual, {k: end[k] for k in actual})
                        self.assertEqual(phase["transition_J_m2"], end["transition_J_m2"])
                        self.assertAlmostEqual(phase["recharged_J_m2"], -rest["transition_J_m2"])
                        transitions.append((end["transition_J_m2"], rate, use))
                        if use < len(run["sessions"]):
                            released.append((-rest["transition_J_m2"]/end["inventory_J_m2"], rate, use))
                phase = row["phase"]
                t, rate, use = min(transitions)
                self.assertEqual(phase["minimum_transition_J_m2"], t)
                self.assertEqual(phase["transition_limit"], {"freeze_s": rate, "use": use})
                f, rate, use = min(released)
                self.assertAlmostEqual(phase["minimum_recharge_fraction"], f)
                self.assertEqual(phase["recharge_limit"], {"freeze_s": rate, "after_use": use})
                self.assertEqual(row["meets_targets"], row["meets_heat_targets"] and t >= 1 and f >= .1)
        self.assertEqual(case, original)

    def test_only_independent_rate_histories_count_against_step_limit(self):
        case = short_case()
        # Use a deliberately invalid first temperature to stop before solving.
        # At 30,000 rest steps, 2 rates plus 3 controls and 2 uses already
        # exceed 300,000 once contact steps are included. A shorter rest fits.
        case["hot_K"] = 0
        step = case["protocol"]["rest_step_s"]
        with self.assertRaisesRegex(ValueError, "reduce the recovery grid"):
            foam["recovery"](self.report, "PW05", case, [30000*step], [100, 200])
        with self.assertRaisesRegex(ValueError, "warmer probe"):
            foam["recovery"](self.report, "PW05", case, [25000*step], [100, 200])

    def test_refinement_detects_the_47_minute_recharge_reversal(self):
        case = foam["cycles"]["read"](HERE/"foam_contact.json")
        before = deepcopy(case)
        result = foam["recovery"](self.report, "PW05", case, [2880, 2820], [1200], retain_fraction=.9,
                                  minimum_transition=7000, recharge_fraction=.9, refine_by=2)
        fine = result["refinement"]
        self.assertEqual(case, before)
        self.assertEqual(result["shortest_sampled_rest_s"], 2820)
        self.assertEqual(fine["shortest_sampled_rest_s"], 2880)
        self.assertEqual(fine["shortest_on_both_s"], 2880)
        self.assertEqual([r["changed_freeze_s"] for r in fine["schedules"]], [[1200], []])
        self.assertGreater(result["schedules"][0]["phase"]["minimum_recharge_fraction"], .9)
        self.assertLess(fine["schedules"][0]["phase"]["minimum_recharge_fraction"], .9)
        for grid in (result, fine):
            self.assertTrue(all(r["meets_heat_targets"] for r in grid["schedules"]))
            self.assertFalse(grid["admitted"] or grid["grants"])
            self.assertEqual(grid["colour"], "Estimated")

    def test_refined_pressure_matches_standalone_and_refuses_misaligned_rates(self):
        case, model = pu_case()
        base = foam["recovery"](self.report, "PUF-PCM5.0", case, [40, 20], [600, 0],
                                compression=model, refine_by=2)
        fine = base["refinement"]
        duty = dict(case["protocol"], probe=dict(case["protocol"]["probe"], cells=24), rest_step_s=1)
        test = dict(case, cells=16, step_s=1, protocol=duty)
        self.assertEqual(fine["base_test"], test)
        direct = foam["recovery"](self.report, "PUF-PCM5.0", test, [20, 40], [0, 600], compression=model)
        for field in ("compression", "load", "foil_load", "shortest_sampled_rest_s"):
            self.assertEqual(fine[field], direct[field])
        for row, ref in zip(fine["schedules"], direct["schedules"], strict=True):
            for h, expected in zip(row["histories"], ref["histories"], strict=True):
                self.assertEqual({k: h[k] for k in expected}, expected)
                self.assertEqual(h["meets_targets"], all(c["minus_foil_front_J_m2"] > 0 for c in h["contacts"]))
            row["histories"].reverse()
        changes = [r["changed_freeze_s"] for r in fine["schedules"]]
        foam["compare_rates"](base, fine, [0, 600])
        self.assertEqual(changes, [r["changed_freeze_s"] for r in fine["schedules"]])
        for incorrect in ([0, 0], [0], [0, 601]):
            bad = deepcopy(fine)
            bad["schedules"][0]["histories"] = [dict(freeze_s=t, meets_targets=True) for t in incorrect]
            with self.assertRaisesRegex(ValueError, "align freezing times"):
                foam["compare_rates"](base, bad, [0, 600])
        fine["schedules"][0]["rest_s"] += 1
        with self.assertRaisesRegex(ValueError, "align rest times"):
            foam["compare_rates"](base, fine, [0, 600])

    def test_refinement_preflights_combined_cost(self):
        case = short_case()
        case["hot_K"] = 0  # Reaching the solver would fail on this instead.
        rests = [11000*case["protocol"]["rest_step_s"]]
        with self.assertRaisesRegex(ValueError, "warmer probe"):
            foam["recovery"](self.report, "PW05", case, rests, [60, 1200])
        with self.assertRaisesRegex(ValueError, "reduce the recovery grid"):
            foam["recovery"](self.report, "PW05", case, rests, [60, 1200], refine_by=2)
        for factor in (True, 1, 5, 1.5):
            with self.assertRaisesRegex(ValueError, "refine-by"):
                foam["recovery"](self.report, "PW05", case, [20], refine_by=factor)
        with self.assertRaisesRegex(ValueError, "refined cell counts"):
            foam["recovery"](self.report, "PW05", dict(case, cells=600), [20], refine_by=2)

    def test_transition_requirement_changes_first_passing_rest(self):
        case = short_case()
        case.update(times_s=[0, 50, 300], step_s=3)
        case["protocol"].update(rest_step_s=6, cycles=3)
        result = foam["recovery"](self.report, "PW05", case, [1200, 3600], [60, 1200], retain_fraction=.9,
                                  minimum_transition=7000, recharge_fraction=.9)
        early, late = result["schedules"]
        self.assertTrue(early["meets_heat_targets"])
        self.assertFalse(early["meets_targets"])
        self.assertTrue(late["meets_targets"])
        self.assertEqual(result["shortest_sampled_rest_s"], 3600)
        for wrong in (dict(minimum_transition=-1), dict(minimum_transition=float("nan")),
                      dict(recharge_fraction=True), dict(recharge_fraction=1.1)):
            with self.subTest(wrong=wrong), self.assertRaises(ValueError):
                foam["recovery"](self.report, "PW05", case, [1200], **wrong)

    def test_nonmonotone_advantage_and_fresh_heat_requirement(self):
        case = short_case()
        case.update(times_s=[0, 50, 300], step_s=3)
        case["protocol"].update(rest_step_s=6, cycles=3)
        result = foam["recovery"](self.report, "PW05", case, [1200, 60, 300], [600, 1200], retain_fraction=.9)
        fast, medium, slow = result["schedules"]
        self.assertEqual(result["shortest_for_gain_alone_s"], 60)
        self.assertEqual(result["shortest_sampled_rest_s"], 1200)
        self.assertLess(fast["minimum_fraction_of_first"], .6)
        self.assertLess(medium["minimum_minus_foil_J_m2"], 0)
        self.assertTrue(slow["meets_targets"])
        gain, fraction = slow["minimum_minus_foil_J_m2"], slow["minimum_fraction_of_first"]
        tied_gain = foam["recovery"](self.report, "PW05", case, [1200], [600, 1200], gain)
        self.assertIsNone(tied_gain["shortest_sampled_rest_s"])
        tied_fraction = foam["recovery"](self.report, "PW05", case, [1200], [600, 1200], 0, fraction)
        self.assertEqual(tied_fraction["shortest_sampled_rest_s"], 1200)

    def test_invalid_schedule_and_unresolved_observations(self):
        case = short_case()
        for args in (([],), ([True],), ([0],), ([1, 1],), ([1], []), ([1], [1, 1]),
                     ([1], [-1]), ([1], None, -1), ([1], None, 0, 1.1), ([1e9],)):
            with self.assertRaises(ValueError):
                foam["recovery"](self.report, "PW05", case, *args)
        for change in (dict(times_s=[0, 1]), dict(protocol=dict(case["protocol"], cycles=1)),
                       dict(relaxation=dict(case["relaxation"], source="")), dict(freeze_shift_K=3)):
            with self.assertRaises(ValueError):
                foam["recovery"](self.report, "PW05", dict(case, **change), [300])

    def test_fresh_samples_with_independent_foil_and_single_energy_budget(self):
        for name, foil, heat, melting, freezing, offset in (
                ("PW05", "P05", 25.1, 316.05, 310.25, -.4), ("PW1", "P1", 22.4, 315.85, 311.55, .9)):
            r = self.simulate(name, **short_case())
            self.assertEqual(r["colour"], "Estimated")
            self.assertFalse(r["admitted"] or r["grants"])
            self.assertEqual(r["foil"], foil)
            layer = r["layers"][0]
            self.assertEqual(layer["melt"][-1], [melting, heat])
            self.assertEqual(layer["freeze"][-1], [freezing, heat])
            self.assertAlmostEqual(r["phase_model"]["cooling_minus_melting_J_g"], offset)
            self.assertNotEqual(layer["rho_kg_m3"], r["foil_layer"]["rho_kg_m3"])
            self.assertIn("10.3390/polym13121987", r["evidence"]["attribution"])
            self.assertEqual(set(r["evidence"]["inputs"]), {name, foil})
            for item in r["evidence"]["inputs"][name]:
                self.assertNotIn("leakage", item["method"])
                self.assertIn("uncertainty", item)
            first, second = r["sessions"]
            row = first["contact"][-1]
            self.assertGreater(row["transition_J_m2"], 0.)
            self.assertAlmostEqual(row["minus_foil_front_J_m2"], row["front_J_m2"]-row["foil_front_J_m2"])
            self.assertNotEqual(row["foil_front_J_m2"], row["sensible_control_front_J_m2"])
            self.assertAlmostEqual(second["contact"][0]["inventory_J_m2"], first["after_rest"]["inventory_J_m2"])

    def test_polyurethane_scan_uses_composite_mass_once(self):
        case = short_case()
        case["protocol"]["ambient_K"] = 293.15
        case.update(hot_K=303.15)
        with self.assertRaisesRegex(ValueError, "cooling shift"):
            self.simulate("PUF-PCM5.0", **case)
        r = self.simulate("PUF-PCM5.0", freeze_shift_K=2., **case)
        self.assertEqual(r["foil"], "PUF")
        row = r["sessions"][0]["contact"][0]
        self.assertAlmostEqual(row["remaining_chart_J_m2"], 5242*91.9*.01)
        layer = r["layers"][0]
        self.assertEqual(layer["melt"][0], [296.72, 0])
        self.assertEqual(layer["melt"][-1], [299.63, 5.242])
        self.assertEqual(layer["freeze"][-1], [297.63, 5.242])
        peak = dict(layer["melt"])[298.49]
        self.assertAlmostEqual(peak, 5.242*(298.49-296.72)/(299.63-296.72))
        self.assertGreater(r["sessions"][0]["contact"][-1]["transition_J_m2"], 0.)

    def test_reject_changed_sources_missing_or_incompatible_inputs(self):
        pack = foam["PE"]
        source = next(s for s in self.report["sources"] if s["pack"] == pack)
        with self.assertRaisesRegex(ValueError, "J-A"):
            foam["select_pack"](dict(self.report, sources=[dict(source, journey="J-B-01")]), pack)
        with self.assertRaisesRegex(ValueError, "duplicate"):
            foam["select_pack"](dict(self.report, sources=[dict(source, rows=source["rows"]*2)]), pack)
        rows, evidence = foam["select_pack"](self.report, pack)
        key = ("PW05", "bulk_density")
        for invalid in ({k: v for k, v in rows.items() if k != key},
                        {**rows, key: dict(rows[key], unit="g")}):
            with self.assertRaisesRegex(ValueError, "bulk_density"):
                foam["material"](invalid, evidence, "PW05", 300, .01, 8)
        for name in ("PW05afterL", "P05", "PUF-PCM10.0"):
            with self.assertRaisesRegex(ValueError, "paired"):
                self.simulate(name, **short_case())
        with self.assertRaisesRegex(ValueError, "paired cooling"):
            self.simulate("PW05", freeze_shift_K=4, **short_case())
        case = short_case()
        case["protocol"]["strain"] = .5
        with self.assertRaisesRegex(ValueError, "zero strain"):
            self.simulate("PW05", **case)


if __name__ == "__main__":
    unittest.main(verbosity=2)
