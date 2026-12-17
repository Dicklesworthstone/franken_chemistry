"""Inverse phase equilibrium, source indexing and masked scoring without external data."""
from decimal import Decimal
from fractions import Fraction
from math import exp, log
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_bath as study
import thermal
from thermal_estimates import DomainError, R
from test_thermal_activity import run_cli


def solve(**changes):
    args = dict(pair=["A", "B"], pressure_Pa=101325, T_K=300)
    return thermal.estimate(dict(operation="solute_solubility", inputs=args | changes))


CARD = dict(tm_K=360, fusion_J_mol=22500)
COUNTS = {"A": {"CH2": 2}, "B": {"OH": 2}}
ORIGINAL = dict(subgroups={"CH2": ["1", 1, 1], "OH": ["5", 1, 1]},
                interaction_K={"1": {"5": 235}, "5": {"1": 235}})


class Isothermal(unittest.TestCase):
    def test_ideal_pure_card_with_heat_capacity_and_solid_transition_through_cli(self):
        inputs = dict(pair=["A", "B"], pressure_Pa=101325, T_K=300, delta_cp_J_mol_K=45,
                      solid_transitions=[dict(transition_K=315, transition_J_mol=11000)], **CARD)
        out = run_cli(dict(operation="solute_solubility", inputs=inputs))
        g = 22500*(1-300/360)+45*((300-360)-300*log(300/360))+11000*(1-300/315)
        self.assertAlmostEqual(out["x_first"], exp(-g/(R*300)), places=14)
        self.assertEqual(out["activity_log_slope"], 1)
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        del inputs["T_K"]
        direct = thermal.activity.solute_saturation(**inputs, x_first=out["x_first"], bracket_K=[260, 360])
        self.assertAlmostEqual(direct["saturation_K"], 300)

    def test_reject_metastable_dilute_root_in_favor_of_supported_liquid(self):
        # At the same chemical potential a dilute liquid is locally
        # stable but lies above the tangent to the concentrated branch.
        groups, bulk = thermal.activity.group_models(["A", "B"], COUNTS, ORIGINAL)
        low = .15
        target = log(low)+groups.log_gamma([low, 1-low], 300)[0]
        tm = 1/(1/300+R*target/24000)
        out = solve(counts=COUNTS, parameters=ORIGINAL, tm_K=tm, fusion_J_mol=24000)
        x = out["x_first"]
        self.assertGreater(x, .9)
        self.assertAlmostEqual(log(x)+groups.log_gamma([x, 1-x], 300)[0], target, places=12)

        def solvent_potential(z):
            g = bulk.at(300)([z, 1-z])[0]/(R*300) + z*log(z)+(1-z)*log(1-z)
            return (g-z*target)/(1-z)

        self.assertLess(solvent_potential(x), solvent_potential(low))
        self.assertLessEqual(solvent_potential(x), min(solvent_potential(k/500) for k in range(1, 500)))
        with self.assertRaisesRegex(DomainError, "unstable liquid"):
            solve(counts=COUNTS | {"C": COUNTS["B"]}, parameters=ORIGINAL,
                  reference=dict(solvent="C", x_first=low))

    def test_common_bath_transfer_reversible_and_consistent_with_bulk_derivatives(self):
        counts = {"A": {"ACH": 6}, "B": {"CH2": 4}, "C": {"CH2": 7}}
        params = dict(model="dortmund", subgroups={"ACH": ["3", .8, .6], "CH2": ["1", 1, .7]},
                      interaction_K={"1": {"3": [80, -.12, .0001]}, "3": {"1": [-44, .25, .0003]}})
        args = dict(counts=counts, parameters=params)
        ref = dict(solvent="C", x_first=.2)
        target = solve(**args, reference=ref)
        self.assertEqual(target["model"], "Dortmund_UNIFAC")
        x = target["x_first"]
        self.assertGreater(abs(x-.2), 1e-4)
        inverse = solve(**args, pair=["A", "C"], reference=dict(solvent="B", x_first=x))
        self.assertAlmostEqual(inverse["x_first"], .2, places=12)
        for key, z in (("B", x), ("C", .2)):
            mix = thermal.activity.Mixture(counts=[counts["A"], counts[key]], **params).at(300)

            def gibbs(v, profile=mix):
                return profile([v, 1-v])[0]/(R*300)+v*log(v)+(1-v)*log(1-v)

            step = 1e-5
            mu = gibbs(z)+(1-z)*(gibbs(z+step)-gibbs(z-step))/(2*step)
            self.assertAlmostEqual(mu, target["ln_saturation_activity"], delta=2e-8)

    def test_mixed_solid_references_wrong_identity_and_trace_limits_fail_closed(self):
        ref = dict(solvent="C", x_first=.2)
        self.assertAlmostEqual(solve(reference=ref)["x_first"], .2)
        for case in ({}, CARD | dict(T_K=360), CARD | dict(pressure_Pa=False),
                     CARD | dict(reference=ref), dict(reference=ref, delta_cp_J_mol_K=5),
                     dict(reference=ref, counts=COUNTS, parameters=ORIGINAL),
                     dict(reference=dict(ref, solvent="A")), dict(reference=dict(ref, solvent="B")),
                     dict(reference=dict(ref, x_first=True)), dict(reference=dict(ref, T_K=290)),
                     CARD | dict(delta_cp_J_mol_K=400), CARD | dict(fusion_J_mol=1e8)):
            with self.subTest(case=case), self.assertRaises(DomainError):
                solve(**case)


class CommonBath(unittest.TestCase):
    def test_conflict_across_solvents_at_identical_temperature_and_touching_intervals(self):
        def row(chem, x):
            return dict(solvent=chem, temperature_K=[300, 300], x_solute=x)

        rows = [row("B", [.1, .2]), row("C", [.2, .3]), row("D", [.28, .4])]
        result = run_cli(dict(operation="solute_bath", inputs=dict(solute="A", pressure_Pa=1e5, T_K=300,
                                                                   observations=rows)))
        self.assertEqual(result["maximum_possible_hits_upper_bound"], 2)
        self.assertEqual(result["conflicting_rows"], [2, 0])
        self.assertAlmostEqual(result["potential_gap_lower_J_mol"], R*300*log(.28/.2), places=9)
        self.assertFalse(result["admitted"])
        for sample in rows:
            sample["x_solute"] = [.2, .2]
        result = thermal.activity.solute_bath("A", 1e5, 300, rows)
        self.assertEqual(result["conflicting_rows"], [])
        self.assertEqual(result["maximum_possible_hits_upper_bound"], 3)

    def test_heat_sensitivity_moves_only_in_the_physical_direction(self):
        rows = [dict(solvent=s, temperature_K=[t, t], x_solute=[.2, .2])
                for s, t in (("B", 280), ("C", 315))]
        for h in (None, 0, True):
            with self.assertRaises(DomainError):
                thermal.activity.solute_bath("A", 1e5, 300, rows, heat_upper_J_mol=h)
        result = thermal.activity.solute_bath("A", 1e5, 300, rows, heat_upper_J_mol=18000)
        cold, warm = result["bath_ln_activity_intervals"]
        self.assertAlmostEqual(cold[0], log(.2))
        self.assertAlmostEqual(cold[1], log(.2)+18000/R*(1/280-1/300))
        self.assertAlmostEqual(warm[0], log(.2)+18000/R*(1/315-1/300))
        self.assertAlmostEqual(warm[1], log(.2))

    def test_solubility_order_shared_counterexample_and_independent_padding_axes(self):
        rows = [dict(temperature_K=[290, 291], x_first=[.7, .8]),
                dict(temperature_K=[292, 293], x_first=[.1, .2]),
                dict(temperature_K=[300, 302], x_first=[.3, .4])]
        out = run_cli(dict(operation="solubility_order",
                           inputs=dict(pair=["A", "B"], pressure_Pa=1e5, observations=rows)))
        self.assertEqual(out["conflicting_pairs"], 2)
        self.assertEqual(out["minimum_misses_lower_bound"], 1)
        self.assertEqual(out["temperature_K"]["rows"], [0, 2])
        self.assertEqual(out["x_first"]["rows"], [0, 1])
        self.assertAlmostEqual(out["temperature_K"]["uniform_half_width_lower"], 4.5)
        self.assertAlmostEqual(out["x_first"]["uniform_half_width_lower"], .25)
        rows[0]["temperature_K"] = [290, 300]
        self.assertIsNone(thermal.activity.solubility_order(["A", "B"], 1e5, rows)["x_first"])
        rows[0]["x_first"] = [.8, .7]
        with self.assertRaises(DomainError):
            thermal.activity.solubility_order(["A", "B"], 1e5, rows)


class BathStudy(unittest.TestCase):
    def test_neat_solvents_convert_moles_per_kg_and_bound_both_rounded_endpoints(self):
        rows = study.neat_endpoints("0\t1.00000\n1.0000\t2.00000\n")
        for name, m, mass in (("ethanol", 1, "46.069"), ("heptane", 2, "100.205")):
            x, row = rows[name]
            self.assertEqual(x, m*Fraction(mass)/(1000+m*Fraction(mass)))
            for sign, bound in zip((-1, 1), row["x_first"], strict=True):
                r = (m+sign*Fraction(1, 200000))*Fraction(mass)
                limit = r/(1000+r)+sign*Fraction(1, 1000)
                self.assertGreaterEqual(sign*(Fraction(bound)-limit), 0)
                self.assertAlmostEqual(bound, float(limit), places=15)
            self.assertAlmostEqual(row["temperature_K"][0], 298.035)
            self.assertAlmostEqual(row["temperature_K"][1], 298.265)
        for entry in ("0\t1.00000", "0.1\t1.00000\n1.0000\t2.00000", "1.0000\t2.00000\n0\t1.00000",
                      "0\t1.0\n1.0000\t2.00000", "0\t0.00000\n1.0000\t1.00000"):
            with self.subTest(entry=entry), self.assertRaises(DomainError):
                study.neat_endpoints(entry)

    def test_two_sources_can_force_two_misses_and_one_survives_temperature_stress(self):
        data = [dict(temperature_K=[t, t], x_first=[x, x])
                for t, x in ((300, .3), (300, .5), (305, .1), (310, .4))]
        out = study.order_checks("solvent", data)
        self.assertEqual(out["expanded"]["conflicting_pairs"], 3)
        self.assertEqual(out["expanded"]["minimum_misses_lower_bound"], 2)
        self.assertEqual(out["plus_3_K_each"]["conflicting_pairs"], 1)
        self.assertEqual(out["plus_3_K_each"]["minimum_misses_lower_bound"], 1)

    def test_numbering_uses_a_printed_identity_check_not_fraction_magnitude(self):
        pages = [""]*max(study.PAGES)
        html = {}
        for page, ids in study.PAGES.items():
            pages[page-1] = "25 . 0    0 , 215    0 . 785\n"*len(ids)
        for author, series in study.PANEL.items():
            for k, solvent in series.items():
                fields = dict(compValue=f"(1) solvent [{study.CAS[solvent]}] (2) Naphthalene; [91-20-3]",
                              MeasValue=author+", paper", Table="t/°C Mole Fraction x 1 Mole Fraction x 2 25.0 0.785 0.215")
                html[k] = "".join(f'<span id="MainContentPlaceHolder_lbl_{key}">{v}</span>'
                                  for key, v in fields.items())
        printed = study.printed_rows(pages)
        self.assertEqual(set(printed.values()), {Decimal(".785")})
        self.assertEqual(set(study.compare_numbering(html, printed).values()), {Decimal(".215")})
        with self.assertRaises(DomainError):
            study.compare_numbering(dict(html) | {98: html[94]}, printed)
        with self.assertRaises(DomainError):
            study.compare_numbering(html, printed | {98: Decimal(".215")})
        pages[116] = "25.0 0.215 0.786"
        with self.assertRaises(DomainError):
            study.printed_rows(pages)

    def test_factor_cutoff_refusals_and_repeated_solvent_weights(self):
        observed = {i: Decimal(".3") for i in range(4)}
        rows = {0: dict(x=.36), 1: dict(x=.25), 2: dict(x=.249999), 3: dict(refusal={})}
        result = study.metrics(observed, rows)
        self.assertEqual((result["n"], result["predicted"], result["within_factor_1_20"]), (4, 3, 2))
        panel = dict.fromkeys(study.ROWS, Decimal(".2"))
        forecasts = {k: {s: dict(x=x) for s in study.CAS} for k, x in
                     zip(study.MODELS, (.3, .27, .2), strict=True)}
        forecasts["dortmund"]["hexane"] = dict(x=.4)
        d = study.primary_scores(panel, forecasts)["dortmund"]
        self.assertTrue(d["passed"])
        self.assertAlmostEqual(d["covered_mean_abs_log"], 2*log(2)/16)
        self.assertAlmostEqual(d["equal_solvent_mean_abs_log"], log(2)/12)
        forecasts["dortmund"]["hexane"] = dict(refusal={})
        d = study.primary_scores(panel, forecasts)["dortmund"]
        self.assertFalse(d["passed"])
        self.assertEqual((d["predicted"], d["shared_solvents"]), (14, 11))

    def test_reference_transfer_never_reads_the_target_and_preserves_all_pairs(self):
        inputs = dict(pressure_Pa=1e5, T_K=300, tm_K=350, fusion_J_mol=30000)
        observed = {k: Decimal(k)/1000 for k in study.ROWS}
        guesses = study.transfers(inputs, observed, "ideal")
        self.assertEqual(len(guesses), 74)
        for (i, j), row in guesses.items():
            self.assertNotEqual(i, j)
            self.assertEqual(row["x"], float(observed[i]))
        # Nominal precision and stress rounding must retain trailing zeroes.
        row, = study.windows("Chang", {98: "heptane"}, {98: Decimal(".130")}, True)
        self.assertLessEqual(row["x_solute"][0], Fraction(".1259"))
        self.assertGreaterEqual(row["x_solute"][1], Fraction(".1341"))


if __name__ == "__main__":
    unittest.main()
