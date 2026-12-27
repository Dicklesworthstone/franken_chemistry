"""Graph assignments and direct comparisons with explicit counts. No measured properties."""
import argparse
from copy import deepcopy
from decimal import Decimal, localcontext
from io import StringIO
import json
from math import log, sqrt
from pathlib import Path
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import thermal
import thermal_groups as groups
from thermal_estimates import DomainError
from test_thermal_phase_curve import pure


def butanes():
    return dict(operation="binary_vapor", inputs=dict(
        pair=["straight", "branched"], structures={"straight": "CCCC", "branched": "CC(C)C"},
        T_K=310, x_first=.5, pure_pressure_Pa={"straight": 1500, "branched": 1500},
        parameters=dict(subgroups={"CH3": ["1", 1, 1], "CH2": ["1", 1, 1], "CH": ["1", 1.5, .75]},
                        interaction_K={})))


def symmetric(a=235):
    # 2 units of group 1 in butane, 2 of group 6 in methanol, and
    # 1 of each kind in ethanol. Groups 5 and 6 interact identically.
    return dict(subgroups={"CH3": ["1", .5, .5], "CH2": ["1", .5, .5],
                           "OH": ["5", 1, 1], "CH3OH": ["6", 2, 2]},
                interaction_K={"1": {"5": a, "6": a}, "5": {"1": a, "6": 0}, "6": {"1": a, "5": 0}})


def assignment(formula, heavy, rings=(), modified=False, **matches):
    record = dict(formula=formula, heavy_atoms=heavy, ring_sizes=list(rings))
    return groups._assign(record, dict.fromkeys(groups.PATTERNS, 0) | matches, modified)


class Inventory(unittest.TestCase):
    def test_overlapping_patterns_are_consumed_once(self):
        self.assertEqual(assignment("C3H6O", 4, CH3=2, acetone=1), {"CH3CO": 1, "CH3": 1})
        self.assertEqual(assignment("CH4O", 2, CH3=1, methanol=1), {"CH3OH": 1})
        self.assertEqual(assignment("C8H10", 8, [6], CH3=2, ACH=4, AC=2, ACCH3=2),
                         {"ACCH3": 2, "ACH": 4})
        self.assertEqual(assignment("C10H8", 10, [6, 6], ACH=8, AC=2), {"ACH": 8, "AC": 2})
        self.assertEqual(assignment("CH2O2", 3, HCOOH=1), {"HCOOH": 1})

    def test_parameter_families(self):
        for modified in (False, True):
            result = assignment("C3H8O", 4, modified=modified, CH=1, CH3=2, secondary=1)
            self.assertEqual(result, {"CH": 1, "CH3": 2, "OH (S)" if modified else "OH": 1})
            self.assertEqual(assignment("C6H12", 6, [6], modified, CH2=6),
                             {"CY-CH2" if modified else "CH2": 6})
        with self.assertRaises(DomainError):
            assignment("C2H4O2", 4, modified=True, COOH=1, CH3=1)

    def test_full_formula_and_graph_coverage(self):
        for formula, size, matches in (("C2H6O", 3, dict(CH3=1, CH2=1)), ("C2H4", 2, dict(CH3=2)),
                                       ("C2H6", 3, dict(CH3=2)), ("C2H6O2", 4, dict(CH2=2, primary=2))):
            with self.assertRaises(DomainError):
                assignment(formula, size, **matches)
        with self.assertRaises(DomainError):
            assignment("C8H10", 8, [6], CH3=1, CH2=1, ACH=5, AC=1)

    def test_request_cannot_choose_a_program_or_override_counts(self):
        request = butanes()
        bad = dict(request["inputs"], fchem="untrusted")
        for args in (request["inputs"], bad):
            with self.assertRaisesRegex(DomainError, "expected --fchem"):
                thermal.estimate(dict(request, inputs=args))
        for change in (dict(counts={}), dict(parameters=None), dict(structures={}),
                       dict(structures={"straight": "@arg", "branched": "CC"}),
                       dict(structures={"straight": "--args", "branched": "CC"}),
                       dict(structures={"straight": "CC\n", "branched": "CC"}),
                       dict(structures={"straight": "C"*513, "branched": "CC"})):
            with self.assertRaises(DomainError) as err:
                thermal.estimate(dict(request, inputs=request["inputs"] | change), fchem=HERE/"missing")
            self.assertNotIn("locate", str(err.exception))
        with self.assertRaisesRegex(DomainError, "locate"):
            thermal.estimate(request, fchem=HERE/"missing")

    def test_extra_solvents_and_mixed_model_bindings(self):
        names = groups._species("solute_solubility", dict(
            pair=["S", "B"], cosolvent=dict(solvent="C"), reference=dict(solvent="D")))
        self.assertEqual(names, set("SBCD"))
        with self.assertRaises(DomainError):
            groups._tables("solute_transfer", dict(group_models=[dict(counts={}, parameters=symmetric())]))
        with self.assertRaises(DomainError):
            groups._tables("solute_transfer", dict(group_models=[dict(parameters=symmetric())]*2))
        for op in ("phase_curve", "readout", "melting"):
            with self.assertRaises(DomainError):
                groups._species(op, dict(pair=["A", "B"]))

    def test_incomplete_record_refuses(self):
        for raw in (b"", b"{}", b"[]", b'{"schema":0,"schema":0}', b'{"extra":NaN}'):
            with self.assertRaises(DomainError):
                groups._checked(raw, 0, [])


# The optional suite always calls the real executable. It is also usable on
# an Apple-silicon build independently of the source-only research suite.
def native_cases(binary):
    class Native(unittest.TestCase):
        def run_case(self, op, inputs, counts):
            request = dict(operation=op, inputs=inputs)
            before = deepcopy(request)
            out = thermal.estimate(request, fchem=binary)
            self.assertEqual(request, before)
            mapping = out.pop("structure_basis")
            manual = dict(inputs, counts=counts)
            manual.pop("structures")
            self.assertEqual(out, thermal.estimate(dict(operation=op, inputs=manual)))
            family = "Dortmund_UNIFAC" if inputs["parameters"].get("model") == "dortmund" else "original_UNIFAC"
            self.assertEqual(mapping["counts"][family], counts)
            self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
            return out

        def cli(self, request, status=0):
            run = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"thermal.py"),
                                  "--fchem", str(binary), "-"], check=False, capture_output=True,
                                 input=json.dumps(request), text=True, timeout=180)
            self.assertEqual(run.returncode, status, (run.stdout, run.stderr))
            return thermal.model.mw["document"](StringIO(run.stdout))

        def test_all_six_solvent_inventory_assignments_and_alternate_spellings(self):
            from solvent_trial import SPECIES
            for (_, (name, _, size, expected)), smiles in zip(sorted(SPECIES.items()),
                     ("c1cccc2ccccc12", "CC(=O)C", "CCO", "Cc1ccccc1", "CCCCCCC", "CCCCO"), strict=True):
                record, matches = groups._inspect(binary, smiles)
                self.assertEqual(record["heavy_atoms"], size, name)
                self.assertEqual(groups._assign(record, matches, False), expected, name)
                modified = {"OH (P)" if k == "OH" else k: v for k, v in expected.items()}
                self.assertEqual(groups._assign(record, matches, True), modified, name)
            for variants in (("OCC", "CCO", "C(C)O", "CCO[H]"), ("c1cccc2ccccc12", "C1=CC=C2C=CC=CC2=C1")):
                rows = [groups._inspect(binary, smiles) for smiles in variants]
                self.assertEqual(len({r["molecule"] for r, _ in rows}), 1)
                self.assertTrue(all(matches == rows[0][1] for _, matches in rows))

        def test_isomers_methanol_acids_and_cyclohexane(self):
            for smiles, expected in (
                ("CCCO", {"CH3": 1, "CH2": 2, "OH (P)": 1}), ("CC(C)O", {"CH3": 2, "CH": 1, "OH (S)": 1}),
                ("CO", {"CH3OH": 1}), ("CC(C)(C)CC(C)C", {"CH3": 5, "CH2": 1, "CH": 1, "C": 1}),
                ("C1CCCCC1", {"CY-CH2": 6}), ("Cc1ccc(C)cc1", {"ACH": 4, "ACCH3": 2}),
                ("c1ccc(-c2ccccc2)cc1", {"ACH": 10, "AC": 2})):
                self.assertEqual(groups._assign(*groups._inspect(binary, smiles), True), expected)
            for smiles, expected in (("O=CO", {"HCOOH": 1}), ("CCC(=O)O", {"CH3": 1, "CH2": 1, "COOH": 1}),
                                     ("CC(C)C(=O)O", {"CH3": 2, "CH": 1, "COOH": 1})):
                self.assertEqual(groups._assign(*groups._inspect(binary, smiles), False), expected)

        def test_butane_vapor_independent_gibbs_derivative(self):
            request = butanes()
            out = self.cli(request)
            basis = out["structure_basis"]
            a, b = (basis["molecules"][k] for k in request["inputs"]["pair"])
            self.assertEqual(a["formula"], b["formula"])
            self.assertNotEqual(a["molecule"], b["molecule"])
            counts = {"straight": {"CH3": 2, "CH2": 2}, "branched": {"CH3": 3, "CH": 1}}
            self.assertEqual(basis["counts"]["original_UNIFAC"], counts)
            self.run_case(request["operation"], request["inputs"], counts)

            # All interactions vanish. Differentiate extensive dimensionless
            # mixing G by the amount of one species at fixed partner amount.
            with localcontext() as ctx:
                ctx.prec = 85
                h = Decimal("1e-28")
                r = (Decimal(4), Decimal("4.5"))
                q = (Decimal(4), Decimal("3.75"))

                def total(n):
                    rv = sum(n[i]*r[i] for i in range(2))
                    area = sum(n[i]*q[i] for i in range(2))
                    return sum(n[i]*((n[i]*r[i]/rv).ln()-5*q[i]*(r[i]*area/(q[i]*rv)).ln()) for i in range(2))

                for k, name in enumerate(request["inputs"]["pair"]):
                    change = [h if i == k else Decimal(0) for i in range(2)]
                    mu = (total([1+d for d in change])-total([1-d for d in change]))/(2*h)
                    self.assertAlmostEqual(out["partial_pressure_Pa"][name], float(1500*mu.exp()), delta=1e-7)

        def test_transfer_enclosures_match_manual_in_both_families(self):
            inventory = {"S": "c1cccc2ccccc12", "E": "CCO", "H": "CCCCCCC"}
            args = dict(solute="S", structures=inventory, pressure_Pa=101000, temperature_K=[309.98, 310.02],
                        solutions={k: dict(solvent=k, x_solute=[.0195, .0205]) for k in "EH"})
            models, manual = [], []
            for modified in (False, True):
                oh = "OH (P)" if modified else "OH"
                counts = {"S": {"AC": 2, "ACH": 8}, "E": {"CH3": 1, "CH2": 1, oh: 1}, "H": {"CH3": 2, "CH2": 5}}
                subs = {"AC": ["3", .5, .25], "ACH": ["3", .6, .5], "CH3": ["1", 1, 1],
                        "CH2": ["1", .5, .5], oh: ["5", 1, 1]}
                matrix = {i: {j: [int(i)*20, -.1, 0] if modified else int(i)*15
                              for j in "135" if i != j} for i in "135"}
                params = dict(subgroups=subs, interaction_K=matrix)
                if modified:
                    params["model"] = "dortmund"
                models.append(dict(parameters=params))
                manual.append(dict(parameters=params, counts=counts))
            request = dict(operation="solute_transfer", inputs=dict(args, group_models=models))
            out = self.cli(request)
            mapping = out.pop("structure_basis")
            self.assertEqual(mapping["counts"]["Dortmund_UNIFAC"], manual[1]["counts"])
            args.pop("structures")
            self.assertEqual(out, thermal.estimate(dict(request, inputs=dict(args, group_models=manual))))

        def test_all_binary_and_shared_bath_routes(self):
            names = {"B": "CCCC", "C": "CO"}
            counts = {"B": {"CH3": 2, "CH2": 2}, "C": {"CH3OH": 1}}
            pair = dict(pair=["B", "C"], structures=names, parameters=symmetric(0))
            phase = dict(pair, phases={"B": pure(), "C": pure(2000)}, target_x=[.25, .75])
            self.run_case("group_phase_curve", phase, counts)
            binary = dict(pair, pressure_Pa=101325)
            self.run_case("liquid_properties", dict(binary, T_K=300, x_first=.25), counts)
            card = dict(binary, tm_K=360, fusion_J_mol=22500)
            soluble = self.run_case("solute_solubility", dict(card, T_K=300), counts)
            inverse = self.run_case("solute_saturation", dict(card, x_first=soluble["x_first"],
                                                               bracket_K=[260, 360]), counts)
            self.assertAlmostEqual(inverse["saturation_K"], 300, delta=1e-7)
            names["A"] = "CCO"
            counts["A"] = {"CH3": 1, "CH2": 1, "OH": 1}
            self.run_case("solute_solubility", dict(binary, T_K=300, reference=dict(solvent="A", x_first=.2),
                                                     cosolvent=dict(solvent="A", x_in_solvents=.25)), counts)
            rows = [dict(solvent=k, x_solute=[.18, .22], temperature_K=[300, 300]) for k in ("C", "A", "A")]
            panel = dict(solute="B", structures=names, parameters=symmetric(0), observations=rows, pressure_Pa=101325)
            self.run_case("solute_bath", dict(panel, T_K=300), counts)
            self.run_case("solute_order", panel, counts)

        def test_dortmund_two_solid_phase_boundary_from_smiles(self):
            # CH3 and CH2 on butane together give one unit of R and Q.
            # Methanol supplies exactly one CH3OH group.
            interaction = [55, .06, .00012]
            params = dict(model="dortmund", subgroups={"CH3": ["1", .25, .25], "CH2": ["1", .25, .25],
                                                       "CH3OH": ["6", 1, 1]},
                          interaction_K={"1": {"6": interaction}, "6": {"1": interaction}})
            args = dict(pair=["B", "C"], structures={"B": "CCCC", "C": "CO"}, parameters=params,
                        phases={"B": pure(), "C": pure()}, target_x=[0, .2, .5, .8, 1])
            request = dict(operation="group_phase_curve", inputs=args)
            result = self.cli(request)
            self.assertIn("Dortmund", result["basis"])
            computed = result.pop("structure_basis")["counts"]["Dortmund_UNIFAC"]
            self.assertEqual(computed, {"B": {"CH3": 2, "CH2": 2}, "C": {"CH3OH": 1}})
            args.pop("structures")
            self.assertEqual(result, thermal.estimate(dict(request, inputs=dict(args, counts=computed))))
            for t in result["eutectic"]["temperature_interval_K"]:
                self.assertAlmostEqual(t, 268.93432642918, delta=1e-7)

        def test_bath_and_assay_share_the_same_graph_assignment(self):
            counts = {"B": {"CH3": 2, "CH2": 2}, "C": {"CH3OH": 1}}
            params = dict(subgroups={"CH3": ["1", .25, .25], "CH2": ["1", .25, .25],
                                     "CH3OH": ["6", 1, 1]}, interaction_K={"1": {"6": 80}, "6": {"1": 80}})
            inputs = dict(pair=["B", "C"], structures={"B": "CCCC", "C": "CO"}, parameters=params,
                          molar_mass_g_mol={"B": 58.123, "C": 32.042})
            phases = {"B": pure(), "C": pure()}
            point = dict(inputs, phases=phases, mass_fraction_first=.7075, temperature_K=271)
            self.run_case("phase_partition", point, counts)
            term = [55, .06, .00012]
            params.update(model="dortmund", interaction_K={"1": {"6": term}, "6": {"1": term}})
            fixed = self.run_case("phase_partition", point, counts)
            self.assertEqual(fixed["ideal"]["liquid_mass_fraction"], 1)
            predicted = fixed["group"]["solid_mass_fractions"]["B"]
            self.assertGreater(predicted, .06)
            panel = dict(inputs, scenarios={"base": phases}, mass_fraction_error=.001, temperature_error_K=.15)
            contrast = self.run_case("phase_contrast", dict(panel, mass_fractions_first=[.7075],
                                                            minimum_solid_mass_fraction=.05), counts)
            self.assertEqual(contrast["screens"]["one_liquid"]["best"]["group_solid"], "B")
            chosen = dict(panel, mass_fraction_first=.7075, temperature_K=271,
                          decision_mass_fraction=.04, assay_error=.01)
            out = self.run_case("phase_readout", chosen, counts)
            self.assertTrue(out["resolved"])
            assay = dict(chosen, identified_solid="B", assay_readings=[round(predicted, 3)])
            result = self.run_case("phase_assay", assay, counts)
            self.assertEqual(result["status"], "group_only")
            native = self.cli(dict(operation="phase_assay", inputs=assay))
            proof = native.pop("structure_basis")
            self.assertEqual(proof["counts"]["Dortmund_UNIFAC"], counts)
            self.assertEqual(proof["mass_source"], "explicit_input")
            self.assertEqual(native, result)

        def test_bath_uses_both_native_mass_limits_without_a_point_override(self):
            term = [55, .06, .00012]
            settings = dict(pair=["B", "C"], structures={"B": "CCCC", "C": "CO"},
                            parameters=dict(model="dortmund", subgroups={"CH3": ["1", .25, .25],
                                            "CH2": ["1", .25, .25], "CH3OH": ["6", 1, 1]},
                                            interaction_K={"1": {"6": term}, "6": {"1": term}}))
            phases = {"B": pure(), "C": pure()}
            chosen = dict(mass_fraction_first=.7075, temperature_K=271)
            panel = dict(settings, scenarios={"base": phases}, mass_fraction_error=.001, temperature_error_K=.15)
            readout = dict(panel, **chosen, decision_mass_fraction=.04, assay_error=.01)
            mass = {}
            for label, smiles in settings["structures"].items():
                record, _ = groups._inspect(binary, smiles)
                mass[label] = groups._mass_range(record)
                self.assertLess(mass[label][0], mass[label][1])
            self.assertTrue(mass["B"][0] < 58.123 < mass["B"][1])
            self.assertTrue(mass["C"][0] < 32.042 < mass["C"][1])
            for op, args in (
                ("phase_partition", dict(settings, phases=phases, **chosen)),
                ("phase_inventory", dict(settings, phases=phases, **chosen)),
                ("phase_heat", dict(settings, phases=phases, initial_K=230, final_K=271, batch_g=100,
                                    mass_fraction_first=.7075)),
                ("phase_contrast", dict(panel, mass_fractions_first=[.7075], minimum_solid_mass_fraction=.05)),
                ("phase_readout", readout),
                ("phase_assay", dict(readout, identified_solid="B", assay_readings=[.110, .112])),
            ):
                data = self.cli(dict(operation=op, inputs=args))
                proof = data.pop("structure_basis")
                self.assertEqual(proof["mass_source"], "structure_inspect")
                for label, record in proof["molecules"].items():
                    self.assertEqual(groups._mass_range(record), mass[label])
                manual = dict(args, molar_mass_g_mol=mass, counts={"B": {"CH3": 2, "CH2": 2}, "C": {"CH3OH": 1}})
                manual.pop("structures")
                self.assertEqual(data, thermal.estimate(dict(operation=op, inputs=manual)))
                if op == "phase_assay":
                    self.assertEqual(data["status"], "group_only")
                    self.assertEqual(data["prediction"]["checks_per_model"], 18)
                if op == "phase_heat":
                    self.assertGreater(data["group"]["heat_J"][0], 0)
                    self.assertLess(data["group"]["heat_J"][1], data["ideal"]["heat_J"][0])
                    self.assertEqual(data["initial"]["molar_mass_g_mol"], mass)
                if op in ("phase_partition", "phase_inventory"):
                    lo, hi = data["group"]["solid_mass_fraction_intervals"]["B"]
                    self.assertTrue(lo < .1108925194 < hi)
                    self.assertLess(hi-lo, .001)

        def test_supported_liquid_layers_and_competing_crystal_from_graphs(self):
            from test_phase_layers import tie
            from thermal_estimates import R
            term = [235, 0, 0]
            p = dict(model="dortmund", subgroups={"CH3": ["1", .5, .5], "CH2": ["1", .5, .5],
                                                   "CH3OH": ["6", 2, 2]},
                     interaction_K={"1": {"6": term}, "6": {"1": term}})
            counts = {"B": {"CH3": 2, "CH2": 2}, "C": {"CH3OH": 1}}
            data = dict(pair=["B", "C"], structures={"B": "CCCC", "C": "CO"}, parameters=p,
                        molar_mass_g_mol={"B": 100, "C": 200}, mass_fraction_first=1/3,
                        phases={"B": pure(), "C": pure()}, allow_liquid_split=True)
            warm = self.run_case("phase_heat", dict(data, initial_K=210, final_K=300), counts)
            self.assertEqual(len(warm["group"]["final_liquid"]["layers"]), 2)
            self.assertAlmostEqual(warm["group"]["heat_J_g"][0], 84.148728375, places=8)
            measured = dict(data, initial_K=210, final_K=300, grams={"B": [29.05, 29.07], "C": 16.021})
            measured.pop("molar_mass_g_mol")
            measured.pop("mass_fraction_first")
            actual = self.cli(dict(operation="phase_heat", inputs=measured))
            proof = actual.pop("structure_basis")
            masses = {k: groups._mass_range(v) for k, v in proof["molecules"].items()}
            manual = dict(measured, counts=counts, molar_mass_g_mol=masses)
            manual.pop("structures")
            self.assertEqual(actual, thermal.estimate(dict(operation="phase_heat", inputs=manual)))
            for layer in actual["group"]["final_liquid"]["layers"]:
                lo, hi = layer["liquid_mol"]
                self.assertTrue(.499 < lo < .5 < hi < .501)
            self.assertEqual(actual["final"]["group"]["liquid_g"], actual["batch_g"])
            _, common = tie(300)
            for shift in (0, 50):
                data["phases"]["B"] = pure(4000-200*R*common+shift)
                result = self.run_case("phase_inventory", dict(data, temperature_K=300), counts)
                self.assertEqual(result["group"]["miscibility_gap"]["split_possible"], shift == 0)
                self.assertEqual(result["group"]["liquid_mass_fraction_interval"][1] == 1, shift == 0)

        def test_ternary_layer_test_uses_the_independently_weighed_graph_feed(self):
            counts = {"A": {"CH3": 1, "CH2": 1, "OH": 1}, "B": {"CH3": 2, "CH2": 2}, "C": {"CH3OH": 1}}
            params = dict(subgroups={"CH3": ["1", .5, .5], "CH2": ["1", .5, .5],
                                     "OH": ["5", 1, 1], "CH3OH": ["6", 2, 2]},
                          interaction_K={"1": {"5": 235, "6": 235}, "5": {"1": 235, "6": 0},
                                         "6": {"1": 235, "5": 0}})
            data = dict(pressure_Pa=101325, T_K=300, balance_species="C", parameters=params,
                        structures={"A": "CCO", "B": "CCCC", "C": "CO"},
                        layers=[dict(A=[.019, .021], B=[.14, .17]), dict(A=[.019, .021], B=[.825, .847])])
            combined = dict(data, mole_fractions={"A": .02, "B": .5, "C": .48}, first_layer_mole_share=.5)
            self.assertEqual(self.run_case("liquid_layer_test", combined, counts)["exclusion"], "joint")
            data["grams"] = {"A": .9214, "B": 17.436, "C": 21.7872}
            result = self.cli(dict(operation="liquid_layer_test", inputs=data))
            proof = result.pop("structure_basis")
            self.assertEqual(proof["mass_source"], "structure_inspect")
            self.assertEqual(result["status"], "unresolved")
            masses = {k: groups._mass_range(v) for k, v in proof["molecules"].items()}
            self.assertTrue(all(a < b for a, b in masses.values()))
            manual = dict(data, counts=counts, molar_mass_g_mol=masses)
            manual.pop("structures")
            self.assertEqual(result, thermal.estimate(dict(operation="liquid_layer_test", inputs=manual)))
            data["layers"][1]["D"] = data["layers"][1].pop("B")
            self.assertIn("refusal", self.cli(dict(operation="liquid_layer_test", inputs=data), 2))

        def test_whole_composition_interval_from_the_graph(self):
            counts = {"B": {"CH3": 2, "CH2": 2}, "C": {"CH3OH": 1}}
            term = [55, .06, .00012]
            params = dict(model="dortmund", subgroups={"CH3": ["1", .25, .25], "CH2": ["1", .25, .25],
                                                       "CH3OH": ["6", 1, 1]},
                          interaction_K={"1": {"6": term}, "6": {"1": term}})
            data = dict(pair=["B", "C"], structures={"B": "CCCC", "C": "CO"}, parameters=params,
                        phases={"B": pure(), "C": pure()}, pressure_Pa=100000, temperature_interval_K=[264, 266])
            out = self.run_case("liquid_stability", data, counts)
            self.assertFalse(out["ideal_excluded"])
            self.assertGreater(out["group_stability"]["gap_J_mol_lower"], 62)
            signed = symmetric(-5)
            args = dict(data, parameters=signed, activity_grid=dict(temperature_slices=2, x_slices=4))
            self.assertEqual(self.run_case("liquid_stability", args, counts)["group_stability"]["boxes"], 8)

        def test_cloud_and_both_ternary_tie_line_ends(self):
            names = {"B": "CCCC", "C": "CO"}
            counts = {"B": {"CH3": 2, "CH2": 2}, "C": {"CH3OH": 1}}
            data = dict(pressure_Pa=101325, structures=names, parameters=symmetric())
            cloud = self.run_case("liquid_cloud", dict(data, pair=list(names), x_first=.5, bracket_K=[120, 620]), counts)
            self.assertAlmostEqual(cloud["cloud_K"], -235/log(sqrt(2)/(4-sqrt(2))), delta=1e-6)
            names["A"] = "CCO"
            counts["A"] = {"CH3": 1, "CH2": 1, "OH": 1}
            data["T_K"] = 300
            result = self.run_case("liquid_flash", dict(data, mole_fractions=dict(A=.02, B=.3, C=.68)), counts)
            phases = sorted(result["liquids"], key=lambda p: p["mole_fractions"]["C"])
            self.assertEqual(len(phases), 2)
            for branch, phase in zip(("lower", "upper"), phases):
                args = dict(data, components=["C", "A", "B"], fixed_species="C", branch=branch,
                            mole_fraction=phase["mole_fractions"]["C"])
                result = self.run_case("liquid_tie_line", args, counts)
                for key, expected in phase["mole_fractions"].items():
                    self.assertAlmostEqual(result[branch][key], expected, delta=1e-6)

        def test_wrong_structure_never_falls_back_to_an_ideal_liquid(self):
            request = butanes()
            for smiles in ("CC.O", "[2H]OCC", "[13CH3]CO", "C(=O)[O-]", "C#C", "C1CC1", "COC",
                           "C", "CC(O)CO", "CC(C)(C)O", "CCc1ccccc1", "C(CC)C"):
                request["inputs"]["structures"]["branched"] = smiles
                with self.assertRaises(DomainError) as caught:
                    thermal.estimate(request, fchem=binary)
                self.assertIn("species", caught.exception.detail)
            request["inputs"]["structures"]["branched"] = "C1"
            refused = self.cli(request, 2)
            self.assertEqual(refused["species"], "branched")
            self.assertRegex(refused["refusal"], "^FCHEM-IO-SMILES-")
            self.assertFalse(refused["admitted"])

        def test_unmatched_native_receipts(self):
            argv = ["structure", "inspect", "CCO"]
            for pattern in groups.PATTERNS.values():
                argv.extend(["--count", pattern])
            argv.extend(["--format", "json"])
            raw = subprocess.check_output([str(binary), *argv], timeout=65)
            groups._checked(raw, 0, argv)
            for bad in (argv[:2]+["OCC"]+argv[3:], argv[:-2], argv[1:]):
                with self.assertRaises(DomainError):
                    groups._checked(raw, 0, bad)
            for damage in ("schema", "admitted", "pattern", "count", "claim_class"):
                doc = thermal.model.mw["document"](StringIO(raw.decode()))
                if damage in ("pattern", "count"):
                    doc["payload"]["groups"][-1][damage] = "CC" if damage == "pattern" else -1
                elif damage == "schema":
                    doc["payload"]["schema"] = "other"
                else:
                    doc[damage] = True if damage == "admitted" else "Estimated"
                with self.assertRaises(DomainError):
                    groups._checked(json.dumps(doc).encode(), 0, argv)

    return Native


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--fchem", type=Path, help="also compare the real graph reader with manual inputs")
    args, rest = parser.parse_known_args()
    if args.fchem is not None:
        Native = native_cases(args.fchem.resolve(strict=True))
    unittest.main(argv=[sys.argv[0], *rest])
