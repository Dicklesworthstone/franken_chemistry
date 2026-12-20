"""Energy, finite-volume and sampling checks for the independent pressure test."""

import json
import math
import subprocess
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import explore
import fluid
import forecast
import pressure
import triangle
from study import DomainError


class Rotors(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.raw, cls.point = pressure.frozen_case()
        cls.mesh = pressure.grid(cls.raw)

    def test_kernel_matches_independent_frame(self):
        # Compare the JS bin map and polynomial evaluator with independently
        # drawn axes, the triangle estimator's mapping and SciPy's spline.
        rng = np.random.default_rng(81)
        a, b, z = (triangle.unit_vectors(rng.random((4096, 2))) for _ in range(3))
        r = rng.uniform(2.4, 9.0, len(a))
        r[: len(self.mesh["knots"]) - 1] = self.mesh["knots"][:-1]
        index = triangle.cells(a, b, z, *triangle.angular_bins(3, 4))
        grid = np.array([row["energies_K"][:-2] for row in self.raw["curves"]])[:, :, 1]
        expected = PchipInterpolator(self.mesh["knots"], grid, axis=1)(r)[index, np.arange(len(r))]
        program = """
          import {readFileSync} from 'node:fs'
          import {kernel} from './rotors.mjs'
          const {mesh,rows} = JSON.parse(readFileSync(0,'utf8'))
          const {cell,energy} = kernel(mesh)
          console.log(JSON.stringify(rows.map(([a,b,c,r]) => {
            const k=cell(a,b,c)
            if (k!==cell(-b,a,-c)) throw Error("exchange")
            return [k, energy(r,k)]
          })))
        """
        rows = np.column_stack((triangle.dot(a, z), triangle.dot(b, z), triangle.dot(a, b), r))
        result = subprocess.run(
            ["node", "--input-type=module", "-e", program],
            cwd=HERE,
            input=json.dumps({"mesh": self.mesh, "rows": rows.tolist()}).encode(),
            capture_output=True,
            check=True,
            timeout=30,
        )
        values = np.array(json.loads(result.stdout))
        np.testing.assert_array_equal(values[:, 0], index)
        np.testing.assert_allclose(values[:, 1], expected, rtol=1e-12, atol=1e-10)

    def simple(self, diameter):
        return {**self.mesh, "knots": [diameter, 2.2], "polynomials": [[[0, 0, 0, 0]]] * 24}

    def options(self):
        return {
            "side": 2,
            "length": 5,
            "temperature": 200,
            "seed": 4378,
            "burn": 100,
            "steps": 800,
            "insertions": 8,
            "shift": 2.4,
            "logVolumes": pressure.VOLUMES,
        }

    def test_sample_is_attached_to_its_actual_state_only(self):
        for gas in ("H2", "N2"):
            for model, curve in explore.tables(gas).items():
                trials = [point for point in curve["points"] if "test" in point]
                if (gas, model) != ("N2", "cutoff_9A"):
                    self.assertEqual(trials, [])
                    continue
                self.assertEqual(len(trials), 2)
                for trial, name in zip(trials, pressure.SAMPLES, strict=True):
                    self.assertEqual(len(trial["test"]["pairs"]), 4)
                    self.assertEqual(
                        {k: v for k, v in trial.items() if k != "test"}, pressure.read_sample(name)["target"]
                    )

    def test_individual_phase_derivatives(self):
        pair = forecast.model(self.raw, stop=-2)
        for case in pressure.balance()["cases"]:
            t = case["T_K"]
            point = fluid.sat(pair, t)
            for phase in ("vapor", "liquid"):
                rho = point[phase + "_mol_L"] / (1000 * fluid.MOLAR)
                up, down = (pair.state(t + step) for step in (0.001, -0.001))
                slope = (up.free(up.volume * rho) - down.free(down.volume * rho)) / 0.002
                self.assertAlmostEqual(-pressure.R * t * t * slope, case[phase]["closure"]["sum"], delta=1e-5)

    def test_ideal_gas(self):
        runs, acc = pressure.run(self.simple(0), self.options())
        result = pressure.summarize(runs, 8, 8)
        self.assertEqual(acc, 1)
        self.assertEqual(result["mu_ex_over_kT"]["value"], 0)
        self.assertEqual(result["U_per_particle_K"]["value"], 0)
        for z in result["Z"]:
            self.assertEqual(z["value"], 1)
            self.assertEqual(z["block_SE"], 0)

    def test_exact_finite_hard_spheres(self):
        # V^2(1-b/V) for two particles, b = excluded volume. Only
        # compression has absolute continuity at the hard boundary.
        options = {**self.options(), "steps": 24000, "particles": 2, "logVolumes": [-0.24]}
        mesh = self.simple(2)
        rows, _ = pressure.run(mesh, options)
        f = (4 * math.pi / 3) * 2**3 / 5**3
        self.assertAlmostEqual(rows[:, 4].mean(), (1 - f * math.exp(0.24)) / (1 - f), delta=0.016)
        rows, _ = pressure.run(mesh, {**options, "particles": 1})
        self.assertAlmostEqual(rows[:, 1].mean(), 1 - f, delta=0.007)
        np.testing.assert_array_equal(rows[:, 4], 1)

    def test_periodic_range_must_fit_under_compression(self):
        self.assertRaises(DomainError, pressure.run, self.mesh, {**self.options(), "length": 18.01})

    def test_refuse_no_overlap(self):
        self.assertRaises(DomainError, pressure.summarize, np.zeros((800, 8)), 64, 8)

    def test_distinct_seed_and_repeatability(self):
        opts = {**self.options(), "length": 19, "steps": 50}
        a, _ = pressure.run(self.mesh, opts)
        b, _ = pressure.run(self.mesh, opts)
        c, _ = pressure.run(self.mesh, {**opts, "seed": 957})
        np.testing.assert_array_equal(a, b)
        self.assertFalse(np.array_equal(a, c))


if __name__ == "__main__":
    unittest.main(verbosity=2)
