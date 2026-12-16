"""Controls for the masked lipid comparison and divided-cell diagnostic."""
from hashlib import sha256
from math import log
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lipid_trial as trial
import lipid_score as score
import lipid_route as route
import lipid_window as window
from thermal_estimates import DomainError


def record(ids, name, values, kind, pressure, reverse=False):
    # Synthetic ThermoML records exercise fraction direction and response redaction.
    pure = len(ids) == 1
    phases = [{"ePhase": "Liquid"}, {"ePhase": "Crystal", "RegNum": {"nOrgNum": ids[-1]}}]
    if pure:
        phases.append({"ePhase": "Air at 1 atmosphere"})
    prop = dict(nPropNumber=1, **{"Property-MethodID": dict(PropertyGroup=dict(
        PhaseTransition=dict(ePropName=name, sMethodName=kind)))})
    result = dict(Component=[dict(RegNum=dict(nOrgNum=k)) for k in ids],
                  PhaseID=phases, Property=[prop], NumValues=[])
    for x, y in values:
        result["NumValues"].append(dict(VariableValue=[dict(nVarNumber=1, nVarValue=x)],
                                        PropertyValue=[dict(nPropValue=y, nPropNumber=1)]))
    if not pure:
        var = dict(VariableType=dict(eComponentComposition="Mole fraction"),
                   RegNum=dict(nOrgNum=ids[int(reverse)]))
        result.update(Variable=[dict(nVarNumber=1, VariableID=var, VarPhaseID=dict(eVarPhase="Liquid"))],
                      Constraint=[dict(nConstraintValue=trial.Decimal(str(pressure)),
                                       ConstraintID=dict(ConstraintType=dict(ePressure="Pressure, kPa")))])
    return result


def sources():
    docs = {}
    for doi, (_, pressure, _, names) in trial.SOURCES.items():
        groups = []
        for i in range(1, len(names)+1):
            tm = "Triple point temperature, K" if doi == trial.LIPID else "Normal melting temperature, K"
            groups.extend([record([i], tm, [(0, 300+10*i)], "DSC", pressure),
                           record([i], trial.HEAT, [(0, 5*i)], "DSC", pressure)])
        pairs = [(1, 3), (1, 4), (1, 5), (2, 4)] if doi == trial.LIPID else [(1, 2), (1, 3), (1, 4)]
        for pair in pairs:
            groups.append(record(pair, trial.SLE, [(0, 345), (.2, 331), (.4, 315), (.2, 330)],
                                 "DTA", pressure, reverse=True))
        docs[doi] = dict(Citation=dict(sDOI=doi, abstract="hidden"),
                         Compound=[dict(RegNum=dict(nOrgNum=i), sStandardInChIKey=k+"-test")
                                   for i, k in enumerate(names, 1)],
                         PureOrMixtureData=groups)
    return docs


class Masked(unittest.TestCase):
    def test_projection_forgets_responses_and_order_but_keeps_pure_controls(self):
        docs = sources()
        projected = trial.project(docs)
        masked = score.mask(docs)
        self.assertNotIn("PhaseID", masked[trial.LIPID]["PureOrMixtureData"][0])
        self.assertEqual(projected, trial.project(masked))
        self.assertEqual(projected[trial.LIPID]["curves"][0], dict(pair=[1, 3], x=[.6, .8]))
        self.assertEqual(projected[trial.LIPID]["cards"][0]["h"], 5000)
        docs[trial.LIPID]["PureOrMixtureData"][0]["NumValues"][0]["PropertyValue"][0]["nPropValue"] += 1
        with self.assertRaises(DomainError):
            score.locked(trial.project(docs), sha256(trial.encode(projected)).hexdigest())

    def test_unmatched_conditions_and_nonliquid_composition_refuse(self):
        docs = sources()
        group = docs[trial.LIPID]["PureOrMixtureData"][-1]
        group["Variable"][0]["VarPhaseID"]["eVarPhase"] = "Crystal"
        with self.assertRaises(DomainError):
            trial.project(docs)
        group["Variable"][0]["VarPhaseID"]["eVarPhase"] = "Liquid"
        group["Constraint"][0]["nConstraintValue"] = 95
        with self.assertRaises(DomainError):
            trial.project(docs)

    def test_pressure_variable_and_pressure_constraint_agree(self):
        group = record([2, 4], trial.SLE, [(.7, 310)], "DTA", 100)
        pt = group["NumValues"][0]
        self.assertEqual(trial.conditions(group, pt, 100), .7)
        group["Variable"].append(dict(nVarNumber=2, VariableID=dict(VariableType=dict(ePressure="Pressure, kPa"))))
        pt["VariableValue"].insert(0, dict(nVarNumber=2, nVarValue=100))
        with self.assertRaises(DomainError):
            trial.conditions(group, pt, 100)
        group["Constraint"] = []
        self.assertEqual(trial.conditions(group, pt, 100), .7)

    def test_symmetric_limit_and_entropy_penalty(self):
        card = dict(tm=345., h=19500., sites=11)
        expected = 1/(1/345+trial.melt_window.R*log(2)/19500)
        for model in trial.MODELS:
            point = trial.minimum([card, card], model)
            self.assertAlmostEqual(point["x"], .5)
            self.assertAlmostEqual(point["K"], expected)
        different = [card, dict(card, sites=50)]
        for x in (.2, .5, .8):
            ideal, _ = trial.predict(different, [x, 1-x], "ideal")
            sites, _ = trial.predict(different, [x, 1-x], "sites")
            self.assertLess(sites, ideal)

    def test_repeats_count_and_ambiguous_solid_is_unassigned(self):
        docs = sources()
        doi = next(d for d in docs if d != trial.LIPID)
        forecast = trial.forecast(trial.project(docs))
        rows = docs[doi]["PureOrMixtureData"]
        rows[-1]["PhaseID"].append(dict(ePhase="Crystal", RegNum=dict(nOrgNum=1)))
        pairs, summary = score.observed(rows, forecast["studies"][doi], doi)
        self.assertEqual([summary[k] for k in ("rows", "unique", "pure_endpoints", "labels")], [9, 6, 3, 6])
        self.assertEqual([r[1] for r in pairs[1, 4]], [331, 315, 330])
        with self.assertRaisesRegex(DomainError, "ambiguous nearest"):
            score.check_design(pairs, 4.)

    def test_both_baselines_and_tail_are_required(self):
        def gate(errors, high=8):
            records = [(dict(ideal=300+e, sites=299, linear=292, high=300+high, ideal_last=2, sites_last=2),
                        300, 2) for e in errors]
            return score.summarize(records)["scores"]["ideal"]["passes"]
        self.assertTrue(gate([0, 0, 0, 3, 7]))
        self.assertFalse(gate([0, 0, 0, 4, 4]))
        self.assertFalse(gate([0, 0, 0, 0, 16]))
        self.assertFalse(gate([1, 1, 1, 1, 1], high=1))

    def test_stage_margin_is_signed_and_all_perturbations_are_present(self):
        self.assertAlmostEqual(trial.margin(327.15, 2), 4)
        self.assertAlmostEqual(trial.margin(322.15, 2), -1)
        cards = trial.project(sources())[trial.LIPID]["cards"]
        cases = list(route.scenarios(cards, 4.))
        self.assertEqual(len(cases), 42)
        self.assertEqual({r["relative_dose"] for r in cases}, {.98, 1., 1.02})
        self.assertEqual(len({tuple(r["components"]) for r in cases}), 7)
        for model in trial.MODELS:
            middle = [r for r in cases if r["components"][-1] == 4 and r["relative_dose"] == 1
                      and r["model"] == model]
            self.assertEqual(len(middle), 3)
            self.assertEqual(len({r["K"] for r in middle if r["last"] == 4}), 1)

    def test_division_preserves_moles_and_rejects_an_ambiguous_bath(self):
        a, b = window.divided()["domain_g_per_100g"]
        self.assertAlmostEqual(sum(a+b), 100, places=5)
        self.assertEqual((a[1], b[0]), (0, 0))
        self.assertEqual(a[2], b[2])
        for part, k in [(a, 0), (b, 1)]:
            self.assertAlmostEqual(part[k]/trial.MASS[k]/(part[2]/trial.MASS[3]), 4, places=5)
        cold, warm = [314., 316.], [324., 326.]
        result = window.window(cold, warm, 1.)
        self.assertAlmostEqual(result["setpoint_C"], 46.85)
        self.assertAlmostEqual(result["remaining_margin_K"], 3.)
        with self.assertRaises(DomainError):
            window.window(cold, warm, 4.)


if __name__ == "__main__":
    unittest.main()
