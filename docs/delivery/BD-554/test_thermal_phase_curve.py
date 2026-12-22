"""Independent thermodynamic identities for the fixed-pressure CLI. Inputs are synthetic."""
from copy import deepcopy
from itertools import product
from io import StringIO
import json
from math import exp, log
from pathlib import Path
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import regular
import thermal
from thermal_estimates import DomainError, R


def branch(g, h):
    return dict(g_ref_J_mol=[g, g], h_J_mol=[[h, h], [h, h]])


def pure(g=4000):
    return dict(pressure_Pa=100000, grid_K=[200, 400], liquid=branch(g, 12000),
                crystals={"alpha": branch(0, 0)})


def request(a, b, xs):
    return dict(operation="phase_curve", inputs=dict(pair=["A", "B"], phases={"A": a, "B": b}, target_x=xs))


def path(n):
    # Two equiprobable reference states, shifted by 0 and u in the target.
    # For each lambda the canonical mean derivative is u/(1+exp(lambda*u/RT)).
    u = 1800
    nodes = [i/n for i in range(n+1)]
    return {"g0_J_mol": [3200, 3200], "lambda": nodes,
            "mean_delta_u_J_mol": [[u/(1+exp(v*u/(R*200)))]*2 for v in nodes]}


def coupled(n):
    data = pure()
    # Target H(200) = base + canonical mean shift. The target enthalpy
    # increases with temperature. Supply both endpoint values explicitly.
    base = 3200 + R*200*log(2)
    h = [base + 1800/(1+exp(1800/(R*t))) for t in data["grid_K"]]
    data["liquid"] = dict(linear_coupling=path(n), h_J_mol=[[v]*2 for v in h])
    # Use a solid with degeneracy one. Adjust its common energy to put
    # coexistence on the grid without changing the liquid path.
    data["crystals"] = {"one": branch(3500, 3500)}
    return data


class PhaseCurve(unittest.TestCase):
    def test_estimates_and_reused_input_records_do_not_share_mutable_state(self):
        for model in ("separate", "shared_lattices", "regular_lattices", "contrast"):
            with self.subTest(model=model):
                if model == "contrast":
                    cmd = dict(operation="eutectic_contrast", inputs=dict(
                        pair=["A", "B"], pressure_Pa=100000, molar_mass_g_mol={"A": 125, "B": 180},
                        low_x_first=[.2, .3], high_x_first=[.6, .7]))
                else:
                    cmd = request(pure(), pure(3000), [0., .25, 1.])
                    cmd["inputs"].update(solid_model=model, liquid_interaction_J_mol=[150, 250])
                    if model == "regular_lattices":
                        cmd["inputs"]["solid_interaction_J_mol"] = {"alpha": [75, 90]}

                original = deepcopy(cmd)
                out = thermal.estimate(cmd)
                self.assertEqual(cmd, original)
                self.assertEqual(out["pair"], ["A", "B"])
                saved = deepcopy(out)
                inputs = cmd["inputs"]
                inputs["pair"].reverse()
                if model == "contrast":
                    inputs["molar_mass_g_mol"]["A"] = 150
                    inputs["low_x_first"][0] = .15
                else:
                    inputs["liquid_interaction_J_mol"][0] = 160
                    if model == "regular_lattices":
                        inputs["solid_interaction_J_mol"]["alpha"][0] = 80
                self.assertEqual(out, saved)

                # Two retained results must also be independent of one another and of a future run.
                first = thermal.estimate(original)
                second = thermal.estimate(original)
                first["pair"].reverse()
                if model == "contrast":
                    first["molar_mass_g_mol"].clear()
                    first["high_x_first"].reverse()
                else:
                    first["liquid_interaction_J_mol"].reverse()
                    if model == "regular_lattices":
                        first["solid_interaction_J_mol"]["alpha"].clear()
                self.assertEqual(second, saved)
                self.assertEqual(thermal.estimate(original), saved)

    def test_shared_lattice_matches_common_tangent(self):
        # Cross-check with the independent convex-envelope solver.
        xs = [0, .1, .25, .5, .9, 1]
        cmd = request(pure(), pure(2000), xs)
        cmd["inputs"]["solid_model"] = "shared_lattices"
        out = thermal.estimate(cmd)
        self.assertNotIn("eutectic", out)
        solids = [thermal.model.Solid(100, t, 12000) for t in [300, 240]]
        for x, pt in zip(xs, out["points"], strict=True):
            if x in (0, 1):
                expected = solids[1-int(x)].tm_K
            else:
                mix = regular.Regular(0, 0).bind(solids, [x, 1-x])
                expected = mix.transitions(200, 400)["liquidus_K"]
            for v in pt["liquidus_interval_K"]:
                self.assertAlmostEqual(v, expected, places=9)
        cmd["inputs"].update(phases={"A": pure(), "B": pure()})
        for pt in thermal.estimate(cmd)["points"]:
            self.assertAlmostEqual(pt["liquidus_interval_K"][0], 300, places=10)

    def test_common_lattice_preserves_metastable_endmember(self):
        a, b = pure(), pure()
        a["crystals"]["beta"] = branch(100, 0)
        b["crystals"]["beta"] = branch(0, 0)
        b["crystals"]["alpha"] = branch(2000, 0)
        cmd = request(a, b, [.4])
        cmd["inputs"]["solid_model"] = "shared_lattices"
        point, = thermal.estimate(cmd)["points"]
        self.assertEqual(point["possible_lattices"], ["beta"])
        t = point["liquidus_interval_K"][0]
        # H_beta(A) = 0, so its G/T offset stays at 100/200 J/(mol K).
        self.assertAlmostEqual(.4*exp((12000-40.5*t)/(R*t))+.6*exp((12000-40*t)/(R*t)), 1)
        a["crystals"]["beta"]["g_ref_J_mol"] = [80, 120]
        low, high = thermal.estimate(cmd)["points"][0]["liquidus_interval_K"]
        self.assertTrue(low < t < high)
        b["crystals"]["beta2"] = branch(0, 0)
        with self.assertRaisesRegex(DomainError, "lattice"):
            thermal.estimate(cmd)

    def test_coupling_compared_with_closed_partition_sum(self):
        expected = 3200 - R*200*log((1+exp(-1800/(R*200)))/2)
        widths = []
        for n in (2, 8, 64):
            result = thermal.estimate(dict(operation="melting", inputs=dict(smiles="A", phase_data=coupled(n))))
            entry, = result["integrated_g_ref_J_mol"]
            self.assertIsNone(entry["crystal"])
            low, high = entry["interval"]
            self.assertLess(low, expected)
            self.assertGreater(high, expected)
            widths.append(high-low)
            lo, hi = result["tm_interval_K"]
            def delta(t):
                return 3200 + R*200*log(2) - R*t*log(1+exp(-1800/(R*t))) - 3500
            self.assertGreaterEqual(delta(lo), 0)
            self.assertLessEqual(delta(hi), 0)
        self.assertTrue(widths[0] > widths[1] > widths[2] > 0)

    def test_nonuniform_coupling_and_monotonic_intersection(self):
        data = {"g0_J_mol": [5, 6], "lambda": [0, .25, 1],
                "mean_delta_u_J_mol": [[100, 110], [90, 100], [50, 80]]}
        self.assertEqual(thermal.equilibrium.integrate(data), (65, 108.5))
        data["mean_delta_u_J_mol"][1] = [0, 500]
        self.assertEqual(thermal.equilibrium.integrate(data), (55, 116))
        data["mean_delta_u_J_mol"] = [[-5, -5]]*3
        self.assertEqual(thermal.equilibrium.integrate(data), (0, 1))

    def test_coupling_rejects_missing_limits_and_increasing_slope(self):
        for key, val in [("lambda", [0, .5, .99]), ("lambda", [0, 1, 1]), ("lambda", [0, True, 1]),
                         ("mean_delta_u_J_mol", [[1, 1], [-100, 200], [2, 2]]),
                         ("mean_delta_u_J_mol", [[1, 1]]), ("tm_K", 300), ("g0_J_mol", [1, 0])]:
            data = coupled(2)
            data["liquid"]["linear_coupling"][key] = val
            with self.subTest(key=key, val=val), self.assertRaises(DomainError):
                thermal.estimate(request(data, pure(), [.5]))
        data = coupled(2)
        data["liquid"]["g_ref_J_mol"] = [0, 1]
        with self.assertRaises(DomainError):
            thermal.estimate(request(data, pure(), [.5]))

    def test_symmetric_ideal_solution_and_pure_limits(self):
        xs = [0, 1, .5, .25, .75, 1e-40]
        out = thermal.estimate(request(pure(), pure(), xs))
        self.assertFalse(out["admitted"])
        self.assertEqual(out["grants"], [])
        self.assertEqual(out["colour"], "Estimated")
        for x, pt in zip(xs, out["points"], strict=True):
            expected = 1/(1/300 - R*log(max(x, 1-x))/12000)
            for end in pt["liquidus_interval_K"]:
                self.assertAlmostEqual(end, expected, places=10)
            self.assertEqual(len(pt["possible_last_solids"]), 2 if x == .5 else 1)
        eut = out["eutectic"]
        for x in eut["x_first_interval"]:
            self.assertAlmostEqual(x, .5, places=13)
        for value in eut["temperature_interval_K"]:
            self.assertAlmostEqual(value, 1/(1/300+R*log(2)/12000), places=10)

    def test_swap_and_phase_competition(self):
        # beta wins in the pure compound above 270 K. Alpha is stable
        # below 270 K. The liquidus at x=.55 lies below the solid transition.
        a = pure()
        a["crystals"]["beta"] = branch(1400, 5400)
        xs = [1, .55, .3, 0]
        cmd = request(a, pure(3000), xs)
        out = thermal.estimate(cmd)
        self.assertEqual(out["points"][0]["possible_last_solids"], [dict(smiles="A", crystal="beta")])
        self.assertEqual(out["points"][1]["possible_last_solids"], [dict(smiles="A", crystal="alpha")])
        self.assertLess(out["points"][1]["liquidus_interval_K"][1], 270)
        cmd["inputs"].update(pair=["B", "A"], target_x=[1-x for x in xs])
        rev = thermal.estimate(cmd)
        self.assertEqual(rev["eutectic"]["temperature_interval_K"], out["eutectic"]["temperature_interval_K"])
        for p, q in zip(rev["points"], out["points"], strict=True):
            self.assertEqual(p["possible_last_solids"], q["possible_last_solids"])
            self.assertAlmostEqual(p["liquidus_interval_K"][0], q["liquidus_interval_K"][0], places=10)
        self.assertAlmostEqual(rev["eutectic"]["x_first_interval"][0]+out["eutectic"]["x_first_interval"][1], 1)

    def test_uncertainty_in_both_species_and_different_grids(self):
        a, b = pure(), pure()
        a["liquid"]["g_ref_J_mol"] = [3800, 4200]
        b["liquid"]["g_ref_J_mol"] = [2800, 3200]
        b["grid_K"].insert(1, 250)
        for v in [b["liquid"], *b["crystals"].values()]:
            v["h_J_mol"].append(v["h_J_mol"][0])
        out = thermal.estimate(request(a, b, [.45]))
        for first, second in product([3800, 4200], [2800, 3200]):
            # The common enthalpy cancels in the ratio of solubilities.
            xe = 1/(1+exp((first-second)/(200*R)))
            te = 12000 / ((12000-first)/200 - R*log(xe))
            for key, target in [("temperature_interval_K", te), ("x_first_interval", xe)]:
                lo, hi = out["eutectic"][key]
                self.assertLessEqual(lo-1e-10, target)
                self.assertGreaterEqual(hi+1e-10, target)
                self.assertGreater(hi, lo)
            liquidus = max(12000/((12000-g)/200-R*log(x)) for g, x in [(first, .45), (second, .55)])
            lo, hi = out["points"][0]["liquidus_interval_K"]
            self.assertLessEqual(lo-1e-10, liquidus)
            self.assertGreaterEqual(hi+1e-10, liquidus)

    def test_spectra_and_coupling_flow_through_cli(self):
        # Pair a weak transition with five independent two-state modes per
        # molecule. One such mode leaves the eutectic below our 200 K limit.
        states = dict(pressure_Pa=100000, grid_K=[200, 400], molecules_per_cell=1,
                      liquid=[dict(energy_eV=.02, volume_A3=110, degeneracy=2)],
                      crystals={"one": [dict(energy_eV=0, volume_A3=100, degeneracy=1)]})
        with self.assertRaisesRegex(DomainError, "eutectic"):
            thermal.estimate(request(states, coupled(32), [0, .5, 1]))
        states["liquid"][0].update(energy_eV=.1, volume_A3=150, degeneracy=32)
        cmd = request(states, coupled(32), [0, .5, 1])
        for payload, code in [(cmd, 0), (dict(cmd, inputs=dict(cmd["inputs"], tm_K=300)), 2)]:
            proc = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"thermal.py"), "-"],
                                  input=json.dumps(payload), capture_output=True, text=True, check=False, timeout=10)
            self.assertEqual(proc.returncode, code, proc.stdout+proc.stderr)
            result = thermal.model.mw["document"](StringIO(proc.stdout))
            if code:
                self.assertIn("refusal", result)
                self.assertNotIn("points", result)
            else:
                self.assertEqual(result["points"][0]["liquidus_interval_K"], result["pure"][1]["tm_interval_K"])
                self.assertIn("integrated_g_ref_J_mol", result["pure"][1])
                self.assertEqual(result["points"][2]["liquidus_interval_K"], result["pure"][0]["tm_interval_K"])

    def test_activity_retains_above_pure_and_switches_crystal(self):
        a = pure()
        a["crystals"]["beta"] = branch(1400, 5400)
        cmd = dict(operation="phase_activity", inputs=dict(smiles="A", phase_data=a,
                                                           temperatures_K=[200, 270, 300, 330, 400]))
        out = thermal.estimate(cmd)
        self.assertEqual([row["possible_solids"] for row in out["points"]],
                         [["alpha"], ["alpha", "beta"], ["beta"], ["beta"], ["beta"]])
        for row in out["points"]:
            t = row["T_K"]
            expected = -max(12000-40*t, 6600-20*t)/(R*t)
            self.assertEqual(row["above_pure_liquid"], t > 330)
            for end in row["ln_activity_interval"]:
                self.assertAlmostEqual(expected, end)
        a["liquid"]["g_ref_J_mol"] = [3900, 4100]
        row = thermal.estimate(cmd)["points"][3]
        self.assertLess(row["ln_activity_interval"][0], 0)
        self.assertGreater(row["ln_activity_interval"][1], 0)
        self.assertFalse(row["above_pure_liquid"])
        for temps in [[401], [199], [True], []]:
            cmd["inputs"]["temperatures_K"] = temps
            with self.assertRaises(DomainError):
                thermal.estimate(cmd)

    def test_incompatible_conditions_and_unbracketed_eutectic(self):
        original = request(pure(), pure(), [.5])
        for update in [dict(pressure_Pa=99999), dict(grid_K=[190, 400]), dict(tm_K=300), dict(crystals={})]:
            cmd = deepcopy(original)
            cmd["inputs"]["phases"]["B"].update(update)
            with self.subTest(change=update), self.assertRaises(DomainError):
                thermal.estimate(cmd)
        for update in [dict(pair=["A", "A"]), dict(pair=["A", "C"]), dict(target_x=[-1]), dict(target_x=[True])]:
            with self.assertRaises(DomainError):
                thermal.estimate(dict(original, inputs=dict(original["inputs"], **update)))
        with self.assertRaisesRegex(DomainError, "eutectic"):
            thermal.estimate(request(pure(200), pure(200), [.1]))


if __name__ == "__main__":
    unittest.main()
