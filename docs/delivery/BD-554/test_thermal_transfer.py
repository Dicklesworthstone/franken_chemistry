"""Synthetic solvent transfer controls. No saturation data or literature parameters."""
from copy import deepcopy
from decimal import Decimal, localcontext
from itertools import combinations
import json
from math import inf, log, nextafter, tanh
from pathlib import Path
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import thermal
from thermal_estimates import DomainError


def signal(value, error=0):
    return dict(partial_pressure_Pa=[value, value], ln_correction=[-error, error])


def panel(last=24):
    solutions = {s: dict(solvent=s.upper(), x_solute=[x, x]) for s, x in zip("abc", (.125, .25, .5))}
    vapor = dict(blank_Pa=[4, 7], readings=dict(a=signal(10), b=signal(15), c=signal(last)))
    return dict(solute="S", pressure_Pa=101000, temperature_K=[309.98, 310.02], solutions=solutions, vapor=vapor)


def groups(modified):
    parameters = dict(subgroups={"CH2": ["1", 1, 1], "CH3": ["1", 1, 1], "ACH": ["3", 1, 1]},
                      interaction_K={"1": {"3": 310}, "3": {"1": 0}})
    if modified:
        parameters.update(model="dortmund", interaction_K={"1": {"3": [0, -1, 0]}, "3": {"1": [0, 0, 0]}})
    return dict(counts={"S": {"CH2": 1}, "A": {"CH3": 1}, "B": {"ACH": 1}}, parameters=parameters)


def two():
    return dict(solute="S", pressure_Pa=101000, temperature_K=[309.98, 310.02],
                solutions={s: dict(solvent=s.upper(), x_solute=[.5, .5]) for s in "ab"},
                group_models=[groups(False), groups(True)])


def estimate(args):
    return thermal.estimate(dict(operation="solute_transfer", inputs=args))


class Transfer(unittest.TestCase):
    def cli(self, args, status=0):
        raw = json.dumps(dict(operation="solute_transfer", inputs=args), allow_nan=False)
        run = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"thermal.py"), "-"],
                             input=raw, capture_output=True, text=True, timeout=60)
        self.assertEqual(run.returncode, status, (run.stdout, run.stderr))
        result = json.loads(run.stdout)
        self.assertEqual((result["colour"], result["admitted"], result["grants"]), ("Estimated", False, []))
        return result

    def test_two_precise_predictions_then_readings_dont_change_the_design(self):
        args = two()
        design = self.cli(args)
        self.assertNotIn("panel", design)
        pair, = design["contrasts"]
        self.assertNotIn("measured_ln_fugacity_ratio", pair)
        self.assertEqual(pair["predicted_ln_fugacity_ratio"]["ideal"], [0, 0])
        self.assertGreater(pair["separates_all_below_ln_half_width"], .05)
        args["vapor"] = dict(blank_Pa=[-1, 1], readings=dict(a=signal(100, .05), b=signal(126, .05)))
        actual = self.cli(args)
        self.assertEqual({k: actual["contrasts"][0][k] for k in pair}, pair)
        self.assertEqual([k for k, v in actual["panel"].items() if not v["excluded"]], ["original_UNIFAC"])
        self.assertEqual(actual["panel"]["original_UNIFAC"]["possible_blank_Pa"], [-1, 1])

    def test_asymmetric_interactions_match_direct_formula(self):
        args = two()
        args["temperature_K"] = [310, 310]
        pair, = estimate(args)["contrasts"]
        # Equal radii and areas eliminate the combinatorial term.
        # Only S -> B is nonzero. ln gamma_S(B) = (1-exp(-u))/(2*(1+exp(-u))).
        a = tanh(.5)/2
        bounds = pair["predicted_ln_fugacity_ratio"]
        for model, value in (("ideal", 0), ("original_UNIFAC", -a), ("Dortmund_UNIFAC", a)):
            for endpoint in bounds[model]:
                self.assertAlmostEqual(endpoint, value, delta=2e-15)
        self.assertAlmostEqual(pair["separates_all_below_ln_half_width"], a/4, delta=2e-15)

    def test_every_pair_fits_but_no_single_blank_fits_all_three(self):
        args = panel()
        for omit, blank in zip("abc", (6, 16/3, 5)):
            part = deepcopy(args)
            del part["solutions"][omit], part["vapor"]["readings"][omit]
            low, high = estimate(part)["panel"]["ideal"]["possible_blank_Pa"]
            self.assertTrue(low <= blank <= high)
        result = estimate(args)["panel"]["ideal"]
        self.assertTrue(result["excluded"])
        self.assertIsNone(result["possible_blank_Pa"])
        self.assertEqual(result["conflicting_samples"], list("abc"))
        self.assertAlmostEqual(result["extra_ln_half_width_lower"], log(29/28)/2, delta=2e-16)
        for e in (.01754, .01755):
            for reading in args["vapor"]["readings"].values():
                reading["ln_correction"] = [-e, e]
            self.assertEqual(estimate(args)["panel"]["ideal"]["excluded"], e < log(29/28)/2)

    def test_exact_point_and_one_ulp_miss(self):
        for p in (25, nextafter(25, inf), nextafter(25, 0)):
            row = estimate(panel(p))["panel"]["ideal"]
            self.assertEqual(row["excluded"], p != 25)
            self.assertEqual(row["possible_blank_Pa"], [5, 5] if p == 25 else None)
            self.assertEqual(row["extra_ln_half_width_lower"] > 0, p != 25)

    def test_identical_activity_coefficients_cancel_exactly(self):
        args = panel(25)
        args["vapor"]["blank_Pa"] = [5, 5]
        for pair in estimate(args)["contrasts"]:
            self.assertEqual(pair["measured_ln_gamma_ratio"], [0, 0])

    def test_common_blank_and_directional_corrections_bound_gamma(self):
        args = panel()
        readings = args["vapor"]["readings"]
        readings["a"] = dict(partial_pressure_Pa=[9, 11], ln_correction=[.05, .08])
        readings["b"]["ln_correction"] = [-.07, -.03]
        args["solutions"]["b"]["x_solute"] = [.23, .26]
        pair = estimate(args)["contrasts"][0]
        self.assertEqual((pair["numerator"], pair["denominator"]), ("a", "b"))
        measured = pair["measured_ln_fugacity_ratio"]
        # Ratios increase with the numerator and decrease with the blank.
        low, high = log(2/8)+.05+.03, log(7/11)+.08+.07
        for a, b in zip(measured, (low, high)):
            self.assertAlmostEqual(a, b, delta=5e-16)
        for a, b in zip(pair["measured_ln_gamma_ratio"], (low-log(.125/.23), high-log(.125/.26))):
            self.assertAlmostEqual(a, b, delta=5e-16)

    def test_ideal_contrast_encloses_the_exposed_design_using_decoded_values(self):
        args = two()
        args.pop("group_models")
        for solution in args["solutions"].values():
            solution["x_solute"] = [.0195, .0205]
        pair, = estimate(args)["contrasts"]
        a, b = pair["predicted_ln_fugacity_ratio"]["ideal"]
        with localcontext() as ctx:
            ctx.prec = 90
            exact = (Decimal(.0205)/Decimal(.0195)).ln()
            self.assertLessEqual(Decimal(a), -exact)
            self.assertGreaterEqual(Decimal(b), exact)
            self.assertLess(Decimal(b)-exact, Decimal("1e-17"))
        self.assertNotIn("separates_all_below_ln_half_width", pair)

    def test_parallel_lines_equal_signals_and_all_models_excluded(self):
        args = two()
        args["vapor"] = dict(blank_Pa=[0, 3], readings=dict(a=signal(10), b=signal(10)))
        self.assertEqual(estimate(args)["panel"]["ideal"]["possible_blank_Pa"], [0, 3])
        args["vapor"]["readings"]["b"] = signal(20)
        results = estimate(args)["panel"]
        self.assertTrue(all(v["excluded"] for v in results.values()))
        self.assertAlmostEqual(results["ideal"]["extra_ln_half_width_lower"], log(2)/2)

    def test_ambiguous_models_and_unresolved_design(self):
        args = two()
        args["vapor"] = dict(blank_Pa=[0, 0], readings=dict(a=signal(10, .2), b=signal(10, .2)))
        self.assertTrue(all(not v["excluded"] for v in estimate(args)["panel"].values()))
        args["group_models"][0]["parameters"]["interaction_K"]["1"]["3"] = 0
        self.assertEqual(estimate(args)["contrasts"][0]["separates_all_below_ln_half_width"], 0)

    def test_common_gain_cancels_and_relabeling_reverses_the_contrast(self):
        args = two()
        args["vapor"] = dict(blank_Pa=[0, 2], readings=dict(a=signal(100), b=signal(126)))
        before = estimate(args)
        args["vapor"] = dict(blank_Pa=[0, 10], readings=dict(a=signal(500), b=signal(630)))
        after = estimate(args)
        self.assertEqual(after["contrasts"], before["contrasts"])
        for name, row in before["panel"].items():
            self.assertEqual(row["extra_ln_half_width_lower"], after["panel"][name]["extra_ln_half_width_lower"])
        for rows in (args["solutions"], args["vapor"]["readings"]):
            rows["a"], rows["b"] = rows["b"], rows["a"]
        swapped = estimate(args)
        for key in ("measured_ln_fugacity_ratio", "measured_ln_gamma_ratio"):
            a, b = before["contrasts"][0][key]
            self.assertEqual(swapped["contrasts"][0][key], [-b, -a])

    def test_complete_matched_records_and_signal_floor(self):
        args = panel()
        vapor = args["vapor"]
        for bad in (None, [], dict(vapor, blank_Pa=[-1, 10]), dict(vapor, blank_Pa=[5, 4]),
                    dict(vapor, readings={}), dict(vapor, unknown=1)):
            with self.assertRaises(DomainError):
                estimate(dict(args, vapor=bad))
        for bad in (dict(pressure_Pa=[10, 10]), dict(signal(10), ln_correction=[1, -1]),
                    dict(signal(10), partial_pressure_Pa=[9, True]), dict(signal(10), solvent="B")):
            vapor["readings"]["a"] = bad
            with self.assertRaises(DomainError):
                estimate(args)
        refusal = self.cli(args, 2)
        self.assertEqual(refusal["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertIn("fugacity", refusal["fix"])

    def test_buried_carbon_adds_volume_without_an_extra_interaction_axis(self):
        args = two()
        args["solutions"]["b"]["x_solute"] = [.25, .25]
        for model in args["group_models"]:
            model["counts"] = {"S": {"C": 1, "ACH": 1}, "A": {"ACH": 1}, "B": {"ACH": 2}}
            params = model["parameters"]
            params["subgroups"] = {"C": ["1", .25, 0], "ACH": ["3", 1, 1]}
            params["interaction_K"]["1"]["3"] = params["interaction_K"]["3"]["1"]
        buried = self.cli(args)["contrasts"][0]["predicted_ln_fugacity_ratio"]
        control = deepcopy(args)
        for model in control["group_models"]:
            model["counts"] = {"S": {"ACH": 1}, "A": {"CH3": 1}, "B": {"CH3": 2}}
            model["parameters"]["subgroups"] = {"CH3": ["1", 1, 1], "ACH": ["3", 1.25, 1]}
        expected = estimate(control)["contrasts"][0]["predicted_ln_fugacity_ratio"]
        for name in ("original_UNIFAC", "Dortmund_UNIFAC"):
            for value, reference in zip(buried[name], expected[name]):
                self.assertAlmostEqual(value, reference, delta=1e-12)
        args["group_models"][0]["counts"]["S"] = {"C": 1}
        with self.assertRaisesRegex(DomainError, "missing molecular surface"):
            estimate(args)

    def test_bad_model_inputs_and_names(self):
        args = two()
        bad = groups(False)
        bad["parameters"]["interaction_K"]["3"] = {}
        for change in (dict(group_models=[bad]), dict(group_models=[groups(False)]*2),
                       dict(group_models=[{}]), dict(temperature_K=310), dict(temperature_K=[310, 309]),
                       dict(pressure_Pa=False), dict(pressure_kPa=101), dict(solutions={"a": {}, "b": {}}),
                       dict(solutions={str(i): args["solutions"]["a"] for i in range(17)})):
            with self.assertRaises(DomainError):
                estimate(dict(args, **change))
        for change in (dict(solvent="S"), dict(solvent=" "), dict(temperature_K=[310, 310]),
                       dict(x_solute=[1, 1]), dict(x_solute=[.1, .01])):
            with self.assertRaises(DomainError):
                estimate(dict(args, solutions=dict(args["solutions"], b=dict(args["solutions"]["b"], **change))))


if __name__ == "__main__":
    unittest.main()
