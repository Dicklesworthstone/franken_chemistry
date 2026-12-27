"""Analytic checks for coexistence. All inputs here are synthetic."""
from copy import deepcopy
from decimal import Decimal, localcontext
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


def level(e, d):
    return dict(energy_eV=e, volume_A3=100, degeneracy=d)


def two_level():
    return dict(pressure_Pa=100000, molecules_per_cell=1, grid_K=[200, 400],
                liquid=[level(1/32, 2), level(1/16, 5)], crystals={"alpha": [level(0, 1)]})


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
    def test_pressure_response_keeps_volume_when_pv_collapses_energy_levels(self):
        # At this pressure 1 cubic angstrom costs exactly 1 eV. Two
        # different volumes therefore have identical E+pV. Both count.
        for n in (1, 2, 3):
            data = dict(two_level(), pressure_Pa=160217663400, molecules_per_cell=2,
                        liquid=[dict(level(1/32-1, n), volume_A3=101),
                                dict(level(1/32+1, 4-n), volume_A3=99)])
            row, = run(data)["pressure_response"]
            self.assertEqual(row["crystal"], "alpha")
            delta = (n-2)/2
            for v in row["fusion_volume_interval_cm3_mol"]:
                self.assertAlmostEqual(v, delta*.602214076/2, places=13)
            for slope in row["d_tm_d_p_interval_K_MPa"]:
                self.assertAlmostEqual(slope, delta*1e-24/(1.380649e-23*log(4)), places=13)
        self.assertNotIn("pressure_response", run(example()))

    def test_pressure_response_matches_multilevel_recalculation(self):
        data = two_level()
        flat, = run(data)["pressure_response"]
        self.assertEqual(flat["d_tm_d_p_interval_K_MPa"], [0, 0])
        data["liquid"][0]["volume_A3"] = 93
        data["liquid"][1]["volume_A3"] = 134
        data["pressure_Pa"] = 10_000_000
        result = run(data)
        row, = result["pressure_response"]
        lo, hi = row["d_tm_d_p_interval_K_MPa"]
        self.assertGreater(lo, 0)
        self.assertLess(hi-lo, 1e-12)
        for step in (1000, 10000):
            left, right = (run(dict(data, pressure_Pa=data["pressure_Pa"]+shift))["tm_interval_K"][0]
                           for shift in (-step, step))
            self.assertAlmostEqual((right-left)*1e6/(2*step), lo, places=8)

    def test_cell_heat_uses_all_and_only_the_last_crystals(self):
        # Z_l = 16r², Z_alpha = 1, Z_beta = 4r for r = exp(-E/kT).
        # At r=1/4 both solids tie but their fusion heats differ by 2x.
        data = dict(two_level(), molecules_per_cell=2, liquid=[level(1/16, 16)],
                    crystals={"alpha": [level(0, 1)], "beta": [level(1/32, 4)]})
        result = run(data)
        self.assertEqual(result["possible_last_solids"], ["alpha", "beta"])
        self.assertEqual([r["crystal"] for r in result["pressure_response"]], ["alpha", "beta"])
        unit = 1.602176634e-19*6.02214076e23/64
        lo, hi = result["fusion_enthalpy_interval_J_mol"]
        self.assertAlmostEqual(lo, unit, places=10)
        self.assertAlmostEqual(hi, 2*unit, places=10)
        for row, expected in zip(result["pressure_response"], [2*unit, unit], strict=True):
            for h in row["fusion_enthalpy_interval_J_mol"]:
                self.assertAlmostEqual(h, expected, places=10)
        # Raising the count stabilizes beta. Alpha now melts earlier.
        data["crystals"]["beta"][0]["degeneracy"] = 5
        later = run(data)
        self.assertEqual(later["possible_last_solids"], ["beta"])
        self.assertEqual([r["crystal"] for r in later["pressure_response"]], ["beta"])
        self.assertGreater(later["tm_interval_K"][0], result["tm_interval_K"][1])
        for h in later["fusion_enthalpy_interval_J_mol"]:
            self.assertAlmostEqual(h, unit, places=10)

    def test_direct_partition_root_heat_and_activity_on_a_coarse_grid(self):
        # With r = exp(-E/kT), Z_l/Z_s = 2r + 5r². Solve the quadratic.
        with localcontext() as ctx:
            ctx.prec = 85
            e = Decimal("1.602176634e-19")/32
            r = 1/(1+Decimal(6).sqrt())
            root = -e/(Decimal("1.380649e-23")*r.ln())
            heat = e*Decimal("6.02214076e23")*(2*r+10*r*r)
            for grid in [[200, 400], [200, 220, 279, 370, 400]]:
                data = dict(two_level(), grid_K=grid)
                out = run(data)
                for key, exact in [("tm_interval_K", root), ("fusion_enthalpy_interval_J_mol", heat)]:
                    a, b = out[key]
                    self.assertLess(b-a, 1e-10)
                    self.assertLessEqual(Decimal(a), exact)
                    self.assertGreaterEqual(Decimal(b), exact)
                response = thermal.estimate(dict(operation="phase_activity", inputs=dict(
                    smiles=KEY, phase_data=data, temperatures_K=[250, 350])))
                for pt in response["points"]:
                    t = pt["T_K"]
                    v = (-e/(Decimal("1.380649e-23")*t)).exp()
                    exact = (2*v+5*v*v).ln()
                    a, b = pt["ln_activity_interval"]
                    self.assertLess(b-a, 1e-14)
                    self.assertLessEqual(Decimal(a), exact)
                    self.assertGreaterEqual(Decimal(b), exact)
                    self.assertEqual(pt["above_pure_liquid"], t > root)

    def test_small_fusion_heat_survives_common_excitations(self):
        # At 1 eV per A³, the shared ladder has offset d and relative
        # multiplicity 12, but its excited states occupy different volumes.
        d, n = 2**-20, 27100
        solid = [level(0, n), level(1/16, 12*n)]
        a = level(d-2+1/16, 5*(n+1)) | {"volume_A3": 102}
        b = level(d-2+1/16, 7*(n+1)) | {"volume_A3": 102}
        data = dict(two_level(), pressure_Pa=160217663400, liquid=[a, level(d, n+1), b],
                    crystals={"alpha": solid})
        with localcontext() as ctx:
            ctx.prec = 96
            ev = Decimal("1.602176634e-19")
            k = Decimal("1.380649e-23")
            na = Decimal("6.02214076e23")
            root = Decimal(d)*ev/(k*(Decimal(n+1).ln()-Decimal(n).ln()))
            heat = Decimal(d)*ev*na
            excitation = 12*(-ev/(16*k*root)).exp()
            volume = 2*excitation/(1+excitation)*na*Decimal("1e-24")
            slope = root*volume/heat
        result = run(data)
        response, = result["pressure_response"]
        for key, expected in (("tm_interval_K", root), ("fusion_enthalpy_interval_J_mol", heat),
                              ("fusion_volume_interval_cm3_mol", volume), ("d_tm_d_p_interval_K_MPa", slope)):
            lo, hi = result[key] if key in result else response[key]
            self.assertLessEqual(Decimal(lo), expected)
            self.assertGreaterEqual(Decimal(hi), expected)
            self.assertLess(hi-lo, float(expected)*1.e-14)
        self.assertFalse(result["admitted"] or result["grants"])

        # One different multiplicity breaks the identity. Dropping the liquid
        # excitation makes fusion heat negative inside this same grid.
        data["liquid"] = [level(d, n+1), a]
        with self.assertRaisesRegex(model.DomainError, "fusion enthalpy"):
            run(data)

    def test_common_factor_keeps_activity_and_liquid_shifts(self):
        from fractions import Fraction
        import thermal_equilibrium as eq
        d, n = 2**-20, 27100
        def pair(first, count):
            return [level(first, count), level(first+1/16, 12*count)]
        data = dict(two_level(), liquid=pair(d, n+1), crystals={"alpha": pair(0, n)})
        result = thermal.estimate(dict(operation="phase_activity", inputs=dict(
            smiles=KEY, phase_data=data, temperatures_K=[200, 300, 400])))
        with localcontext() as ctx:
            ctx.prec = 96
            h = Decimal(d)*Decimal("1.602176634e-19")*Decimal("6.02214076e23")
            s = Decimal("1.380649e-23")*Decimal("6.02214076e23")*(Decimal(n+1).ln()-Decimal(n).ln())
            for row in result["points"]:
                expected = ((s-h/row["T_K"])/Decimal("1.380649e-23"))/Decimal("6.02214076e23")
                a, b = row["ln_activity_interval"]
                self.assertLessEqual(Decimal(a), expected)
                self.assertGreaterEqual(Decimal(b), expected)
            _, forms, _ = eq.prepare(KEY, **data)
            for shift in (-1, 1):
                lo, hi = [drive.shifted(Fraction(shift, 1000)).crossing(0) for drive in forms["alpha"]]
                expected = (h+Decimal(shift)/1000)/s
                self.assertLessEqual(Decimal(lo.numerator)/lo.denominator, expected)
                self.assertGreaterEqual(Decimal(hi.numerator)/hi.denominator, expected)
        for invalid in (0, -d):
            with self.assertRaisesRegex(model.DomainError, "fusion enthalpy"):
                run(dict(data, liquid=pair(invalid, n+1)))

    def test_common_excitation_cancels_but_hidden_heat_reversal_refuses(self):
        # A shared factor 1 + 100 exp(-3E/kT) drops out of Z_l/Z_s.
        data = dict(two_level(), liquid=[level(1/32, 4), level(4/32, 400)],
                    crystals={"alpha": [level(0, 1), level(3/32, 100)]})
        out = run(data)
        for t in out["tm_interval_K"]:
            self.assertAlmostEqual(t, 1.602176634e-19/(32*1.380649e-23*log(4)), places=10)
        for h in out["fusion_enthalpy_interval_J_mol"]:
            self.assertAlmostEqual(h, 1.602176634e-19*6.02214076e23/32, places=9)
        # The two endpoints have positive heat. The solid's excitation
        # turns on earlier, so the fusion heat becomes negative inside.
        data["liquid"] = [level(1/32, 4), level(9/32, 4000)]

        def heat(t):
            kt = 1.380649e-23*t/1.602176634e-19
            return 1/32 + .25/(1+exp(.25/kt)/1000) - (3/32)/(1+exp(3/32/kt)/100)
        self.assertGreater(min(heat(200), heat(400)), 0)
        self.assertLess(heat(275), 0)
        with self.assertRaisesRegex(model.DomainError, "fusion enthalpy"):
            run(data)

    def test_binary_cells_use_the_same_partition_and_mixing_units(self):
        # Identical spectra. With pure crystals the last saturation solves
        # 2r+5r² = max(x,1-x). With identical mixing on both sides it
        # solves 2r+5r² = 1 everywhere, even for nonzero excess enthalpy.
        data = dict(two_level(), grid_K=[100, 400])
        for mode in ("separate", "shared_lattices", "regular_lattices"):
            inputs = dict(pair=["A", "B"], phases={"A": data, "B": data}, solid_model=mode,
                          target_x=[0, 13/32, .5, 19/32, 1])
            if mode == "regular_lattices":
                inputs.update(liquid_interaction_J_mol=[200, 200], solid_interaction_J_mol={"alpha": [200, 200]})
            out = thermal.estimate(dict(operation="phase_curve", inputs=inputs))
            for row in out["points"]:
                with localcontext() as ctx:
                    ctx.prec = 80
                    x = Decimal(row["x_first"])
                    z = max(x, 1-x) if mode == "separate" else Decimal(1)
                    inverse = (1+(1+5*z).sqrt())/z
                    t = Decimal("1.602176634e-19")/32/(Decimal("1.380649e-23")*inverse.ln())
                    a, b = row["liquidus_interval_K"]
                    self.assertLess(b-a, 1e-10)
                    self.assertLessEqual(Decimal(a), t)
                    self.assertGreaterEqual(Decimal(b), t)
                    if mode == "separate" and x == Decimal(".5"):
                        self.assertEqual(out["eutectic"]["temperature_interval_K"], [a, b])
                        self.assertEqual(len(row["possible_last_solids"]), 2)
            self.assertFalse(out["admitted"])
            self.assertEqual(out["grants"], [])

    def test_splitting_levels_and_common_counts_preserve_the_phase_diagram(self):
        def cell(e, n):
            return dict(energy_eV=e, volume_A3=100, degeneracy=n)

        def evaluate(scale, split):
            liquid = [cell(.02, 2*scale)]
            if split:
                liquid = [cell(.02, scale)]*2
            data = dict(molecules_per_cell=1, grid_K=[200, 400], pressure_Pa=100000,
                        liquid=liquid, crystals={"alpha": [cell(0, scale)]})
            points = thermal.estimate(dict(operation="phase_activity", inputs=dict(
                smiles=KEY, phase_data=data, temperatures_K=[200, 300, 400])))
            return run(data), points

        baseline = evaluate(1, False)
        for scale in (10**25, 10**200, 10**299):
            for split in (False, True):
                self.assertEqual(evaluate(scale, split), baseline)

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
        data = dict(molecules_per_cell=1, pressure_Pa=100000, grid_K=list(range(200, 401, 5)),
                    liquid=[level(.02, 2), level(.09, 5), level(9999, 1)], crystals={"one": [level(0, 1)]})
        low, high = run(data)["tm_interval_K"]
        # Independent evaluation of Z_liquid/Z_solid. The common pV term cancels.
        def ratio(t):
            with localcontext() as ctx:
                ctx.prec = 80  # distinguish the two adjacent binary64 endpoints
                kt = Decimal("1.380649e-23")*Decimal(t)/Decimal("1.602176634e-19")
                return sum(n*(-Decimal(e)/kt).exp() for e, n in [(.02, 2), (.09, 5), (9999, 1)])
        self.assertLess(ratio(low), 1)
        self.assertGreater(ratio(high), 1)
        self.assertLess(high-low, 1e-10)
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
                               (dict(phase_data=two_level()), 0),
                               (dict(phase_data=dict(two_level(), molecules_per_cell=0)), 2),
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
                self.assertNotIn("pressure_response", data)
            elif "molecules_per_cell" in inputs["phase_data"]:
                self.assertEqual(data, run(two_level()))
                self.assertEqual(data["pressure_response"][0]["d_tm_d_p_interval_K_MPa"], [0, 0])
            else:
                self.assertEqual(data["tm_interval_K"], [300, 300])


if __name__ == "__main__":
    unittest.main()
