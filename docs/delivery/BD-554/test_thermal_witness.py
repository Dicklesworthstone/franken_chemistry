"""Check phase and exchange predictions against analytic limits and independent phase curves."""
from itertools import product
from math import exp, log
from pathlib import Path
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from test_thermal_phase_curve import DomainError, R, branch, pure, thermal
from test_thermal_activity import run_cli
from thermal_witness import Isotherm


def inputs(**options):
    args = dict(pair=["A", "B"], phases=dict(A=pure(), B=pure()), molar_masses_g_mol=dict(A=100, B=100),
                grams=[[5, 45], [45, 5]], hot_K=320, read_K=280, guard_K=1, separation_K=4,
                hot_s=60, exchange_g_s=1, source="synthetic")
    return dict(args, **options)


def run(**options):
    return thermal.estimate(dict(operation="phase_witness", inputs=inputs(**options)))


def window(x=.5, t=279, **options):
    return thermal.estimate(dict(operation="phase_window", inputs=dict(
        inputs_for_curve(), temperature_K=t, x_first=x, **options)))


def inputs_for_curve():
    return dict(pair=["A", "B"], phases=dict(A=pure(), B=pure()))


class BinaryPaths(unittest.TestCase):
    def test_exact_ideal_branches_and_critical_tie(self):
        for t in (269, 275, 289):
            xmax = exp(12000/R*(1/300-1/t))
            result = window(t=t)
            for key in ("conservative_x", "optimistic_x"):
                lo, hi = result[key]
                self.assertAlmostEqual(hi, xmax, places=9)
                self.assertAlmostEqual(lo, 1-xmax, places=9)
        self.assertIsNone(window(t=254)["optimistic_x"])
        self.assertEqual(window(t=320)["conservative_x"], [0, 1])
        tie = window(t=12000/(40+R*log(2)))
        self.assertIsNone(tie["conservative_x"])
        self.assertIsNotNone(tie["optimistic_x"])

    def test_intermediate_crystals_despite_clear_endpoints(self):
        # At 310 K both pure liquids win by 400 J/mol. At x=.5 the
        # repulsive liquid costs 2500/4 J/mol relative to the ideal solid.
        opts = dict(solid_model="shared_lattices", liquid_interaction_J_mol=[2500]*2)
        left = window(.1, 310, **opts)["conservative_x"]
        right = window(.9, 310, **opts)["conservative_x"]
        self.assertTrue(left[0] == 0 and .1 < left[1] < .5 < right[0] < .9 and right[1] == 1)
        self.assertIsNone(window(.5, 310, **opts)["optimistic_x"])
        # Only the smaller cell crosses x=.5 in this unbalanced
        # inventory. Both final compositions can be liquid.
        r = run(**opts, hot_K=310, grams=[[1, 9], [81, 9]], exchange_g_s=4)
        self.assertEqual(r["hot_path"]["status"], "misses")
        self.assertAlmostEqual(r["hot_path"]["worst_x"][0], .5)
        self.assertAlmostEqual(r["hot_path"]["worst_excess_over_RT"][0], 225/(R*310))
        self.assertIn("refusal", r["partial"])
        self.assertNotIn("exchange", r["partial"])
        # A short contact need not pass through the forbidden center.
        short = run(**opts, hot_K=310, exchange_g_s=.0001)
        self.assertEqual(short["hot_path"]["status"], "meets")
        self.assertEqual(short["hot_path_to_pool"]["status"], "misses")
        self.assertIn("exchange", short["partial"])

    def test_path_maximum_matches_dense_composition_search(self):
        for solid, liquid in product((0, 1000, 8000), (-1500, 0, 2400)):
            sysdata = thermal.equilibrium.prepare_binary(["A","B"], dict(A=pure(3940), B=pure()),
                          "regular_lattices", {"alpha": [solid]*2}, [liquid]*2)
            iso = Isotherm(sysdata, 290, 1)
            for a, b in [(.02, .98), (.21, .45), (.66, .93)]:
                worst, x = iso.worst(a, b)
                brute = max(iso.excess(a+(b-a)*i/500) for i in range(501))
                self.assertTrue(a <= x <= b)
                self.assertAlmostEqual(worst, iso.excess(x), places=10)
                self.assertTrue(brute-1e-12 <= worst <= brute+2e-6)

    def test_uncertain_polymorphs_cover_curve_corners(self):
        def make(lo, hi):
            a = pure()
            a["liquid"]["g_ref_J_mol"] = [lo, hi]
            a["crystals"]["beta"] = branch(1400, 5400)
            b = pure()
            b["crystals"]["beta"] = branch(600, 4000)
            return dict(A=a, B=b)

        def options(phases, solid, liquid):
            return dict(phases=phases, solid_model="regular_lattices",
                        solid_interaction_J_mol=dict(alpha=solid, beta=solid), liquid_interaction_J_mol=liquid)

        outer = window(.5, 294, **options(make(3940,4060), [6000, 8500], [-400,400]))
        inner, possible = outer["conservative_x"], outer["optimistic_x"]
        self.assertIsNotNone(inner)
        for g, w, u in product((3940, 4060), (6000, 8500), (-400,400)):
            opt = options(make(g,g), [w,w], [u,u])
            exact = window(.5, 294, **opt)["conservative_x"]
            self.assertTrue(possible[0] <= exact[0] <= inner[0] <= inner[1] <= exact[1] <= possible[1])
            curves = thermal.estimate(dict(operation="phase_curve", inputs=dict(pair=["A", "B"],
                                      target_x=exact, **opt)))
            for p in curves["points"]:
                self.assertAlmostEqual(p["liquidus_interval_K"][1], 294, places=6)


class Witness(unittest.TestCase):
    def test_threshold_inverts_finite_contact_and_delay(self):
        upper = exp(12000/R*(1/300-1/279))
        boundary = -log((upper-.5)/.4)*25/60
        for factor, expected in [(.999, "misses"), (1.001, "meets")]:
            result = run(exchange_g_s=boundary*factor)
            self.assertEqual(result["partial"]["status"], expected)
            self.assertEqual(result["pooled"]["status"], "meets")
            w = result["windows"]["conservative"]
            self.assertAlmostEqual(w["contact"]["entry_g_s"], boundary, places=8)
            mixed = result["partial"]["exchange"]["mixed_g"]
            self.assertEqual([round(sum(col),10) for col in zip(*mixed)], [50,50])
        delayed = run(delay_s=20, exchange_g_s=boundary*1.001)
        self.assertAlmostEqual(delayed["windows"]["optimistic"]["contact"]["entry_g_s"], boundary*1.5, places=8)
        self.assertEqual(delayed["partial"]["status"], "misses")

    def test_separation_is_a_second_guard_and_uncertainty_is_retained(self):
        normal = run()
        strict = run(separation_K=35)
        self.assertEqual(normal["pooled"]["status"], "meets")
        self.assertEqual(strict["pooled"]["status"], "misses")
        self.assertIsNone(strict["windows"]["optimistic"]["liquid_x"])
        eq = run(liquid_interaction_J_mol=[0, 3200])
        self.assertEqual(eq["pooled"]["status"], "unresolved")
        self.assertIsNone(eq["windows"]["conservative"]["liquid_x"])
        self.assertIsNotNone(eq["windows"]["optimistic"]["liquid_x"])

    def test_recovery_does_not_assume_exchange_or_visibility(self):
        record = dict(assays=[None, dict(fraction=.51, error=.005, unrecovered_g=0)],
                      source="synthetic balance", inventory_error_g=0)
        out = run(exchange_g_s=0, recovery=record)
        self.assertEqual(out["partial"]["status"], "misses")
        self.assertEqual(out["windows"]["conservative"]["recovery"]["status"], "inside")
        record["assays"][1]["unrecovered_g"] = 35
        wide = run(recovery=record)
        self.assertEqual(wide["windows"]["conservative"]["recovery"]["status"], "unresolved")
        record["assays"][0] = record["assays"][1] = dict(fraction=.9, error=.001, unrecovered_g=0)
        with self.assertRaisesRegex(DomainError, "conflict"):
            run(recovery=record, separation_K=35)

    def test_archive_cli_order_unequal_masses_and_identity(self):
        root = HERE.parents[1]/"lab-notebook"/"thermal-memory"
        read = thermal.model.mw["read"]
        recipe = read(root/"extension"/"split-report.json")
        names = read(root/"routes.json")["split"]["species"]
        args = inputs(phases={k: pure(g) for k,g in zip(names, [4100,3800])},
                      molar_masses_g_mol=dict(zip(names, [200,214])), pair=names)
        args.pop("grams")
        args.update(recipe=recipe, packages=["A","B"])
        payload = dict(operation="phase_witness", inputs=args)
        out = run_cli(payload)
        self.assertEqual(out["command"]["route_id"], recipe["route"]["id"])
        self.assertEqual(out["command"]["grams"], [[3.796,45.651],[40.201,10.352]])
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        recipe["slots"].reverse()
        args.update(pair=names[::-1], packages=["B","A"])
        rev = run_cli(payload)
        self.assertAlmostEqual(out["pooled"]["points"][0]["x_first"]+rev["pooled"]["points"][0]["x_first"], 1)
        self.assertAlmostEqual(out["windows"]["conservative"]["contact"]["entry_g_s"],
                               rev["windows"]["conservative"]["contact"]["entry_g_s"])
        args["grams"] = [[1,1],[1,1]]
        with self.assertRaises(DomainError):
            thermal.estimate(payload)

    def test_selected_baseline_and_redesign_use_the_same_corrected_stocks(self):
        read = thermal.model.mw["read"]
        root = HERE.parents[1]/"lab-notebook"/"thermal-memory"
        recipe = read(root/"extension"/"split-report.json")
        names = read(root/"routes.json")["split"]["species"]
        report = read(HERE/"counted"/"split-observations.json")["sample"]["reports"][0]
        args = inputs(pair=names, phases={k: pure() for k in names},
                      molar_masses_g_mol=dict.fromkeys(names, 100), grams=[[3.594,45.849],[39.999,10.55]])
        for operation in ("phase_witness", "phase_design"):
            if operation == "phase_design":
                args["increment_g"] = .001
            expected = thermal.estimate(dict(operation=operation, inputs=args))
            bound = dict(args, recipe=recipe, packages=["A","B"], weighed=report)
            bound.pop("grams")
            result = run_cli(dict(operation=operation, inputs=bound))
            self.assertEqual(result.pop("selected")["grams"], args["grams"])
            self.assertEqual(result.pop("command")["grams"], [[3.796,45.651],[40.201,10.352]])
            self.assertEqual(result, expected)

    def test_counted_partial_crystal_refusals_are_distinct_from_misses(self):
        read = thermal.model.mw["read"]
        root = HERE.parents[1]/"lab-notebook"/"thermal-memory"
        names = read(root/"routes.json")["split"]["species"]
        args = inputs(pair=names, phases={k: pure() for k in names},
                      molar_masses_g_mol=dict.fromkeys(names, 100), packages=["A","B"],
                      recipe=read(root/"extension"/"split-report.json"),
                      empirical=read(HERE/"counted"/"split-observations.json"))
        args.pop("grams")
        request = dict(operation="phase_witness", inputs=args)
        self.assertEqual(run_cli(request)["empirical"]["partial"]["refused"], "0")
        args.update(solid_model="shared_lattices", liquid_interaction_J_mol=[2500]*2,
                    hot_K=310, exchange_g_s=4)
        result = run_cli(request)
        self.assertEqual(result["empirical"]["partial"],
                         dict(meets="0", misses="0", unresolved="0", refused="1"))
        for row in result["observations"].values():
            self.assertIn("refusal", row["partial"])
        args.update(recovery=dict(assays=[None,None], inventory_error_g=0, source="one batch"))
        with self.assertRaisesRegex(DomainError, "shared recovered assay"):
            thermal.estimate(request)

    def test_invalid_and_incompatible_inputs(self):
        phases = dict(A=pure(), B=dict(pure(), pressure_Pa=90000))
        for change in [dict(molar_masses_g_mol={"A":100,"C":100}), dict(phases=phases),
                       dict(guard_K=True), dict(delay_s=60), dict(hot_K=401), dict(source=" "),
                       dict(recovery={}), dict(grams=[[1,1], [1,-2]])]:
            with self.subTest(change=change), self.assertRaises(DomainError):
                run(**change)


class Allocation(unittest.TestCase):
    @staticmethod
    def design(step=.001, window=(.46, .52), **changes):
        args = inputs(grams=[[7,53], [30,10]], molar_masses_g_mol=dict(A=105, B=115), increment_g=step,
                      additional_window=dict(first_mass_window=list(window), source="extra criterion"))
        return thermal.estimate(dict(operation="phase_design", inputs=dict(args, **changes)))

    def test_minimum_rate_by_direct_decay_with_unequal_cells(self):
        out = self.design()
        a, b = 7/60, .75
        lo, hi = out["first_mass_window"]
        self.assertEqual([lo, hi], [.46, .52])
        optimum = out["continuous"]
        f = sum(optimum["grams"][1])/100
        threshold = optimum["contact"]["entry_g_s"]
        for share in [f, f-1e-4, f+1e-4, *(i/200 for i in range(1,200))]:
            pool = (1-share)*a+share*b
            decay = exp(-threshold*60/(100*share*(1-share)))
            low = pool+(a-pool)*decay
            high = pool+(b-pool)*decay
            if share == f:
                self.assertAlmostEqual(low, lo, places=12)
                self.assertAlmostEqual(high, hi, places=12)
            else:
                self.assertTrue(low < lo or high > hi)
        delayed = self.design(delay_s=20)
        self.assertAlmostEqual(delayed["continuous"]["contact"]["entry_g_s"], 1.5*threshold)

    def test_rounding_can_lose_the_design(self):
        fine, coarse = self.design(), self.design(1)
        for out in (fine, coarse):
            self.assertAlmostEqual(sum(map(sum, out["proposed_g"])), 100.)
            self.assertFalse(out["admitted"])
            self.assertEqual(out["proposed"]["partial"]["status"], "meets")
        self.assertEqual(fine["proposed_contact"]["status"], "inside")
        self.assertEqual(coarse["proposed_contact"]["status"], "outside")
        self.assertTrue(fine["meets_design_screen"])
        self.assertFalse(coarse["meets_design_screen"])
        self.assertLess(coarse["delay_limit_s"], 0.)
        self.assertIsNone(self.design(exchange_g_s=0)["delay_limit_s"])
        dt = fine["delay_limit_s"]
        self.assertTrue(self.design(delay_s=dt-.001)["meets_design_screen"])
        self.assertFalse(self.design(delay_s=dt+.001)["meets_design_screen"])
        self.assertIn("refusal", self.design(5, (.54,.57))["proposed_contact"])
        for step in (3, 10, True, 0):
            with self.assertRaises(DomainError):
                self.design(step)

    def test_blocking_lattice_is_sufficient_and_accounts_for_uncertainty(self):
        cold = window(t=290, solid_model="regular_lattices", solid_interaction_J_mol={"alpha":[0,1200]})
        self.assertAlmostEqual(cold["blocking_lattice"]["minimum_excess_over_RT"], 100/(R*290))
        threshold = cold["necessary_interactions"]["alpha"]
        self.assertAlmostEqual(threshold["minimum_solid_J_mol"], 1600)
        self.assertAlmostEqual(threshold["minimizing_x"], .5)
        self.assertIsNone(cold["optimistic_x"])
        uncertain = window(t=290, solid_model="regular_lattices", solid_interaction_J_mol={"alpha":[0,2200]})
        self.assertIsNone(uncertain["blocking_lattice"])
        self.assertIsNotNone(uncertain["optimistic_x"])
        self.assertIsNone(uncertain["conservative_x"])

    def test_asymmetric_limit_is_necessary_for_every_composition(self):
        # At 260 K the two pure differences are 1600 and 300 J/mol.
        opts = dict(phases=dict(A=pure(), B=pure(3000)), solid_model="regular_lattices",
                    solid_interaction_J_mol={"alpha":[3000]*2}, liquid_interaction_J_mol=[500]*2)
        out = window(.3, 260, **opts)
        threshold = out["necessary_interactions"]["alpha"]
        w = threshold["minimum_solid_J_mol"]
        x = threshold["minimizing_x"]
        self.assertAlmostEqual(1600*x+300*(1-x)+(500-w)*x*(1-x), 0)
        for i in range(1001):
            y = i/1000
            self.assertGreaterEqual(1600*y+300*(1-y)+(500-w)*y*(1-y), 0)
        self.assertIsNotNone(out["blocking_lattice"])
        self.assertFalse(window(t=350, **opts)["necessary_interactions"])

    def test_no_load_can_borrow_a_recovery_or_skip_a_guard(self):
        for changes in [dict(recovery={}), dict(hot_K=285), dict(guard_K=18),
                        dict(additional_window=dict(first_mass_window=[0,.1], source="other")),
                        dict(additional_window=dict(first_mass_window=[.3,.5], source=""))]:
            with self.assertRaises(DomainError):
                self.design(**changes)


class CommonReference(unittest.TestCase):
    @staticmethod
    def request(omega=0):
        rows = []
        for x in (.125, .25, .625, .75):
            fraction = max(x, 1-x)
            t = (12000+omega*(1-fraction)**2)/(40-R*log(fraction))
            rows.append(dict(x_first=x, temperature_K=[t-1e-5,t+1e-5], pressure_Pa=100000,
                             crystal="A" if x > .5 else "B"))
        pure_bounds = {k: dict(tm_K=[300,300], fusion_J_mol=[12000,12000]) for k in ("A","B")}
        return dict(operation="branch_consistency",
                    inputs=dict(pair=["A","B"], pressure_Pa=100000, pure=pure_bounds, observations=rows))

    def test_common_interaction_and_reversed_labels(self):
        for omega in (-1200, 0, 2000):
            cmd = self.request(omega)
            out = run_cli(cmd)
            self.assertFalse(out["admitted"] or out["grants"] or out["regular_excluded"])
            self.assertEqual(out["ideal_excluded"], omega != 0)
            lo, hi = out["necessary_interaction_J_mol"]
            self.assertTrue(lo < omega < hi and hi-lo < .1)
            cmd["inputs"]["pair"].reverse()
            for row in cmd["inputs"]["observations"]:
                row["x_first"] = 1-row["x_first"]
            self.assertEqual(thermal.estimate(cmd)["necessary_interaction_J_mol"], [lo, hi])

    def test_conflict_replays_and_widening_removes_it(self):
        cmd = self.request()
        rows = cmd["inputs"]["observations"]
        t = rows[0]["temperature_K"][0]
        rows.append(dict(rows[0], temperature_K=[t-6,t-5]))
        out = thermal.estimate(cmd)
        self.assertTrue(out["regular_excluded"] and out["ideal_excluded"])
        self.assertIsNone(out["necessary_interaction_J_mol"])
        self.assertIn(4, out["conflicting_rows"])
        cmd["inputs"]["observations"] = [rows[i] for i in out["conflicting_rows"]]
        self.assertTrue(thermal.estimate(cmd)["regular_excluded"])
        rows[-1]["temperature_K"] = [t-6,t+1]
        self.assertFalse(thermal.estimate(cmd)["ideal_excluded"])

    def test_uncertain_composition_and_other_solid(self):
        cmd = self.request()
        row = cmd["inputs"]["observations"][0]
        row["x_first"] = .15
        self.assertTrue(thermal.estimate(cmd)["regular_excluded"])
        row["x_first"] = [.12,.15]
        self.assertFalse(thermal.estimate(cmd)["ideal_excluded"])
        # The assigned solid alone has the right equilibrium temperature.
        # The competing solid is still favored at that temperature.
        row["x_first"] = .75
        t = 12000/(40-R*log(.25))
        row["temperature_K"] = [t-1e-5,t+1e-5]
        self.assertTrue(thermal.estimate(cmd)["regular_excluded"])

    def test_bad_branch_records(self):
        for update in (dict(crystal="C"), dict(x_first=True), dict(x_first=[.3,.2]), dict(x_first=0),
                       dict(pressure_Pa=99999), dict(temperature_K=[300,299]), dict(temperature_K=[0,0])):
            cmd = self.request()
            cmd["inputs"]["observations"][0].update(update)
            with self.assertRaises(DomainError):
                thermal.estimate(cmd)
        for n in (0,25):
            cmd = self.request()
            cmd["inputs"]["observations"] = cmd["inputs"]["observations"][:1]*n
            with self.assertRaises(DomainError):
                thermal.estimate(cmd)


if __name__ == "__main__":
    unittest.main()
