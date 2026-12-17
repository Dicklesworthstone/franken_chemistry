"""Checks from analytic volumes, simultaneous pressure constraints and two-fluid lever rules."""
from copy import deepcopy
from decimal import Decimal
from itertools import product
import json
from math import log
from pathlib import Path
import subprocess
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_compression as replicate
import solvent_density as study
from test_thermal_activity import run_cli
from thermal_entropy import tie_compression
from thermal_estimates import DomainError, R
from thermal_pressure import calorimetry_average, mixture_calorimetry, pressure_calorimetry, pressure_closure, tie_volume

BASE = dict(pair=["A", "B"], molar_mass_g_mol=dict(A=70, B=80), T_K=[290, 300, 310])
STATE = dict(BASE, x_first=.8)
LEVELS = (1, 3, 5)


def grid(volume, mass=72, width=0, levels=LEVELS):
    result = []
    for p in levels:
        values = [1000*mass/volume(p, t) for t in (-10, 0, 10)]
        result.append(dict(pressure_Pa=p*10**6, density_kg_m3=[[d-width, d+width] for d in values]))
    return result


def cp_path(*values):
    return [dict(pressure_Pa=p*10**6, Cp_J_mol_K=c) for p, c in zip(LEVELS, values, strict=True) if c is not None]


def profile(x, width=0):
    def volume(p, dt):
        return 100-p+(1+2*x+4*x*(1-x))*dt**2/600

    return dict(x_first=x, isobars=grid(volume, 80-10*x, width))


def mix(x=.25, width=0):
    return dict(BASE, x_first=x, profiles=[profile(z, width) for z in (0, .5, 1)], initial_Cp_J_mol_K=150)


PURE = [dict(pressure_Pa=p*10**6, values=dict(A=100+2*p, B=80-p)) for p in (1, 5)]


class LiquidPressure(unittest.TestCase):
    def test_cli_absolute_units_and_derivatives_of_same_potential(self):
        rows = grid(lambda p, dt: 100-.5*p+.2*dt+.001*dt**2*(1+p))
        out = run_cli(dict(operation="pressure_calorimetry", inputs=dict(STATE, isobars=rows)))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        for p, row in zip(LEVELS, out["path"], strict=True):
            dv = (p-1)*(100-.25*(p+1))
            self.assertAlmostEqual(row["volume_cm3_mol"], 100-.5*p)
            self.assertAlmostEqual(row["delta_G_J_mol"]["estimate"], dv)
            self.assertAlmostEqual(row["delta_H_J_mol"]["estimate"], dv-60*(p-1))
            self.assertAlmostEqual(row["delta_Cp_J_mol_K"]["estimate"], -.3*(p-1)*(p+3))
            self.assertAlmostEqual(row["dCp_dP_J_mol_K_MPa"]["estimate"], -.6*(1+p))

    def test_all_density_corners_and_midpoint(self):
        rows = grid(lambda p, t: 91-.1*p+.03*t, width=2, levels=(.1, 3.6))
        row = pressure_calorimetry(**STATE, isobars=rows)["path"][-1]
        answers = []
        for combo in product(*(b for r in rows for b in r["density_kg_m3"])):
            cold, mid, hot = [1.75*72000*(1/combo[i]+1/combo[i+3]) for i in range(3)]
            answers.append((mid, mid-15*(hot-cold), -3*(cold-2*mid+hot)))
        for k, values in zip(("delta_G_J_mol", "delta_H_J_mol", "delta_Cp_J_mol_K"),
                             zip(*answers, strict=True), strict=True):
            lo, hi = row[k]["interval"]
            self.assertAlmostEqual(lo, min(values))
            self.assertAlmostEqual(hi, max(values))
            self.assertTrue(lo < row[k]["estimate"] < hi)
        self.assertAlmostEqual(row["delta_Cp_J_mol_K"]["estimate"], 0)

    def test_grid_and_units_refusals(self):
        rows = profile(.5)["isobars"]
        for args in (dict(x_first=True), dict(molar_mass_g_mol=dict(A=80, C=80)),
                     dict(T_K=[300, 300, 300]), dict(T_K=[290, 300, 311]), dict(T_K=[290, 300, float("inf")]),
                     dict(isobars=rows[::-1]), dict(isobars=rows[:1]*2)):
            with self.subTest(args=args), self.assertRaises(DomainError):
                pressure_calorimetry(**dict(STATE, isobars=rows) | args)
        for bad in ([0, 2], [2, 1], [False, 2], [1, float("nan")], [1], [1, 2, 3]):
            rows[0]["density_kg_m3"][0] = bad
            with self.assertRaises(DomainError):
                pressure_calorimetry(**STATE, isobars=rows)

    def test_mixture_interpolates_volume_with_shared_pure_reference(self):
        inputs = mix()
        base = mixture_calorimetry(**inputs)
        self.assertFalse(base["matched"])
        self.assertEqual(base["primary"], "density")
        self.assertAlmostEqual(base["path"][-1]["density"], 142)
        self.assertAlmostEqual(base["path"][-1]["additive"], 144)
        primary = run_cli(dict(operation="mixture_calorimetry", inputs=dict(inputs, pure_Cp_J_mol_K=PURE)))
        self.assertEqual(primary["primary"], "excess")
        last, = primary["path"]
        self.assertEqual(last["pure"], 149)
        self.assertAlmostEqual(last["excess"], 147)
        self.assertEqual(last["density_only_interval"], [last["excess"]]*2)
        self.assertTrue(mixture_calorimetry(**mix(.5))["matched"])

    def test_reverse_components_and_cancel_pure_endpoints(self):
        for x in (0, .125, .5, .75, 1):
            inputs = dict(mix(x, 2), pure_Cp_J_mol_K=PURE)
            end, = mixture_calorimetry(**inputs)["path"]
            if x in (0, 1):
                self.assertEqual(end["density_only_interval"], [end["pure"]]*2)
            else:
                self.assertLess(end["density_only_interval"][0], end["excess"])
                self.assertGreater(end["density_only_interval"][1], end["excess"])
            for row in inputs["profiles"]:
                row["x_first"] = 1-row["x_first"]
            reverse = dict(inputs, x_first=1-x, pair=["B", "A"])
            self.assertEqual(mixture_calorimetry(**reverse)["path"], [end])

    def test_mixture_rejects_unmatched_grids_and_species(self):
        rows = mix()["profiles"]
        bad = deepcopy(rows)
        bad[0]["isobars"][1]["pressure_Pa"] += 1
        for profiles in (bad, rows+rows, rows[1:]+[profile(.3)]):
            with self.assertRaises(DomainError):
                mixture_calorimetry(**dict(mix(), profiles=profiles))
        for pure in (PURE[:1], PURE[:1]*2, [dict(PURE[0], pressure_Pa=3000000), PURE[1]],
                     [PURE[0], dict(PURE[1], values=dict(A=10, C=20))]):
            with self.assertRaises(DomainError):
                mixture_calorimetry(**mix(), pure_Cp_J_mol_K=pure)


class TemperatureAverage(unittest.TestCase):
    def test_quartic_volume_distinguishes_point_and_average(self):
        # Delta G'' gives F = -2 + .06*(T-300)^2. At T=300 it is
        # -2, its triangular average is -1 and the linear average is 0.
        rows = grid(lambda p, dt: 100-p+(dt**2-.005*dt**4)/1200)
        final = [[150+f*t/300]*2 for t, f in zip(BASE["T_K"], (4, -2, 4), strict=True)]
        args = dict(STATE, isobars=rows, initial_Cp_J_mol_K=[[150]*2]*3, final_Cp_J_mol_K=final)
        out = run_cli(dict(operation="calorimetry_average", inputs=args))
        self.assertAlmostEqual(out["weighted_average"]["estimate"], -1)
        self.assertAlmostEqual(out["nominal"]["piecewise_linear_average"][0], 0)
        self.assertAlmostEqual(out["nominal"]["peak_abs_second_derivative_lower_bound"], .12)
        self.assertEqual(out["nominal"]["minimum_overshoot"], 0)

    def test_missing_temperature_or_uncertain_difference(self):
        args = dict(STATE, isobars=grid(lambda p, dt: 100-p), initial_Cp_J_mol_K=[[149, 151]]*3,
                    final_Cp_J_mol_K=[[147, 149]]*3)
        out = calorimetry_average(**args)
        self.assertAlmostEqual(out["nominal"]["minimum_overshoot"], 600/310)
        self.assertEqual(out["independent"]["minimum_overshoot"], 0)
        self.assertEqual(out["independent"]["peak_abs_second_derivative_lower_bound"], 0)
        for bad in ([[147, 149]]*2, [[149, 147]]*3, [[147, False]]*3):
            with self.assertRaises(DomainError):
                calorimetry_average(**dict(args, final_Cp_J_mol_K=bad))


class JointPressure(unittest.TestCase):
    def test_conflicting_shared_slope_even_when_individual_intervals_fit(self):
        rows = grid(lambda p, t: 100)
        # Choose the midpoint T density band for slopes [-1,1] per MPa.
        for row in rows:
            row["density_kg_m3"][1] = [72000/(100+s/6) for s in (1, -1)]
        for cp in (cp_path(150, 151.9, None), cp_path(150, 148.1, None), cp_path(150, None, 150)):
            self.assertIsNotNone(pressure_closure(**STATE, isobars=rows, calorimetry=cp)["independent_fraction"])
        out = pressure_closure(**STATE, isobars=rows, calorimetry=cp_path(150, 151.9, 150))
        self.assertIsNone(out["independent_fraction"])

    def test_bisection_shared_node_and_offset(self):
        rows = grid(lambda p, t: 100)
        rows[1]["density_kg_m3"][1] = [718, 722]
        for density in (719, 721):
            change = 12*(72000/density-100)
            args = dict(STATE, isobars=rows, calorimetry=cp_path(150, None, 150+change))
            out = run_cli(dict(operation="pressure_closure", inputs=args))
            self.assertIsNotNone(out["independent_fraction"], out)
            self.assertAlmostEqual(out["independent_fraction"], .5, places=8)
            self.assertEqual(out["shared_offset_kg_m3"], 0)
            self.assertEqual(out["pressure_errors"][0]["max_shift_J_mol_K"], 0)
            self.assertAlmostEqual(out["pressure_errors"][0]["error_J_mol_K"], -change)

    def test_shared_offset_encloses_actual_calibration_response(self):
        rows = grid(lambda p, dt: 91-.1*p+.1*dt+.001*dt**2, width=1)
        out = pressure_closure(**STATE, isobars=rows, calorimetry=cp_path(150, 150, 150))
        self.assertEqual(out["shared_offset_kg_m3"], 1)
        for shift in (-1, -.2, .1, 1):
            changed = deepcopy(rows)
            for row in changed:
                for band in row["density_kg_m3"]:
                    band[:] = [sum(band)/2+shift]*2
            path = pressure_calorimetry(**STATE, isobars=changed)["path"]
            for r, test in zip(path[1:], out["pressure_errors"], strict=True):
                shift_cp = abs(r["delta_Cp_J_mol_K"]["estimate"]-test["error_J_mol_K"])
                self.assertLessEqual(shift_cp, test["max_shift_J_mol_K"])
                self.assertLess(test["max_shift_J_mol_K"], .1)

    def test_exact_forward_path_with_absolute_cp_roundoff(self):
        rows = [dict(pressure_Pa=p, density_kg_m3=[[d, d] for d in (800, 795, 789)])
                for p in (100000, 1000000, 2000000, 5000000)]
        path = pressure_calorimetry(**STATE, isobars=rows)["path"]
        cp = [dict(pressure_Pa=r["pressure_Pa"], Cp_J_mol_K=150+r["delta_Cp_J_mol_K"]["estimate"]) for r in path]
        self.assertEqual(pressure_closure(**STATE, isobars=rows, calorimetry=cp)["independent_fraction"], 0.)
        cp[-1]["Cp_J_mol_K"] += 1e-9
        self.assertIsNone(pressure_closure(**STATE, isobars=rows, calorimetry=cp)["independent_fraction"])

    def test_pressure_alignment_required(self):
        cp = cp_path(150, 149, 148)
        for values in (cp[1:], cp[:1]*2, [cp[0], dict(cp[1], pressure_Pa=4)], [cp[0], dict(cp[1], Cp_J_mol_K=0)]):
            with self.assertRaises(DomainError):
                pressure_closure(**STATE, isobars=profile(.5)["isobars"], calorimetry=values)


def sample(x, rho):
    return dict(x_first=[x, x], density_kg_m3=[rho, rho])


def vapor(x, y, p):
    return dict(x_first=[x, x], y_first=[y, y], pressure_Pa=[p, p])


TIE = dict(pair=["A", "B"], T_K=300, pressure_Pa=2000000, tie_x_first=[0, 1])
VOLUME = dict(TIE, molar_mass_g_mol=dict(A=40, B=80))
GAS = dict(TIE, volume_span_cm3_mol=100, log_correction_span=.1)


class PhaseTransfer(unittest.TestCase):
    def test_density_lever_rule_uses_mass_fraction(self):
        # M=80-40x, V=80-60x. Neither rho nor 1/rho is affine in x.
        samples = [sample(0, 1000), sample(.5, 1200), sample(1, 2000)]
        result = run_cli(dict(operation="tie_volume", inputs=dict(VOLUME, samples=samples)))
        self.assertEqual(result["status"], "unresolved")
        self.assertEqual(result["extra_half_width_cm3_g"], 0)
        samples[1] = sample(.5, 1000)
        out = tie_volume(**VOLUME, samples=samples)
        self.assertEqual(out["status"], "incompatible")
        self.assertAlmostEqual(out["extra_half_width_cm3_g"], 1/12)
        samples[1]["density_kg_m3"][1] = 1200
        self.assertEqual(tie_volume(**VOLUME, samples=samples)["status"], "unresolved")

    def test_volume_interval_membership_and_reversal(self):
        samples = [sample(.25, 1100), sample(.5, 1150), sample(.75, 1300), sample(.875, 1600)]
        samples[-1]["x_first"] = [.5, .875]
        args = dict(VOLUME, tie_x_first=[.2, .8], samples=samples)
        out = tie_volume(**args)
        self.assertEqual(out["included_indices"], [0, 1, 2])
        for row in samples:
            row["x_first"] = [1-z for z in reversed(row["x_first"])]
        rev = tie_volume(**dict(args, pair=["B", "A"]))
        self.assertEqual(rev["extra_half_width_cm3_g"], out["extra_half_width_cm3_g"])
        self.assertEqual(tie_volume(**dict(args, samples=samples[-2:]))["status"], "insufficient")
        samples[-1]["density_kg_m3"] = [2, 1]
        with self.assertRaises(DomainError):
            tie_volume(**args)

    def test_secants_and_pressure_units(self):
        rows = [vapor(.75, .8, 1000000), vapor(.5, .2, 4000000)]
        out = run_cli(dict(operation="tie_compression", inputs=dict(GAS, vapor=rows)))
        # Pressure distances / mole fraction distances = 1/.25 + 2/.5.
        need = (log(16)-.1)*R*300/8
        self.assertEqual(out["status"], "incompatible")
        self.assertEqual(out["volume_witness"], [0, 1])
        self.assertAlmostEqual(out["minimum_volume_span_cm3_mol"], need)
        self.assertAlmostEqual(out["minimum_log_correction_span"], log(16)-800/(R*300))
        args = dict(GAS, volume_span_cm3_mol=need+1e-6, vapor=rows)
        self.assertEqual(tie_compression(**args)["status"], "unresolved")
        for row in rows:
            for k in ("x_first", "y_first"):
                row[k] = [1-v for v in reversed(row[k])]
        rev = tie_compression(**dict(GAS, pair=["B", "A"], vapor=rows))
        self.assertEqual(rev["volume_witness"], [1, 0])
        self.assertAlmostEqual(rev["minimum_volume_span_cm3_mol"], need)

    def test_common_pressure_and_wider_boxes(self):
        rows = [vapor(.25, .7, 2000000), vapor(.5, .3, 2000000)]
        out = tie_compression(**GAS, vapor=rows)
        self.assertTrue(out["impossible_at_any_volume_span"])
        self.assertIsNone(out["minimum_volume_span_cm3_mol"])
        rows[0]["pressure_Pa"] = [1000000, 2500000]
        rows[0]["x_first"] = [.2, .8]
        rows[0]["y_first"] = [.5, .7]
        case = tie_compression(**GAS, vapor=rows)
        self.assertAlmostEqual(case["minimum_volume_span_cm3_mol"], (log(7/3)-.1)*R*300/5)
        rows[0]["x_first"][1] = 1
        try:
            status = tie_compression(**GAS, vapor=rows)["status"]
        except DomainError as exc:
            self.fail(f"A box touching the endpoint must be excluded cleanly. {exc}")
        self.assertEqual(status, "insufficient")
        rows[0]["y_first"][0] = 0
        with self.assertRaises(DomainError):
            tie_compression(**GAS, vapor=rows)


class ForecastControls(unittest.TestCase):
    def test_cli_incomplete_density_refuses_without_a_partial_forecast(self):
        rows = profile(.5)["isobars"]
        rows[-1]["density_kg_m3"].pop()
        request = dict(operation="pressure_calorimetry", inputs=dict(STATE, isobars=rows))
        cli = Path(__file__).with_name("thermal.py")
        result = subprocess.run([sys.executable, "-IB", "-Werror", str(cli), "-"], input=json.dumps(request),
                                text=True, capture_output=True, timeout=10)
        self.assertEqual(result.returncode, 2, result.stdout+result.stderr)
        out = json.loads(result.stdout)
        self.assertEqual(out["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertIn("density bands", out["fix"])
        self.assertFalse(out["admitted"])
        self.assertNotIn("path", out)

    def test_inclusive_score_strict_comparators_and_complete_coverage(self):
        arms = study.ARMS
        errors = [(True, dict(density=e, additive=Decimal(2), constant=Decimal(4)))
                  for e in map(Decimal, ("-1", "1", "1.0000000001"))]
        result = study.summarize(errors, arms)
        self.assertEqual((result["density"]["hits"], result["density"]["high"]), (2, 2))
        self.assertTrue(study.passes(result, {"a": result}, arms, 3, 2))
        self.assertFalse(study.passes(result, {"a": result}, arms, 3, 3))
        self.assertFalse(study.passes(result, {"a": result}, arms, 4, 2))
        tie = dict(result, constant=result["density"])
        self.assertFalse(study.passes(result, {"a": result, "b": tie}, arms, 3, 2))
        with self.assertRaisesRegex(DomainError, study.INPUTS):
            study.predict({"panels": {}})
        with self.assertRaisesRegex(DomainError, study.SECOND_INPUTS):
            study.second_predict({"panels": {}})

    def test_parser_pressure_units_and_axis_binding(self):
        method = dict(ePropName="Mass density, kg/m3", sMethodName="by calculation")
        prop = {"Property-MethodID": dict(PropertyGroup=dict(VolumetricProp=method)),
                "nPropNumber": 1, "ePresentation": "Direct value, X", "PropPhaseID": dict(ePropPhase="Liquid"),
                "CombinedUncertainty": dict(nCombUncertLevOfConfid=95, nCombUncertAssessNum=1)}
        variables = [dict(VariableID=dict(VariableType=v), nVarNumber=i, VarPhaseID=dict(eVarPhase="Liquid"))
                     for i, v in enumerate((dict(eTemperature="Temperature, K"), dict(ePressure="Pressure, kPa"),
                                            dict(eComponentComposition="Mole fraction")), 1)]
        variables[-1]["VariableID"]["RegNum"] = dict(nOrgNum=2)
        rows = []
        for p, t in product((10, 20), study.TEMPERATURES):
            band = dict(nCombUncertAssessNum=1, nCombExpandUncertValue=Decimal(".5"))
            values = [dict(nVarNumber=i, nVarValue=v) for i, v in enumerate((t, p, Decimal(".7")), 1)]
            rows.append(dict(VariableValue=values, PropertyValue=[
                dict(nPropValue=800+p, nPropNumber=1, CombinedUncertainty=band)]))
        panel = dict(nPureOrMixtureDataNumber=7, Component=[dict(RegNum=dict(nOrgNum=i)) for i in (1, 2)],
                     Property=[prop], Variable=variables, NumValues=rows)
        doc = dict(PureOrMixtureData=[panel])

        def parse():
            return study.density(doc, 7, 2, 1, levels=(10, 20))

        parsed = parse()[Decimal(".7")]
        self.assertEqual(parsed[-1]["pressure_Pa"], 20000)
        self.assertEqual(parsed[0]["density_kg_m3"], [[809.5, 810.5]]*3)
        for obj, key, value in ((method, "sMethodName", "measured"), (panel, "NumValues", rows[:-1]),
                                (panel, "NumValues", rows+rows[:1]), (variables[-1]["VariableID"]["RegNum"], "nOrgNum", 1),
                                (variables[1]["VariableID"]["VariableType"], "ePressure", "Pressure, Pa")):
            original, obj[key] = obj[key], value
            with self.assertRaises(DomainError):
                parse()
            obj[key] = original


class DifferentPublication(unittest.TestCase):
    def test_per_temperature_threshold_and_missing_coordinate(self):
        targets, predictions = {}, {}
        for t in replicate.BATHS:
            rows = predictions[str(t)] = []
            for i, p in product(range(1, 10), study.TARGETS[1:]):
                x = Decimal(i)/10
                targets[x, t, p] = (Decimal(150), Decimal(1))
                rows.append(dict(x_first=float(x), pressure_Pa=p*1000, matched=i in (7, 9),
                                 excess=149, pure=152, density=153, constant=154))
        rows = predictions["293.15"]
        for r in rows[:5]:
            r["excess"] = 151.01
        self.assertTrue(replicate.compare(targets, predictions)["passed"])
        rows[5]["excess"] = 151.01
        out = replicate.compare(targets, predictions)
        self.assertEqual(out["overall"]["excess"]["hits"], 48)
        self.assertFalse(out["passed"])
        self.assertEqual(out["matched"]["excess"]["total"], 12)
        rows[-1] = rows[0]
        with self.assertRaises(DomainError):
            replicate.compare(targets, predictions)

    def test_only_reference_pressure_enters_the_butanol_projection(self):
        method = dict(ePropName="Molar heat capacity at constant pressure, J/K/mol", eMethodName="Flow calorimetry")
        prop = {"Property-MethodID": dict(PropertyGroup=dict(HeatCapacityAndDerivedProp=method)),
                "nPropNumber": 1, "ePresentation": "Direct value, X", "PropPhaseID": dict(ePropPhase="Liquid"),
                "CombinedUncertainty": dict(nCombUncertLevOfConfid=95, nCombUncertAssessNum=1)}
        axes = [dict(eTemperature="Temperature, K"), dict(ePressure="Pressure, kPa"),
                dict(eComponentComposition="Mole fraction")]
        variables = [dict(VariableID=dict(VariableType=v), nVarNumber=i, VarPhaseID=dict(eVarPhase="Liquid"))
                     for i, v in enumerate(axes, 1)]
        variables[-1]["VariableID"]["RegNum"] = dict(nOrgNum=2)
        rows = []
        for t, p, i in product(replicate.BATHS, study.TARGETS, range(1, 10)):
            coord = [dict(nVarNumber=k, nVarValue=v) for k, v in enumerate((t, p, Decimal(i)/10), 1)]
            row = dict(VariableValue=coord)
            if p == 5000:
                u = dict(nCombUncertAssessNum=1, nCombExpandUncertValue=1)
                row["PropertyValue"] = [dict(nPropValue=120+i, nPropNumber=1, CombinedUncertainty=u)]
            rows.append(row)
        group = dict(nPureOrMixtureDataNumber=6, Component=[dict(RegNum=dict(nOrgNum=i)) for i in (2, 1)],
                     Property=[prop], Variable=variables, NumValues=rows)
        doc = dict(PureOrMixtureData=[group])
        base = replicate.panel(doc, 6)
        self.assertEqual(len(base), 18)
        self.assertEqual(base[Decimal(".3"), Decimal("313.15"), 5000], (123, 1))
        variables[-1]["VariableID"]["RegNum"]["nOrgNum"] = 1
        with self.assertRaises(DomainError):
            replicate.panel(doc, 6)
        variables[-1]["VariableID"]["RegNum"]["nOrgNum"] = 2
        group["NumValues"] = rows[1:]
        with self.assertRaises(DomainError):
            replicate.panel(doc, 6)


if __name__ == "__main__":
    unittest.main()
