"""Analytic limits, counterexamples and source isolation. No archive access."""
from decimal import Decimal
from math import comb, exp, log
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lipid_physics as physics
import lipid_trial as trial
import liquidus
import thermal
import wax_transfer as wax
from thermal_estimates import DomainError, R


def step(t, h):
    return dict(transition_K=t, transition_J_mol=h)


STEPS = [step(315, 12000), step(305, 8000)]


class Crystals(unittest.TestCase):
    def test_three_branch_inverse_at_both_switches_and_between(self):
        # Choose x from a prescribed temperature. The second component
        # melts below this range and never limits the liquidus.
        for t in [290, 305, 305.001, 311, 314.999, 315, 325]:
            g = 15000*(1-t/330) + max(12000*(1-t/315), 0) + max(8000*(1-t/305), 0)
            x = exp(-g/(R*t))
            for order in ([0, 1], [1, 0]):
                a, b, c, d = ([field[i] for i in order] for field in
                              ([x, 1-x], [330, 220], [15000, 20000], [STEPS, None]))
                out = thermal.estimate(dict(operation="transition_liquidus", inputs=dict(
                    x=a, tm_K=b, fusion_J_mol=c, bracket_K=[150, 400], solid_transitions=d)))
                self.assertAlmostEqual(out["ideal_K"], t, places=9)
                self.assertFalse(out["admitted"])
                self.assertEqual(out["grants"], [])

    def test_disconnected_malformed_and_unordered_paths(self):
        for bad in [[], [None], [STEPS, []], [STEPS[::-1], None], [STEPS*2, None],
                    [[step(330, 1)], None], [[step(300, 0)], None], [step(True, 2), None],
                    [step(300, float("inf")), None], [dict(STEPS[0], extra=3), None]]:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                thermal.crystal.path_forecast([.5, .5], [330, 220], [15000, 20000], [150, 400], solid_transitions=bad)

    def test_one_step_matches_old_equivalent_intercept(self):
        temps, heats = [330, 220], [15000, 20000]
        path = [STEPS[0], None]
        alt = thermal.crystal.second_crystals(temps, heats, path)
        for x in [.1, .6, .99]:
            root = thermal.crystal.path_liquidus([x, 1-x], temps, heats, [100, 400], solid_transitions=path)
            self.assertEqual(round(root, 9), round(max(liquidus.liquidus([x, 1-x], *params, [100, 400])
                                                      for params in (alt, (temps, heats))), 9))

    def test_multistep_curve_checks_endpoint_only_requests_and_inactive_forms(self):
        args = dict(pair=["C"*16, "C"*18], temperatures=[dict(tm_K=330), dict(tm_K=220)],
                    fusion_J_mol=[15000, 20000], target_x=[0, .5, .99, 1], exploratory=True,
                    parameters=dict(subgroups={"CH3": ["1", 1, 1], "CH2": ["1", 1, 1]}, interaction_K={}))
        corrected = thermal.crystal_curve(**args, solid_transitions=[STEPS, None])
        base = thermal.crystal_curve(**args)
        for key in ("ideal_K", "unifac_K"):
            self.assertEqual(corrected[key][0], 220)
            self.assertGreater(corrected[key][1], base[key][1])
            self.assertEqual(corrected[key][2:], base[key][2:])
        with self.assertRaises(DomainError):
            thermal.crystal_curve(**dict(args, target_x=[1]), solid_transitions=[STEPS[::-1], None])

    def test_microscopic_cross_interaction_changes_root_with_identical_pure_phases(self):
        # Exactly counted finite lattice. E = u*N_A*N_B/N. Changing u
        # leaves both pure partition sums and transition paths unchanged.
        n = 96
        card = dict(tm_K=330, fusion_J_mol=15000, pressure_Pa=100000, solid_transitions=STEPS)
        args = dict(pair=["A", "B"], x_first=.5, pressure_Pa=100000, calorimetry=dict(A=card, B=card),
                    temperatures_K=list(range(290, 312)))
        brackets = []
        for u in (0, -.01):
            cells = [dict(counts=[a, n-a], states=[dict(degeneracy=comb(n, a), volume_A3=100*n,
                          energy_eV=u*a*(n-a)/n)]) for a in (0, 47, 48, 49, 96)]
            result = thermal.estimate(dict(operation="liquidus_from_gibbs", inputs=dict(args, cells=cells)))
            lower, upper = result["liquidus_interval_K"]
            entropy = 15000/330+12000/315+8000/305 + R*log(comb(n, n//2))/n
            root = (35000 + u*96485.33212331/4)/entropy
            self.assertTrue(lower < root < upper < 305)
            self.assertIn("calorimetry", result["basis"])
            brackets.append((lower, upper))
        self.assertLess(brackets[1][1], brackets[0][0])
        for extra in [dict(phases={}), dict(pressure_Pa=90000), dict(calorimetry=dict(A=card)),
                      dict(calorimetry=dict(A=card, B=dict(card, solid_transitions=STEPS[::-1])))]:
            with self.assertRaises(DomainError):
                thermal.activity.liquidus_from_gibbs(**(args | extra), cells=cells)


class Necessity(unittest.TestCase):
    def test_positive_heat_bound_contains_extreme_and_interior_cp_values(self):
        # Include high melting intervals spanning the stationary maximum.
        for m0, m1 in [(331, 335), (365, 1800), (1800, 2100)]:
            card = dict(pressure_Pa=100000, tm_K=[m0, m1], fusion_J_mol=[16000, 24000], positive_fusion_to_K=290)
            req = dict(pair=["A", "B"], pressure_Pa=100000, cards=dict(A=card, B=card),
                       temperature_interval_K=[305, 310], x_first_interval=[.4, .7])
            out = thermal.activity.liquid_stability(**req)
            limits = out["component_limits"]
            for i in range(31):
                m = m0+(m1-m0)*i/30
                for t in (305, 309, 310):
                    for h in (16000, 24000):
                        for ratio in (-2, 0, .9999999999):
                            cp = ratio*h/(m-290)
                            g = h*(1-t/m) + cp*((t-m)-t*log(t/m))
                            for key, x in [("A", .4), ("B", .3)]:
                                mu = -g-R*t*log(x)
                                self.assertLessEqual(mu, limits[key]["excess_mu_J_mol_upper"]+1e-8)
                                self.assertLessEqual(mu/(R*t), limits[key]["ln_gamma_upper"]+1e-12)
            for invalid in [dict(positive_fusion_to_K=311), dict(delta_cp_J_mol_K=[0, 1]),
                            dict(pressure_Pa=99999)]:
                with self.assertRaises(DomainError):
                    thermal.activity.liquid_stability(**dict(req, cards=dict(A=card, B=card | invalid)))

    def test_error_floor_needs_both_alternatives_unless_assigned(self):
        def row(a, b, low, high, t):
            return dict(pair=[a, b], pressure_Pa=100000, x_first=[low, high], temperature_K=[t-1, t+1])
        warm = row("A", "B", .35, .45, 330)
        a = row("A", "C", .5, .6, 300)
        b = row("D", "B", .1, .3, 320)

        def error(*observations):
            return thermal.activity.liquidus_transfer(100000, list(observations),
                       error_floor=True)["ideal"]["additional_half_width_K_lower"]
        self.assertEqual(error(warm, a), 0)
        self.assertEqual(error(warm, b, a), 4)
        self.assertEqual(error(b, a, warm), 4)
        self.assertEqual(error(dict(warm, last_solid="A"), a), 14)
        self.assertEqual(error(warm, a, dict(b, x_first=[.1, .36])), 0)


class Sources(unittest.TestCase):
    @staticmethod
    def event(cold, warm, name, center):
        field = {"nPropNumber": 1, "PropPhaseID": dict(ePropPhase=cold),
                 "Property-MethodID": dict(PropertyGroup=dict(PhaseTransition=dict(ePropName=name))),
                 "CombinedUncertainty": dict(nCombUncertLevOfConfid=95)}
        value = dict(nPropNumber=1, nPropValue=Decimal(center),
                     CombinedUncertainty=dict(nCombExpandUncertValue=Decimal(".05")))
        return dict(PhaseID=[dict(ePhase=p) for p in (warm, "Air at 1 atmosphere", cold)],
                    Property=[field], NumValues=[dict(PropertyValue=[value])])

    def test_edge_join_ignores_source_order_and_refuses_missing_or_ambiguous_links(self):
        groups = []
        for cold, warm, t, h in [("A", "Liquid", "330", "15"), ("B", "Crystal A", "315", "12"),
                                 ("C", "Crystal B", "305", "8")]:
            groups.append(self.event("Crystal "+cold, warm, "Triple point temperature, K", t))
            groups.append(self.event("Crystal "+cold, warm, trial.HEAT, h))
        _, steps, bands = physics.pure_path(groups[::-1])
        self.assertEqual(steps, STEPS)
        self.assertEqual(bands["fusion_J_mol"], [14950, 15050])
        for bad in [groups[1:], groups[:2]+groups[4:], groups+groups[2:4], groups[:-1]]:
            with self.assertRaises(DomainError):
                physics.pure_path(bad)

    def test_mass_to_moles_and_masked_pressure(self):
        var = dict(VariableType=dict(eComponentComposition="Mass fraction"), RegNum=dict(nOrgNum=14))
        group = dict(Variable=[dict(nVarNumber=1, VariableID=var, VarPhaseID=dict(eVarPhase="Liquid"))],
                     Constraint=[dict(nConstraintValue=Decimal("101.3"),
                                      ConstraintID=dict(ConstraintType=dict(ePressure="Pressure, kPa")))])
        point = dict(VariableValue=[dict(nVarNumber=1, nVarValue=Decimal(".1"))])
        self.assertEqual(wax.coordinates(group, point, 14), .1)
        args = dict(cards={"14": dict(tm=330, h=15000, sites=36, transitions=STEPS)},
                    conditions=[dict(formula="C7H16", w=.1, wax=14, solvent=8)])
        p, = wax.predict(args)["forecasts"]
        self.assertAlmostEqual(p["x"], 100.205/(100.205+9*506.988))
        self.assertGreater(p["ideal"], p["single_ideal"])
        self.assertNotIn("linear", p)
        for value in ("Mole fraction", "Volume fraction"):
            var["VariableType"]["eComponentComposition"] = value
            with self.assertRaises(DomainError):
                wax.coordinates(group, point, 14)

    def test_wax_pass_criteria_cannot_select_the_better_model_or_drop_misses(self):
        good = dict(ideal=300, single_ideal=304, sites=300, single_sites=304, high=330, linear=250)
        records = [(good, 300)]*13
        for n, passed in [(2, True), (3, False)]:
            trial_records = [(dict(good, ideal=304), 300)]*n + records[n:]
            self.assertEqual(wax.metrics(trial_records, True)["passes"], passed)
        self.assertFalse(wax.metrics([(dict(good, single_ideal=300), 300)], True)["passes"])


if __name__ == "__main__":
    unittest.main()
