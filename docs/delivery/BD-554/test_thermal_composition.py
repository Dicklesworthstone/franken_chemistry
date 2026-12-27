"""Composition checks on synthetic liquid and pure-crystal data. No external inputs."""
from copy import deepcopy
from decimal import Decimal, localcontext
from fractions import Fraction
import json
import math
from pathlib import Path
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import thermal
import thermal_estimates as model


def part(lo, hi, light, heavy=None):
    return dict(grams=[lo, hi], molar_mass_g_mol=[light, light if heavy is None else heavy])


def mixture(assay=None):
    result = dict(total_g=10, ingredients={"A": part(1, 8, 2), "B": part(0, 6, 1), "C": part(0, 6, 4)})
    if assay is not None:
        result["total_mol"] = assay
    return result


def request(composition):
    # G_liquid - G_alpha = 12000 - 40 T.
    data = dict(pressure_Pa=101325, grid_K=[250, 350],
                liquid=dict(g_ref_J_mol=[2000, 2000], h_J_mol=[[12000, 12000]] * 2),
                crystals={"alpha": dict(g_ref_J_mol=[0, 0], h_J_mol=[[0, 0]] * 2)})
    return dict(operation="phase_composition",
                inputs=dict(smiles="A", phase_data=data, temperatures_K=[250, 300, 325], composition=composition))


class LiquidComposition(unittest.TestCase):
    def refused(self, mixture):
        with self.assertRaises(model.DomainError) as error:
            thermal.estimate(request(mixture))
        result = error.exception.detail
        self.assertEqual(result["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertTrue(result["fix"])
        self.assertIs(result["admitted"], False)
        self.assertEqual(result["grants"], [])

    def limits(self, composition, grams, bounds):
        report = thermal.estimate(request(composition))["composition"]
        self.assertEqual(report["target_grams_interval"], grams)
        low, high = report["mole_fraction_interval"]
        self.assertLessEqual(low, bounds[0])
        self.assertGreaterEqual(high, bounds[1])
        self.assertGreater(math.nextafter(low, math.inf), bounds[0])
        self.assertLess(math.nextafter(high, -math.inf), bounds[1])

    def test_mass_and_mole_give_opposite_requirements(self):
        feed = dict(total_g=100, ingredients={"A": part(50, 50, 100), "B": part(50, 50, 50)})
        self.limits(feed, [50, 50], [Fraction(1, 3)] * 2)
        by_mass = thermal.estimate(request(feed))
        by_moles = thermal.estimate(request(dict(mole_fraction=[0.5, 0.5])))
        self.assertEqual(by_mass["points"][0]["required_gamma"], "above_one")
        self.assertEqual(by_moles["points"][0]["required_gamma"], "below_one")
        self.assertTrue(by_mass["points"][-1]["above_pure_liquid"])
        self.assertEqual(by_mass["points"][-1]["possible_solids"], ["alpha"])
        self.assertEqual(by_mass["colour"], "Estimated")
        self.assertIs(by_mass["admitted"], False)
        self.assertEqual(by_mass["grants"], [])

    def test_total_moles_exclude_both_mass_endpoints(self):
        # At most 8 mol: saturate the B allowance, fill A next. C must then be absent.
        self.limits(mixture([8, 8]), [4, 4], [Fraction(1, 4)] * 2)
        self.refused(mixture([math.nextafter(8, math.inf), 9]))
        self.limits(mixture([4, 4]), [3, 6], [Fraction(3, 8), Fraction(3, 4)])
        self.limits(mixture(), [1, 8], [Fraction(2, 29), Fraction(8, 9)])

    def test_joint_assay_constrains_molar_mass_too(self):
        feed = mixture([4, 4])
        feed["ingredients"]["A"] = part(1, 8, 2, 4)
        # At 8 g A, C accounts for at least 0.5 mol. The assay caps A at 3.5 mol.
        self.limits(feed, [2, 8], [Fraction(1, 8), Fraction(7, 8)])
        before = deepcopy(feed)
        result = thermal.estimate(request(feed))
        self.assertEqual(before, feed)
        feed["ingredients"] = dict(reversed(list(feed["ingredients"].items())))
        self.assertEqual(result, thermal.estimate(request(feed)))
        feed["total_mol"].clear()
        self.assertEqual(result["composition"]["total_mol"], [4, 4])

    def test_parallel_constraints_and_one_component(self):
        feed = dict(total_g=6, ingredients={"A": part(0, 6, 3), "B": part(1, 4, 3)})
        self.limits(dict(feed, total_mol=[2, 2]), [2, 5], [Fraction(1, 3), Fraction(5, 6)])
        self.refused(dict(feed, total_mol=[0, 1]))
        self.refused(dict(feed, total_mol=[3, 4]))
        feed["ingredients"].pop("B")
        self.limits(feed, [6, 6], [1, 1])
        self.refused(dict(feed, total_mol=[3, 4]))
        row = thermal.estimate(request(feed))["points"][1]
        self.assertEqual(row["ln_gamma_interval"], [0, 0])
        self.assertEqual(row["required_gamma"], "unresolved")

    def test_exact_decimal_total_distinguishes_equal_mass_isomers(self):
        # Two isomers. Identities and masses remain separate despite the shared molar mass.
        acid, ester = "CCC(=O)O", "COC(C)=O"
        feed = dict(total_g=0.3, ingredients={acid: part(0.1, 0.1, 74), ester: part(0.2, 0.2, 74)})
        cmd = request(feed)
        cmd["inputs"]["smiles"] = acid
        report = thermal.estimate(cmd)
        low, high = report["composition"]["mole_fraction_interval"]
        self.assertLessEqual(low, Fraction(1, 3))
        self.assertGreaterEqual(high, Fraction(1, 3))
        feed["total_g"] = math.nextafter(0.3, math.inf)
        with self.assertRaises(model.DomainError):
            thermal.estimate(cmd)
        feed.update(total_g=3, ingredients={acid: part(1, 1, 74), ester: part(2, 2, 74)})
        self.assertEqual(thermal.estimate(cmd)["points"], report["points"])
        cmd["inputs"]["smiles"] = ester
        self.assertEqual(thermal.estimate(cmd)["points"][0]["required_gamma"], "below_one")

    def test_caps_and_a_positive_assay_floor(self):
        # The measured total excludes zero A, even though its lower mass limit is zero.
        rows = {"A": part(0, 4, 1), "B": part(0, 4, 2)}
        rows.update({f"absent_{i}": part(0, 0, i + 1) for i in range(62)})
        feed = dict(total_g=4, ingredients=rows, total_mol=[3, 3])
        self.limits(feed, [2, 2], [Fraction(2, 3)] * 2)
        rows["one_more"] = part(0, 0, 2)
        self.refused(feed)

    def test_trace_survives_a_rounded_mole_fraction_of_one(self):
        tiny = 1e-72
        feed = dict(total_g=1, ingredients={"A": part(0, 1, 20), "B": part(tiny, tiny, 20)})
        result = thermal.estimate(request(feed))
        self.assertEqual(result["composition"]["mole_fraction_interval"][1], 1)
        point = result["points"][1]
        self.assertEqual(point["required_gamma"], "above_one")
        a, b = point["ln_gamma_interval"]
        with localcontext() as ctx:
            ctx.prec = 180
            expected = -(1 - Decimal(tiny)).ln()
            self.assertLessEqual(Decimal(a), expected)
            self.assertGreaterEqual(Decimal(b), expected)
            self.assertLessEqual(b, math.nextafter(tiny, math.inf))

    def test_solid_tie_and_group_mass_uncertainty(self):
        cmd = request(dict(total_g=100, ingredients={"A": part(85, 85, 340, 340),
                                                    "heavy": part(2, 2, 368),
                                                    "lighter": part(13, 13, 228, 312)}))
        data = cmd["inputs"]["phase_data"]
        data["crystals"]["beta"] = deepcopy(data["crystals"]["alpha"])
        data["liquid"]["g_ref_J_mol"] = [1900, 2200]
        args = dict(cmd["inputs"])
        args.pop("composition")
        direct = thermal.estimate(dict(operation="phase_activity", inputs=args))
        result = thermal.estimate(cmd)
        with localcontext() as ctx:
            ctx.prec = 90
            for new, old in zip(result["points"], direct["points"], strict=True):
                self.assertEqual(old, {k: new[k] for k in old})
                self.assertEqual(new["possible_solids"], ["alpha", "beta"])
                lower, upper = map(Decimal, new["ln_gamma_interval"])
                for m, g in ((228, 1900), (312, 2200)):
                    x = Decimal("0.25") / (Decimal("0.25") + Decimal(2)/368 + Decimal(13)/m)
                    raw = (Decimal(12000 - g)/250 - Decimal(12000)/new["T_K"]) / Decimal(model.R)
                    self.assertLessEqual(lower, raw - x.ln())
                    self.assertGreaterEqual(upper, raw - x.ln())

    def test_finite_cells_still_count_molecules(self):
        level = dict(energy_eV=1/16, volume_A3=100, degeneracy=4)
        data = dict(pressure_Pa=101325, grid_K=[250, 350], molecules_per_cell=2,
                    liquid=[level], crystals={"alpha": [dict(level, energy_eV=0, degeneracy=1)]})
        cmd = request(dict(mole_fraction=[0.25, 0.5]))
        cmd["inputs"]["phase_data"] = data
        with localcontext() as ctx:
            ctx.prec = 96
            for row in thermal.estimate(cmd)["points"]:
                ratio = Decimal("1.602176634e-19") / (16 * Decimal("1.380649e-23") * row["T_K"])
                raw = (Decimal(4).ln() - ratio) / 2
                a, b = map(Decimal, row["ln_gamma_interval"])
                self.assertLessEqual(a, raw - Decimal("0.5").ln())
                self.assertGreaterEqual(b, raw - Decimal("0.25").ln())
                self.assertLess(abs(b - a - Decimal(2).ln()), Decimal("1e-13"))

    def test_infeasible_unknown_and_mixed_bases(self):
        feed = mixture()
        for bad in (None, {}, {"percent": 50}, {"mass_fraction": [0.4, 0.6]},
                    dict(feed, mole_fraction=[0.5, 0.5]), dict(feed, unknown=True), dict(feed, total_g=21),
                    dict(feed, total_g=True), dict(feed, total_mol=None), dict(feed, total_mol=[0, 0]),
                    dict(feed, ingredients={"B": part(10, 10, 2)}), dict(feed, ingredients={}),
                    dict(feed, ingredients={"A": part(0, 5, 2), "B": part(5, 10, 1)})):
            with self.subTest(bad=bad):
                self.refused(bad)
        for wrong in ([1, 0], [0, 1.1], [0, 1], [-1, 1], [0.5, True], [0.3, math.nan], "0.85", [1]):
            self.refused(dict(mole_fraction=wrong))
        for bad in (part(2, 1, 1), part(-1, 3, 1), part(1, 5, 0), part(1, 5, 3, 2),
                    part(1, 5, math.inf), dict(part(1, 4, 2), percent=50), {"grams": [1, 5]}):
            self.refused(dict(feed, ingredients=dict(feed["ingredients"], A=bad)))

    def test_cli_strict_json_and_typed_refusal(self):
        def run(raw, code):
            process = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE / "thermal.py"), "-"],
                                     input=raw, text=True, capture_output=True, timeout=30, check=False)
            self.assertEqual((process.returncode, process.stderr), (code, ""))
            try:
                return json.loads(process.stdout)
            except json.JSONDecodeError as error:
                self.fail(f"thermal.py returned invalid JSON at character {error.pos}: {error.msg}")

        cmd = request(mixture([8, 8]))
        self.assertEqual(run(json.dumps(cmd), 0), thermal.estimate(cmd))
        refused = run(json.dumps(request(mixture([9, 10]))), 2)
        self.assertIn("mol", refused["fix"])
        self.assertIn("refusal", run(json.dumps(cmd).replace('"total_g": 10', '"total_g": 11, "total_g": 10'), 2))


if __name__ == "__main__":
    unittest.main()
