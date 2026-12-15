"""Analytic checks for coexistence. All inputs here are synthetic."""
from copy import deepcopy
from io import StringIO
import json
from math import exp, log
from pathlib import Path
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import thermal
import thermal_estimates as model

KEY = "CCCCCC(=O)O"


def phase(g, *values):
    return dict(g_ref_J_mol=[g, g], h_J_mol=[[v, v] for v in values])


def example():
    # G_l - G_s = 12000 - 40 T for the original solid.
    return dict(pressure_Pa=101000, grid_K=[250, 350], liquid=phase(2000, 12000, 12000),
                crystals={"alpha": phase(0, 0, 0)})


def run(data, **kwargs):
    return thermal.estimate(dict(operation="melting", inputs=dict(smiles=KEY, phase_data=data, **kwargs)))


def witness(t, u=0):
    return dict(pressure_Pa=101000, observations=[dict(pure_crystal=KEY, pressure_Pa=101000,
                                                    T_K=t, uncertainty_K=u)])


class Gibbs(unittest.TestCase):
    def test_isobaric_cell_and_pressure_shift(self):
        # One level per phase. Direct partition equality gives
        # T = (delta U + P delta V) / (k_B log(g_liq/g_s)).
        liquid = dict(energy_eV=.02, volume_A3=210, degeneracy=2)
        solid = dict(energy_eV=0, volume_A3=200, degeneracy=1)
        for p in (1e5, 1e8):
            data = dict(molecules_per_cell=2, grid_K=[200, 500], pressure_Pa=p,
                        liquid=[liquid], crystals={"alpha": [solid]})
            expected = (.02*1.602176634e-19+p*10e-30)/(1.380649e-23*log(2))
            for endpoint in run(data)["tm_interval_K"]:
                self.assertAlmostEqual(endpoint, expected, places=10)
            # Repeating the cell independently doubles E, V, N and log(g).
            doubled = dict(data, molecules_per_cell=4,
                           liquid=[dict(energy_eV=.04, volume_A3=420, degeneracy=4)],
                           crystals={"alpha": [dict(solid, volume_A3=400)]})
            self.assertEqual(run(data)["tm_interval_K"], run(doubled)["tm_interval_K"])
        for bad in [dict(liquid, degeneracy=True), dict(liquid, degeneracy=0),
                    dict(liquid, tm_K=300), dict(liquid, volume_A3=-3), {}]:
            with self.assertRaises(model.DomainError):
                run(dict(data, liquid=[bad]))
        for bad in (0, True, None, 1.2):
            with self.assertRaises(model.DomainError):
                run(dict(data, molecules_per_cell=bad))

    def test_identical_enthalpies_do_not_identify_fusion_temperature(self):
        # With one energy level in each phase, H_l and H_s stay constant.
        # Changing the number of liquid states from 2 to 4 doubles the
        # entropy of fusion, so T_m must halve at unchanged fusion heat.
        data = dict(molecules_per_cell=1, pressure_Pa=101000, grid_K=[100, 500],
                    liquid=[dict(energy_eV=.02, volume_A3=100, degeneracy=2)],
                    crystals={"one": [dict(energy_eV=0, volume_A3=100, degeneracy=1)]})
        first = run(data)["tm_interval_K"]
        data["liquid"][0]["degeneracy"] = 4
        second = run(data)["tm_interval_K"]
        self.assertLess(second[1], first[0])
        for a, b in zip(first, second, strict=True):
            self.assertAlmostEqual(a, 2*b, places=10)

    def test_multilevel_spectrum_brackets_direct_partition_crossover(self):
        def state(e, mult):
            return dict(energy_eV=e, volume_A3=100, degeneracy=mult)
        data = dict(molecules_per_cell=1, pressure_Pa=100000, grid_K=list(range(200, 401, 5)),
                    liquid=[state(.02, 2), state(.09, 5), state(9999, 1)], crystals={"one": [state(0, 1)]})
        low, high = run(data)["tm_interval_K"]
        # Independent evaluation of Z_liquid/Z_solid. The common pV term cancels.
        def ratio(t):
            kt = 1.380649e-23*t/1.602176634e-19
            return 2*exp(-.02/kt) + 5*exp(-.09/kt) + exp(-9999/kt)
        self.assertLess(ratio(low), 1)
        self.assertGreater(ratio(high), 1)
        self.assertLess(high-low, 5)
        data["liquid"].reverse()
        self.assertEqual(run(data)["tm_interval_K"], [low, high])

    def test_exact_and_reference_invariance(self):
        data = example()
        result = run(data)
        self.assertEqual(result["tm_interval_K"], [300, 300])
        self.assertNotIn("tm_K", result)
        self.assertFalse(result["admitted"])
        self.assertEqual(result["grants"], [])
        self.assertEqual(result["colour"], "Estimated")
        for branch in (data["liquid"], data["crystals"]["alpha"]):
            # Add the same energy zero and the same entropy zero to both phases.
            branch["g_ref_J_mol"] = [v - 900000 - 250*20 for v in branch["g_ref_J_mol"]]
            branch["h_J_mol"] = [[v-900000 for v in pair] for pair in branch["h_J_mol"]]
        self.assertEqual(run(data), result)

    def test_polymorph_transition_is_not_fusion(self):
        data = example()
        # beta has G_beta - G_alpha = 5600 - 20 T. It becomes stable at
        # 280 K, preempts the metastable crossing at 300 K and melts at 320 K.
        data["crystals"]["beta"] = phase(600, 5600, 5600)
        data["crystals"]["inactive"] = phase(3000, 4000, 4000)
        out = run(data)
        self.assertEqual(out["tm_interval_K"], [320, 320])
        self.assertEqual(out["possible_last_solids"], ["beta"])
        data["crystals"] = dict(reversed(data["crystals"].items()))
        self.assertEqual(run(data), out)
        data["crystals"]["tie"] = deepcopy(data["crystals"]["beta"])
        self.assertEqual(run(data)["possible_last_solids"], ["beta", "tie"])

    def test_positive_heat_capacity_refinement(self):
        widths = []
        for count in (2, 10, 50):
            grid = [250+i*100/count for i in range(count+1)]
            # Constant Cp slopes. Integrate the analytic entropy independently.
            data = example()
            data.update(grid_K=grid, liquid=phase(2000, *(12000+50*(t-250) for t in grid)),
                        crystals={"alpha": phase(0, *(30*(t-250) for t in grid))})
            low, high = run(data)["tm_interval_K"]

            def difference(t):
                return 12000+20*(t-250)-t*(40+20*log(t/250))
            self.assertGreaterEqual(difference(low), 0)
            self.assertLessEqual(difference(high), 0)
            widths.append(high-low)
        self.assertTrue(widths[0] > widths[1] > widths[2] > 0)

    def test_uncertainty_does_not_collapse_to_midpoint(self):
        data = example()
        data["liquid"]["g_ref_J_mol"] = [1900, 2100]
        data["crystals"]["beta"] = phase(-20, 0, 0)
        low, high = run(data)["tm_interval_K"]
        for g in (1900, 2000, 2100):
            root = 12000*250/(12000-g-20)
            self.assertLessEqual(low, root)
            self.assertGreaterEqual(high, root)
        self.assertEqual(run(data)["possible_last_solids"], ["beta"])

    def test_unresolved_or_contradictory_inputs_refuse(self):
        invalid = [None, dict(example(), tm_K=300), dict(example(), crystals={}),
                   dict(example(), pressure_Pa=True), dict(example(), grid_K=[350, 250]),
                   dict(example(), liquid=phase(10, 5000, 4000)), dict(example(), liquid=phase(-100, 1, 1)),
                   dict(example(), liquid=phase(2000, 0, 0)), dict(example(), liquid=phase(6000, 6000, 6000)),
                   dict(example(), liquid=phase(float("nan"), 5, 6)), dict(example(), liquid=phase(200, 12000))]
        for data in invalid:
            with self.subTest(data=data), self.assertRaises(model.DomainError) as error:
                run(data)
            self.assertTrue(error.exception.detail["fix"])
        with self.assertRaises(model.DomainError):
            run(example(), references_K={"C"*8+"(=O)O": 299})
        with self.assertRaises(model.DomainError):
            thermal.estimate(dict(operation="melting", inputs=dict(smiles=KEY)))

    def test_phase_bound_rejects_instead_of_clipping(self):
        self.assertEqual(run(example(), liquidus_evidence=witness(301, 2))["tm_interval_K"], [300, 300])
        with self.assertRaisesRegex(model.DomainError, "below"):
            run(example(), liquidus_evidence=witness(303, 2))
        for change in (dict(pure_crystal="another"), dict(pressure_Pa=100000), dict(uncertainty_K=-1),
                       dict(uncertainty_K=False), dict(T_K=float("inf")), dict(mixed=True)):
            evidence = witness(290)
            evidence["observations"][0].update(change)
            with self.assertRaises(model.DomainError):
                run(example(), liquidus_evidence=evidence)
        with self.assertRaisesRegex(model.DomainError, "pressure"):
            run(dict(example(), pressure_Pa=99999), liquidus_evidence=witness(290))

    def test_cli(self):
        for inputs, status in [(dict(phase_data=example()), 0),
                               (dict(phase_data=None, references_K={}), 2),
                               (dict(references_K={"C"*8+"(=O)O": 280}, reference_pressure_Pa=101000,
                                     liquidus_evidence=witness(290)), 2)]:
            payload = dict(operation="melting", inputs=dict(smiles=KEY, **inputs))
            proc = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"thermal.py"), "-"],
                                  input=json.dumps(payload), text=True, capture_output=True, timeout=10, check=False)
            self.assertEqual(proc.returncode, status, proc.stderr)
            data = model.mw["document"](StringIO(proc.stdout))
            if status:
                self.assertIn("refusal", data)
                self.assertNotIn("tm_K", data)
            else:
                self.assertEqual(data["tm_interval_K"], [300, 300])


if __name__ == "__main__":
    unittest.main()
