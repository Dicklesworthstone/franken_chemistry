"""Independent chemical potential identities and end-to-end activity tests."""
from copy import deepcopy
from io import StringIO
import json
from math import comb, log
from pathlib import Path
import random
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import thermal
from thermal_activity import group_models, group_support
from thermal_estimates import DomainError, R
from test_thermal_phase_curve import branch, pure, request


def run_cli(cmd):
    raw = subprocess.check_output([sys.executable, "-IB", "-Werror", str(HERE/"thermal.py"), "-"],
                                  input=json.dumps(cmd, allow_nan=False), text=True, timeout=10)
    # Require the public reader's finite JSON and unique keys in the response too.
    return thermal.model.mw["document"](StringIO(raw))


def sample(x, lo, hi=None):
    return dict(x_first=x, mixing_G_J_mol=[lo, lo if hi is None else hi])


def liquid(x, **kwargs):
    return dict(operation="liquid_support", inputs=dict(pair=["A", "B"], pressure_Pa=100000,
                                                       T_K=250, x_first=x, **kwargs))


def ideal(x):
    return R*250*(x*log(x)+(1-x)*log(1-x))


def cells(n, *, shift=0):
    # Exact lattice counting, including one state per placement.
    return [dict(counts=[a, n-a], states=[dict(energy_eV=shift*(2*a-n), volume_A3=100*n,
                                              degeneracy=comb(n, a))]) for a in range(n+1)]


def grouped(xs, a=None, b=None):
    req = request(a or pure(), b or pure(2000), xs)
    req.update(operation="group_phase_curve")
    req["inputs"].update(counts={"A": {"CH2": 1}, "B": {"CH3": 1}},
                         parameters=dict(subgroups={k: ["1", 1, 1] for k in ("CH2", "CH3")},
                                         interaction_K={"1": {}}))
    return req


class EutecticContrast(unittest.TestCase):
    @staticmethod
    def request(**changes):
        args = dict(pair=["A", "B"], pressure_Pa=100000, molar_mass_g_mol={"A": 100, "B": 200},
                    low_x_first=[.2, .4], high_x_first=[.6, .75], target_x_first=.5,
                    mass_fraction_error=.01)
        return dict(operation="eutectic_contrast", inputs=args | changes)

    def test_cli_conserves_both_components_at_every_corner(self):
        out = run_cli(self.request())
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertAlmostEqual(out["target"]["mass_fraction_first"], 1/3)
        for case in ("target", "maximin"):
            result = out[case]
            w = result["mass_fraction_first"]
            self.assertAlmostEqual(result["x_first"], 2*w/(1+w))
            for key, switches, pure in (("low_switch", [.2, .4], 1), ("high_switch", [.6, .75], 0)):
                branch = result[key]
                self.assertEqual(branch["last_solid"], "A" if pure else "B")
                fractions = []
                for x in switches:
                    liquid = x/(2-x)
                    for feed in (w-.01, w+.01):
                        # One unit of feed = primary crystal + eutectic liquid.
                        quantity = (feed-liquid)/(pure-liquid)
                        self.assertAlmostEqual(quantity*(1-pure)+(1-quantity)*(1-liquid), 1-feed)
                        fractions.append(quantity)
                lo, hi = branch["primary_mass_fraction"]
                self.assertAlmostEqual(lo, min(fractions))
                self.assertAlmostEqual(hi, max(fractions))
        opt = out["maximin"]
        self.assertAlmostEqual(opt["low_switch"]["primary_mass_fraction"][0],
                               opt["high_switch"]["primary_mass_fraction"][0])
        self.assertGreater(opt["minimum_primary_mass_fraction"], out["target"]["minimum_primary_mass_fraction"])

    def test_species_swap_and_worst_case_optimum(self):
        base = thermal.estimate(self.request())["maximin"]
        reverse = thermal.estimate(self.request(pair=["B", "A"], low_x_first=[.25, .4],
                                                high_x_first=[.6, .8]))["maximin"]
        self.assertAlmostEqual(base["x_first"] + reverse["x_first"], 1)
        self.assertAlmostEqual(base["mass_fraction_first"] + reverse["mass_fraction_first"], 1)
        self.assertAlmostEqual(base["minimum_primary_mass_fraction"], reverse["minimum_primary_mass_fraction"])
        for i in range(1001):
            w = i/1000
            # Closest proposed liquid mass fractions are 1/4 and 3/7.
            floor = min((w-.01-1/4)/(3/4), (3/7-w-.01)/(3/7))
            self.assertLessEqual(floor, base["minimum_primary_mass_fraction"] + 1e-14)

    def test_uncertain_comparison_cannot_mask_a_resolvable_design(self):
        # At +/- 0.125 mass fraction, 0.375 touches 0.25 but 0.5
        # stays strictly between 0.25 and 0.75 throughout the interval.
        result = run_cli(self.request(molar_mass_g_mol={"A": 1, "B": 1},
                                      low_x_first=[.25, .25], high_x_first=[.75, .75],
                                      target_x_first=.375, mass_fraction_error=.125))
        self.assertEqual(result["maximin"]["mass_fraction_first"], .5)
        self.assertAlmostEqual(result["maximin"]["minimum_primary_mass_fraction"], 1/6)
        self.assertEqual(result["target"]["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertNotIn("low_switch", result["target"])
        self.assertNotIn("high_switch", result["target"])

    def test_touching_hypotheses_and_weighing_limits_do_not_resolve_identity(self):
        for change in (dict(low_x_first=[.3, .6]), dict(high_x_first=[.3, .9]),
                       dict(low_x_first=[.4, .3]), dict(target_x_first=.4),
                       dict(mass_fraction_error=.1), dict(mass_fraction_error=True),
                       dict(molar_mass_g_mol={"A": 100, "C": 200}), dict(pressure_Pa=0)):
            with self.subTest(change=change), self.assertRaises(DomainError) as caught:
                thermal.estimate(self.request(**change))
            self.assertIs(caught.exception.detail["admitted"], False)
            self.assertEqual(caught.exception.detail["grants"], [])
        # Exactly touching intervals after weighing uncertainty leave zero signal.
        args = dict(molar_mass_g_mol={"A": 1, "B": 1}, low_x_first=[.25, .25], high_x_first=[.75, .75])
        with self.assertRaisesRegex(DomainError, "weighing precision"):
            thermal.estimate(self.request(**args, mass_fraction_error=.25))
        self.assertAlmostEqual(thermal.estimate(self.request(**args, mass_fraction_error=0))
                               ["maximin"]["minimum_primary_mass_fraction"], 1/3)


class EutecticRequirements(unittest.TestCase):
    @staticmethod
    def probe(qa, qb):
        # At 250 K the Gibbs cost of pure fusion is 1.25*g_ref - 3000.
        # Prescribe independent partial excess costs, allowing a tiny T
        # interval for the rounded logarithms used to construct this input.
        def phase(x, q):
            log_a = log(x)+q*(1-x)**2
            return pure((3000-250*R*log_a)/1.25)
        return dict(operation="eutectic_requirements", inputs=dict(
            pair=["A", "B"], phases=dict(A=phase(.25, qa), B=phase(.75, qb)), pressure_Pa=100000,
            temperature_interval_K=[249.999999, 250.000001], x_first_interval=[.25, .25]))

    def test_recover_interaction_and_swap(self):
        for q in (-.7, 0, .8):
            cmd = self.probe(q, q)
            result = thermal.estimate(cmd)
            self.assertFalse(result["regular_intervals_disjoint"])
            self.assertEqual(result["ideal_excluded"], q != 0)
            for row in result["components"]:
                lo, hi = row["omega_over_RT_interval"]
                self.assertTrue(lo <= q <= hi and hi-lo < 1e-5)
            cmd["inputs"].update(pair=["B", "A"], x_first_interval=[.75, .75])
            self.assertEqual(result["components"], thermal.estimate(cmd)["components"][::-1])

    def test_opposite_and_unequal_same_sign_cli(self):
        for a, b in ((-.6, .2), (-.6, -.2)):
            cmd = self.probe(a, b)
            narrow = run_cli(cmd)
            self.assertFalse(narrow["admitted"] or narrow["grants"] or narrow["pure_reference_conflict"])
            self.assertTrue(narrow["regular_intervals_disjoint"])
            cmd["inputs"].update(x_first_interval=[.15, .5], temperature_interval_K=[230, 270])
            wide = thermal.estimate(cmd)
            self.assertFalse(wide["regular_intervals_disjoint"])
            for before, after in zip(narrow["components"], wide["components"], strict=True):
                a, b = before["omega_over_RT_interval"]
                lo, hi = after["omega_over_RT_interval"]
                self.assertTrue(lo < a < b < hi)

    def test_pure_conflict_and_invalid_observations(self):
        self.assertTrue(thermal.estimate(self.probe(3, 3))["pure_reference_conflict"])
        for change in [dict(pressure_Pa=1), dict(x_first_interval=[0, .5]), dict(x_first_interval=[.3, .2]),
                       dict(temperature_interval_K=[250, 201]), dict(temperature_interval_K=[150, 250])]:
            cmd = self.probe(0, 0)
            cmd["inputs"].update(change)
            with self.assertRaises(DomainError):
                thermal.estimate(cmd)


class LiquidSupport(unittest.TestCase):
    def test_ideal_slope_convergence_and_exchange(self):
        x = .25
        width = 1e6
        for n in [8, 64, 1024]:
            table = [sample(z, ideal(z)) for z in (x+1/n, x, x-1/n)]
            result = thermal.estimate(liquid(x, samples=table))
            a, b = result["components"]
            for point, z in zip((a, b), (x, 1-x), strict=True):
                lo, hi = point["ln_activity_interval"]
                self.assertTrue(lo < log(z) < hi)
                low, high = point["ln_gamma_interval"]
                self.assertTrue(low < 0 < high)
            self.assertLess(hi-lo, width)
            width = hi-lo
            for row in table:
                row["x_first"] = 1-row["x_first"]
            swapped = thermal.estimate(liquid(1-x, samples=table))
            self.assertEqual(swapped["components"][0]["ln_activity_interval"], b["ln_activity_interval"])

    def test_all_relative_bounds_against_linear_programs(self):
        # Solve directly for all sampled ordinates and a supporting slope,
        # without using the production convex-chain or extrapolation logic.
        from scipy.optimize import linprog
        rng = random.Random(451)
        for _ in range(12):
            xs = [i/8 for i in range(1, 8)]
            table = [sample(x, ideal(x)-rng.uniform(0, 500), ideal(x)+rng.uniform(0, 500)) for x in xs]
            j = rng.randrange(1, 8)
            x = j/8
            result = thermal.estimate(liquid(x, samples=table))
            bounds = [(0, 0), *(r["mixing_G_J_mol"] for r in table), (0, 0), (None, None)]
            constraints = []
            for i in range(1, 8):
                row = [0.0]*10
                row[i-1:i+2] = [-1, 2, -1]
                constraints.append(row)
            for i in range(9):
                row = [0.0]*10
                row[j] += 1
                row[i] -= 1
                row[-1] = i/8-x
                constraints.append(row)
            for k, arm in enumerate([1-x, -x]):
                for direction, edge in [(1, 0), (-1, 1)]:
                    cost = [0.0]*10
                    cost[j], cost[-1] = direction, direction*arm
                    opt = linprog(cost, A_ub=constraints, b_ub=[0]*len(constraints), bounds=bounds)
                    self.assertTrue(opt.success)
                    self.assertAlmostEqual(opt.fun*direction/(R*250),
                                           result["components"][k]["ln_activity_interval"][edge], places=10)

    def test_neighboring_lower_limits_tighten_weak_center(self):
        rows = [sample(.25, -400), sample(.5, -2000, 0), sample(.75, -400)]
        result = thermal.estimate(liquid(.5, samples=rows))
        self.assertEqual(result["minimum_mixing_G_J_mol"], -800)
        self.assertEqual(result["slope_interval_J_mol"], [-1600, 1600])

    def test_joint_crystal_exclusion(self):
        # At 250 K each pure form lies 2000 J/mol below pure liquid.
        # A single sample at -1500 permits either pure stability inequality
        # separately but no slope can satisfy both at once.
        phases = dict(A=pure(), B=pure())
        for value, status in [(-1500, "liquid_excluded"), (-2000, "unresolved")]:
            row = thermal.estimate(liquid(.5, samples=[sample(.5, value)], phases=phases))
            self.assertEqual(row["pure_crystals"], status)
            for c in row["components"]:
                self.assertLess(c["ln_activity_interval"][0], c["ln_saturation_interval"][0])
        samples = [sample(x, -2500) for x in (.25, .5, .75)]
        self.assertEqual(thermal.estimate(liquid(.5, samples=samples, phases=phases))["pure_crystals"],
                         "undersaturated")
        phases["A"]["pressure_Pa"] = 1
        with self.assertRaises(DomainError):
            thermal.estimate(liquid(.5, samples=samples, phases=phases))

    def test_cells_asymptotic_ideal_and_energy_zeros(self):
        for n in (8, 32, 128, 512):
            out = thermal.estimate(liquid(.5, cells=cells(n)))
            lo, hi = out["components"][0]["ln_activity_interval"]
            # Exact insertion/removal costs from the factorial ratios.
            self.assertAlmostEqual(lo, -log(comb(n, n//2))/n-.5*log(1+2/n), places=11)
            self.assertAlmostEqual(hi-lo, log(1+2/n), places=11)
            if n <= 32:
                self.assertEqual(out, thermal.estimate(liquid(.5, cells=cells(n, shift=1000000))))
        self.assertLess(abs(hi-log(.5)), .01)
        self.assertLess(abs(lo-log(.5)), .01)

    def test_cell_pressure_work_and_cli(self):
        batch = cells(2)
        batch[1]["states"][0]["volume_A3"] += 25
        cmd = liquid(.5, cells=batch)
        result = run_cli(cmd)
        self.assertFalse(result["admitted"])
        self.assertEqual(result["grants"], [])
        self.assertEqual(result["colour"], "Estimated")
        self.assertAlmostEqual(result["minimum_mixing_G_J_mol"],
                               (25e-30*100000*6.02214076e23-R*250*log(2))/2)

    def test_malformed_and_thermodynamically_inconsistent_inputs(self):
        s = sample(.5, -1)
        for table in [[], [s, s], [sample(.5, 1)], [sample(.5, -2, -3)], [sample(True, 1)],
                      [sample(.25, -2)], [sample(.25, -10), s, sample(.75, -10)]]:
            with self.subTest(table=table), self.assertRaises(DomainError):
                thermal.estimate(liquid(.5, samples=table))
        for batch in [[], cells(3), cells(4)[1:], cells(2)+cells(4), cells(2)+cells(2)]:
            with self.assertRaises(DomainError):
                thermal.estimate(liquid(.5, cells=batch))
        with self.assertRaises(DomainError):
            thermal.estimate(liquid(.5, samples=[s], cells=cells(2)))


class TemperatureSeries(unittest.TestCase):
    @staticmethod
    def series(temps, **options):
        return thermal.estimate(dict(operation="liquidus_from_gibbs",
                                     inputs=dict(pair=["A", "B"], pressure_Pa=100000, x_first=.5,
                                                 phases=dict(A=pure(), B=pure()), temperatures_K=temps, **options)))

    def test_bracket_convergence_from_samples_and_cells(self):
        temps = [230, 260, 262, 262.5, 262.8, 263, 265, 280]
        expected = 12000/(40+R*log(2))
        tables = [[sample(x, ideal(x)*t/250) for x in (.4999, .5, .5001)] for t in temps]
        bounds = self.series(temps, tables=tables)["liquidus_interval_K"]
        self.assertTrue(bounds[0] < expected < bounds[1])
        self.assertEqual(bounds, [262, 262.5])
        result = self.series(temps, cells=cells(256))
        # The finite-cell entropy of mixing is below the bulk limit.
        entropy = log(comb(256, 128))/256
        first_possible = 12000/(40+R*entropy)
        all_slopes = 12000/(40+R*(entropy-.5*log(1+2/256)))
        self.assertTrue(262.5 < first_possible < 262.8 < all_slopes < 263)
        self.assertEqual(result["liquidus_interval_K"], [262.5, 263])
        self.assertEqual(result["pure_crystals"][4], "unresolved")
        self.assertEqual(result["pure_crystals"][-1], "undersaturated")

    def test_refuse_reentrant_missing_and_unbracketed_states(self):
        with self.assertRaisesRegex(DomainError, "driving force"):
            self.series([250, 251], tables=[[sample(x, value) for x in (.4, .5, .6)]
                                           for value in (-3000, -100)])
        for temps, inputs in [([250, 250], dict(cells=cells(8))), ([270, 280], dict(tables=[[]])),
                              ([250, 270], dict(tables=[[], []], cells=cells(4))),
                              ([201, 204], dict(cells=cells(16)))]:
            with self.assertRaises(DomainError):
                self.series(temps, **inputs)


class CommonBath(unittest.TestCase):
    @staticmethod
    def mixture(*, ideal=False):
        args = grouped([.5], b=pure())["inputs"]
        args.pop("target_x")
        if not ideal:
            # Synthetic skewed excess Gibbs surface. The two activities
            # depart from ideality in opposite directions around x = 1/2.
            args["counts"]["B"] = {"COOH": 1}
            args["parameters"]["subgroups"]["COOH"] = ["20", 2, 1]
            args["parameters"]["interaction_K"] = {"1": {"20": -250}, "20": {"1": 75}}
        return dict(args, molar_mass_g_mol={"A": 100, "B": 200})

    def challenge(self, *, ideal=False, **changes):
        data = self.mixture(ideal=ideal)
        phases = data.pop("phases")
        args = dict(data, scenarios={"base": phases}, mass_fraction_error=.001,
                    temperature_error_K=.25, minimum_solid_mass_fraction=.02,
                    mass_fractions_first=[.27, .31, .36])
        return dict(operation="phase_contrast", inputs=args | changes)

    def test_ideal_amounts_match_an_independent_mole_balance_across_all_four_regimes(self):
        inputs = self.mixture(ideal=True)
        cards = [thermal.model.Solid(m, 300, 12000) for m in (100, 200)]
        for t in [240, 270, 330]:
            for w in [.1, .5, .9]:
                args = dict(inputs, temperature_K=t, mass_fraction_first=w)
                out = thermal.estimate(dict(operation="phase_partition", inputs=args))
                _, amount = thermal.model.mw["equilibrium"](cards, [w, 1-w], t)
                for name in ("ideal", "group"):
                    actual = out[name]
                    self.assertAlmostEqual(actual["liquid_mass_fraction"], amount, delta=2e-7)
                    solids = actual["solid_mass_fractions"]
                    self.assertAlmostEqual(amount+sum(solids.values()), 1, delta=2e-7)
                    if amount:
                        x = actual["liquid_x_first"]
                        self.assertAlmostEqual(solids["A"]+amount*x/(2-x), w, delta=2e-7)
                    else:
                        self.assertIsNone(actual["liquid_x_first"])
                        self.assertEqual(solids, {"A": w, "B": 1-w})
        with self.assertRaisesRegex(DomainError, "eutectic"):
            # At coexistence a whole segment of amounts minimizes G.
            t = 1/(1/300 + R*log(2)/12000)
            thermal.activity.phase_partition(**inputs, temperature_K=t, mass_fraction_first=.4)

    def test_common_bath_cli_and_energy_minimum_agree_at_both_errors_and_inside(self):
        out = run_cli(self.challenge())
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        opposite = out["screens"]["opposite"]
        self.assertEqual(opposite["best"]["ideal_solid"], "B")
        self.assertEqual(opposite["best"]["group_solid"], "A")
        self.assertEqual([c["first_solid_model"] for c in opposite["cuts"]], ["ideal"])
        for screen in out["screens"].values():
            design = screen["best"]
            self.assertGreater(design["margin_K"], 0)
            for dw in (-.001, 0, .001):
                for dt in (-.25, 0, .25):
                    args = dict(self.mixture(), mass_fraction_first=design["mass_fraction_first"]+dw,
                                temperature_K=design["setpoint_K"]+dt)
                    check = thermal.activity.phase_partition(**args)
                    for name in ("ideal", "group"):
                        target = design[name+"_solid"]
                        solid = check[name]["solid_mass_fractions"]
                        if target is None:
                            self.assertEqual(check[name]["liquid_mass_fraction"], 1)
                        else:
                            self.assertGreater(solid[target], .02)
                            self.assertEqual(solid[target], sum(solid.values()))

    def test_symmetry_and_unresolved_scenarios_never_get_a_setpoint(self):
        forward = thermal.estimate(self.challenge())
        flip = self.challenge(mass_fractions_first=[.73, .69, .64])
        flip["inputs"]["pair"].reverse()
        reverse = thermal.estimate(flip)
        for name, entry in forward["screens"].items():
            a, b = entry["best"], reverse["screens"][name]["best"]
            self.assertAlmostEqual(a["mass_fraction_first"] + b["mass_fraction_first"], 1)
            for tag in ("setpoint_K", "margin_K"):
                self.assertAlmostEqual(a[tag], b[tag], places=8)
            for tag in ("ideal_solid", "group_solid"):
                self.assertEqual(a[tag], b[tag])
        for cmd in (self.challenge(ideal=True), self.challenge(temperature_error_K=10),
                    self.challenge(minimum_solid_mass_fraction=.9),
                    self.challenge(scenarios={"a": {"A": pure(), "B": pure()},
                                              "b": {"A": pure(4600), "B": pure(4600)}})):
            with self.subTest(inputs=cmd):
                result = thermal.estimate(cmd)
                for key in ("opposite", "one_liquid"):
                    self.assertIsNone(result["screens"][key]["best"])
                    for feed in result["feeds"]:
                        if feed[key]:
                            self.assertFalse(feed[key]["resolved"])
                            self.assertIsNone(feed[key]["setpoint_K"])

    def readout(self, **changes):
        args = self.challenge()["inputs"]
        args.pop("mass_fractions_first")
        args.pop("minimum_solid_mass_fraction")
        args.update(mass_fraction_first=.36, temperature_K=267, decision_mass_fraction=.02, assay_error=.01)
        return dict(operation="phase_readout", inputs=args | changes)

    def test_entered_bath_cli_against_saturation_and_lever_rule(self):
        cmd = self.readout(scenarios={"base": {"A": pure(), "B": pure()},
                                       "second": {"A": pure(4010), "B": pure()}})
        out = run_cli(cmd)
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertEqual((out["solid_model"], out["solid_species"], out["checks_per_model"]), ("group", "A", 18))
        self.assertTrue(out["resolved"])
        self.assertEqual(out["temperature_K"], 267)
        self.assertEqual(out["reading_intervals"]["ideal"], [0, .01])
        # Solve mu_A(liquid) = mu_A(solid) by bisection independently of the
        # total-energy optimizer. 100 and 200 g/mol give w_A = x_A/(2-x_A).
        data = cmd["inputs"]
        models = group_models(data["pair"], data["counts"], data["parameters"])
        solids = []
        for label, g in (("base", 4000), ("second", 4010)):
            expected = []
            for w,t in ((.359, 267.25), (.361, 266.75)):
                drive = (g/200 + 12000*(1/t-1/200))/R
                lo, hi = .3, .6
                for _ in range(36):
                    x = (lo+hi)/2
                    shift = group_support(data["pair"], 100000, t, x, models)[0]
                    if drive + log(x) + shift > 0:
                        hi = x
                    else:
                        lo = x
                dissolved = x/(2-x)
                expected.append((w-dissolved)/(1-dissolved))
            for a,b in zip(expected, out["solid_mass_fraction_by_scenario"][label], strict=True):
                self.assertAlmostEqual(a, b, delta=2e-7)
            solids.extend(expected)
        low, high = out["reading_intervals"]["group"]
        self.assertAlmostEqual(low, min(solids)-.01, delta=2e-7)
        self.assertAlmostEqual(high, max(solids)+.01, delta=2e-7)
        # Move close enough to the hot boundary to make it limiting. Removing
        # 2% solid would leave an indicated reading of only 1% at worst.
        # The reported margin must instead exhaust the driving force after
        # removing 3% from the lean end of the feed.
        hot = thermal.estimate(self.readout(temperature_K=269))
        self.assertTrue(hot["resolved"])
        limit = 269 + .25 + hot["margin_K"]
        x = (.359-.03)/(.359-.03+.641/2)
        shift = group_support(data["pair"], 100000, limit, x, models)[0]
        self.assertAlmostEqual(12000*(1/limit-1/300)/R + log(x) + shift, 0, delta=1e-8)

    def test_assay_cutoff_is_fixed_and_touching_is_unresolved(self):
        for cutoff, error, expected in ((.02, .019, True), (.02, .02, False), (.02, .03, False),
                                        (.05, .005, True), (.05, .01, False), (.07, 0, False), (.9, .9, False)):
            with self.subTest(cutoff=cutoff, error=error):
                result = thermal.estimate(self.readout(decision_mass_fraction=cutoff, assay_error=error))
                self.assertIs(result["resolved"], expected)
                self.assertIs(result["margin_K"] is not None, expected)
                least = result["solid_mass_fraction_by_scenario"]["base"][0]
                self.assertEqual(result["estimated_bands_disjoint"], 2*error < least)
                self.assertEqual(result["estimated_band_contact_error"], least/2)
                self.assertAlmostEqual(result["estimated_assay_error_limit_exclusive"],
                                       max(0, min(cutoff, least-cutoff)))
        # Even when the blank and solid bands are disjoint, the solid could
        # read exactly at the fixed cutoff.
        result = thermal.estimate(self.readout(decision_mass_fraction=least, assay_error=0))
        self.assertFalse(result["resolved"])
        contact = thermal.estimate(self.readout(assay_error=least/2))
        self.assertFalse(contact["estimated_bands_disjoint"])
        self.assertFalse(contact["resolved"])

    def test_assay_swap_and_unusable_settings(self):
        forward = thermal.estimate(self.readout())
        cmd = self.readout(mass_fraction_first=.64)
        cmd["inputs"]["pair"].reverse()
        reverse = thermal.estimate(cmd)
        self.assertTrue(reverse["resolved"])
        self.assertEqual(reverse["solid_species"], "A")
        self.assertAlmostEqual(reverse["margin_K"], forward["margin_K"], places=7)
        for a,b in zip(forward["reading_intervals"]["group"], reverse["reading_intervals"]["group"], strict=True):
            self.assertAlmostEqual(a, b, delta=2e-7)
        # No substitution of a better midpoint, smaller error or different scenario.
        for changes in (dict(temperature_K=265), dict(temperature_K=280), dict(temperature_error_K=4)):
            with self.subTest(changes=changes), self.assertRaisesRegex(DomainError, "no common liquid versus solid"):
                thermal.estimate(self.readout(**changes))
        for changes in (dict(temperature_K=True), dict(assay_error=-.1), dict(assay_error=float("nan")),
                        dict(decision_mass_fraction=0), dict(mass_fraction_first=.001),
                        dict(scenarios={"a": {"A": pure(), "B": pure()},
                                        "b": {"A": pure(4600), "B": pure(4600)}})):
            with self.subTest(changes=changes), self.assertRaises(DomainError):
                thermal.estimate(self.readout(**changes))

    def assay(self, readings, solid=None, **changes):
        data = self.readout()["inputs"]
        data.update(assay_readings=readings, identified_solid=solid)
        return dict(operation="phase_assay", inputs=data | changes)

    def test_assay_inverts_actual_readings_and_tracks_the_solid_on_swap(self):
        cmd = self.assay([.05, .07], "A")
        out = run_cli(cmd)
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertEqual(out["status"], "group_only")
        self.assertEqual(out["compatible_scenarios"], {"ideal": [], "group": ["base"]})
        # Two closed intervals touch at 0.06. Calculate x_A by independently
        # subtracting six grams of A from a 100 g sample, then apply mu_l=mu_s.
        low = (35.9-6)/(35.9-6+64.1/2)
        high = (36.1-6)/(36.1-6+63.9/2)
        expected = [(low, high), (-12000*(1/266.75-1/300)/R - log(high),
                                  -12000*(1/267.25-1/300)/R - log(low))]
        swapped = self.assay([.07, .05], "A", mass_fraction_first=.64)
        swapped["inputs"]["pair"].reverse()
        for result in (out, thermal.estimate(swapped)):
            self.assertLessEqual(result["assay_interval"][0], .06)
            self.assertGreaterEqual(result["assay_interval"][1], .06)
            inv = result["inversion"]
            bounds = inv["required_by_scenario"]["base"]
            self.assertFalse(bounds["includes_ideal"])
            actual = (inv["liquid_mole_fraction"], bounds["ln_gamma_interval"])
            for interval, values in zip(actual, expected, strict=True):
                for a,b in zip(interval, values, strict=True):
                    self.assertAlmostEqual(a, b, places=12)

    def test_assay_does_not_pool_disconnected_cards_or_force_a_winner(self):
        options = dict(mass_fraction_error=.0001, temperature_error_K=.03, assay_error=.0005,
                       scenarios={"a": {"A": pure(), "B": pure()}, "b": {"A": pure(3950), "B": pure()}})
        gap = thermal.estimate(self.assay([.05], "A", **options))
        # 5% falls inside the combined span but outside both individual cards.
        hull = gap["prediction"]["reading_intervals"]["group"]
        self.assertLess(hull[0], .05)
        self.assertGreater(hull[1], .05)
        self.assertEqual(gap["status"], "neither")
        self.assertEqual(gap["compatible_scenarios"], {"ideal": [], "group": []})
        self.assertIsNotNone(gap["inversion"])
        self.assertEqual(thermal.estimate(self.assay([.06], **options))["compatible_scenarios"]["group"], ["a"])
        self.assertEqual(thermal.estimate(self.assay([.042], **options))["compatible_scenarios"]["group"], ["b"])
        conflict = thermal.estimate(self.assay([.042, .06], **options))
        self.assertEqual(conflict["status"], "inconsistent_observations")
        self.assertIsNone(conflict["assay_interval"])
        for values, label, error, expected in [
                ([0], None, .01, "ideal_only"), ([.03], None, .03, "both"),
                ([.03], "A", .03, "group_only"), ([.06], None, .01, "group_only"),
                ([0], "A", 0, "inconsistent_observations")]:
            result = thermal.estimate(self.assay(values, label, assay_error=error))
            self.assertEqual(result["status"], expected)
            self.assertIsNone(result["inversion"])

    def test_assay_rejects_unknown_crystals_and_does_not_clamp_exhaustion(self):
        wrong = thermal.estimate(self.assay([.06], "B"))
        self.assertEqual(wrong["status"], "neither")
        self.assertEqual(wrong["inversion"]["species"], "B")
        none_left = thermal.estimate(self.assay([.36], "A"))
        self.assertEqual(none_left["status"], "neither")
        self.assertIn("exhaustion", none_left["inversion"]["unresolved"])
        for values in [[], [True], [.2]*65, [float("nan")], [-.01], [1.01], ".03"]:
            with self.subTest(values=values), self.assertRaises(DomainError):
                thermal.estimate(self.assay(values))
        with self.assertRaises(DomainError):
            thermal.estimate(self.assay([.06], "unknown"))

    def test_whole_weighing_band_and_detection_mass_enter_the_correct_branch(self):
        args = self.challenge(ideal=True, mass_fractions_first=[.1, .5, .9], minimum_solid_mass_fraction=.05,
                              mass_fraction_error=.01)
        result = thermal.estimate(args)
        for state in result["feeds"]:
            w = state["mass_fraction_first"]
            limits = state["limits"]["ideal"]
            # Two identical melting points. Take the worst end of the
            # balance error and remove the requested grams before conversion.
            first = w > 1/3
            x = ((w-.01-.05)/(w-.01-.05+(1-w+.01)/2) if first else
                 ((1-w-.01-.05)/2)/((1-w-.01-.05)/2+w+.01))
            expected = 1/(1/300 - R*log(x)/12000)
            self.assertAlmostEqual(limits["first_below_K" if first else "second_below_K"], expected)
            self.assertIsNone(limits["second_below_K" if first else "first_below_K"])
            self.assertLess(expected, limits["liquid_above_K"])
        # The sparse screen above contains no common exclusion point.
        self.assertEqual(result["screens"]["opposite"]["cuts"], [])
        args["inputs"]["mass_fractions_first"].append(1/3)
        self.assertEqual(len(thermal.estimate(args)["screens"]["opposite"]["cuts"]), 2)

    def test_invalid_pressure_basis_identity_and_ambiguous_phase_amounts(self):
        for changes in (dict(scenarios={}), dict(mass_fraction_error=True), dict(temperature_error_K=-1),
                        dict(minimum_solid_mass_fraction=1), dict(mass_fractions_first=[.001]),
                        dict(mass_fractions_first=[.4,.4]), dict(mass_fractions_first=[40]),
                        dict(molar_mass_g_mol={"A":100,"C":100}),
                        dict(scenarios={"a":{"A":pure(),"B":pure()},
                                        "b":{k:dict(pure(), pressure_Pa=100) for k in "AB"}})):
            with self.subTest(change=changes), self.assertRaises(DomainError):
                thermal.estimate(self.challenge(**changes))
        args = self.mixture()
        args["phases"]["A"]["liquid"]["g_ref_J_mol"] = [3999, 4001]
        with self.assertRaisesRegex(DomainError, "point Gibbs"):
            thermal.activity.phase_partition(**args, mass_fraction_first=.45, temperature_K=280)


class GroupCurve(unittest.TestCase):
    def test_uncertain_references_cover_corner_roots(self):
        a = pure()
        a["liquid"]["g_ref_J_mol"] = [3700, 4200]
        xs = [.2, .4, .9]
        bounds = thermal.estimate(grouped(xs, a=a))
        for g in (3700, 3900, 4200):
            check = thermal.estimate(grouped(xs, a=pure(g)))
            for name, (lo, hi) in bounds["eutectic"].items():
                self.assertTrue(lo <= check["eutectic"][name][0] <= hi)
            for pt, actual in zip(bounds["points"], check["points"], strict=True):
                lo, hi = pt["liquidus_interval_K"]
                self.assertTrue(lo <= actual["liquidus_interval_K"][0] <= hi)

    def test_identical_groups_reproduce_ideal_with_polymorphs(self):
        a = pure()
        a["crystals"]["beta"] = branch(1400, 5400)
        xs = [0, .1, .45, .8, 1]
        expected = thermal.estimate(request(a, pure(2000), xs))
        actual = thermal.estimate(grouped(xs, a))
        for p, q in zip(actual["points"], expected["points"], strict=True):
            self.assertEqual(p["possible_last_solids"], q["possible_last_solids"])
            self.assertAlmostEqual(p["liquidus_interval_K"][0], q["liquidus_interval_K"][0], places=9)
        for key, bounds in actual["eutectic"].items():
            for v, w in zip(bounds, expected["eutectic"][key], strict=True):
                self.assertAlmostEqual(v, w, places=9)

    def test_asymmetric_group_surface_and_swapped_names(self):
        cmd = grouped([.25, .75])
        args = cmd["inputs"]
        args["counts"]["B"] = {"COOH": 1}
        args["parameters"]["subgroups"]["COOH"] = ["20", 1.2, 1.3]
        args["parameters"]["interaction_K"] = {"1": {"20": 20}, "20": {"1": -90}}
        models = group_models(args["pair"], args["counts"], args["parameters"])
        gamma = group_support(args["pair"], 100000, 250, .25, models)
        ge = models[1].at(250)
        h = 1e-5
        slope = (ge([.25+h, .75-h])[0]-ge([.25-h, .75+h])[0])/(2*h)
        self.assertAlmostEqual((gamma[0]-gamma[1])*250*R, slope, places=6)
        forward = thermal.estimate(cmd)
        args["pair"].reverse()
        reverse = thermal.estimate(cmd)
        for p, q in zip(forward["points"], reversed(reverse["points"]), strict=True):
            self.assertAlmostEqual(p["liquidus_interval_K"][0], q["liquidus_interval_K"][1], places=8)
        self.assertAlmostEqual(forward["eutectic"]["x_first_interval"][0] +
                               reverse["eutectic"]["x_first_interval"][1], 1, places=10)

    def test_invalid_counts_and_interactions(self):
        cmd = grouped([.5])
        for counts in [{"A": {}}, {"A": {"CH2": True}, "B": {"CH3": 1}},
                       {"A": {"XYZ": 2}, "B": {"CH3": 1}}, {"A": {"OH": 1}, "B": {"CH3": 1}}]:
            copy = deepcopy(cmd)
            copy["inputs"]["counts"] = counts
            with self.assertRaises(DomainError):
                thermal.estimate(copy)


if __name__ == "__main__":
    unittest.main()
