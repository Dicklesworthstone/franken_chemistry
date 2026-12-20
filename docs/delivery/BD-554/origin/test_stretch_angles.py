"""Check angular exclusion, matched paths and an unobservable term in the pair potential."""

import copy
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.special import eval_legendre

sys.path.insert(0, str(Path(__file__).resolve().parent))
import angular
import fluid
import score
import stretch_angles as angles
import stretch_mesh as mesh
import stretch_witness as witness
import well_predict
from study import DomainError


class AngularTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.context = angles.inputs()
        cls.support, cls.gas, cls.probe = score.hydrogen_mesh()
        cls.rule = cls.context.bond["coarse"]
        cls.fine = cls.context.bond["fine"]

    def test_no_angle_leakage(self):
        op = angles.transform(self.rule, self.rule, omit=True)
        np.testing.assert_array_equal(np.diag(op), np.zeros(9))
        # Refit each withdrawn direction from eight explicitly sliced rows.
        u, v, z, w = well_predict.directions(self.rule)
        basis = well_predict.harmonics(u, v, z)
        data = self.context.composite - self.context.tz
        got = angles.transfer(op, data)
        for i in range(9):
            keep = np.arange(9) != i
            root = np.sqrt(w[keep])
            coef = np.linalg.lstsq(
                basis[keep] * root[:, None], data[keep].reshape(8, -1) * root[:, None], rcond=None
            )[0]
            np.testing.assert_allclose(got[i].ravel(), basis[i] @ coef, atol=1e-10)
            altered = data.copy()
            altered[i] += 1000
            np.testing.assert_array_equal(got[i], angles.transfer(op, altered)[i])
        self.assertRaises(DomainError, angles.transform, self.rule, self.rule[::-1], omit=True)
        self.assertRaises(DomainError, angles.transform, [self.rule[0][:3] + [1 / 9]] * 9, self.fine)

    def test_exchange_and_angular_average(self):
        op = angles.transform(self.rule, self.fine)
        flipped = [[b, a, phi, w] for a, b, phi, w in self.fine]
        np.testing.assert_allclose(angles.transform(self.rule, flipped), op, atol=1e-12)
        np.testing.assert_allclose(np.array(self.fine)[:, 3] @ op, np.array(self.rule)[:, 3], atol=1e-12)
        field = self.context.composite[..., 2]
        for i in (0, 12, 25):
            for j in (0, 6):
                y = well_predict.angles(self.context.design | {"fine": self.fine}, field[:, i, j])
                np.testing.assert_allclose(
                    angles.transfer(op, field)[:, i, j], y["predicted_K"]["harmonics"], atol=1e-10
                )

    def test_independent_bond_assignment(self):
        # Sum the two distinct mixed assignments from the raw CP ledger before differencing.
        raw = score.load_diagnostic("H2.stretch.json")
        grid = angles.fine_response(self.context.bond, self.context.weights)
        for i, (a, b, _, _) in enumerate(self.fine):
            u = {}
            for row in raw["pairs"]:
                tag, idx, _, n, j, k = row["job"]
                if tag != "fine" or idx != i or n not in (0, 2):
                    continue
                left, right, both = np.array(row["hartree"])
                cp = (both - (left + right)) * self.context.design["hartree_K"]
                if n == 0:
                    ref = cp
                else:
                    u[j, k] = cp
            if a == b:
                u[1, 0] = u[0, 1]
            self.assertEqual(len(u), 4)
            estimates = []
            for weights in self.context.weights:
                avg = sum(weights[j] * weights[k] * (value - ref) for (j, k), value in u.items())
                estimates.append([avg[1], avg[3] - avg[1], avg[3]])
            expected = np.array(estimates)
            expected[1:] -= expected[0]
            np.testing.assert_allclose(expected, grid[i], atol=1e-9, rtol=0)

    def test_angular_means_and_failure_boundaries(self):
        self.assertEqual(angles.assess(self.context), self.support)
        self.assertEqual(
            sorted(i for r in self.support["held"] for i in r["indices"]), sorted(list(range(9)) * 2)
        )
        actual = np.zeros((3, 7, 3))
        predicted = actual.copy()
        predicted[0, 1, 1] = 0.02
        predicted[1, 0, 2] = 0.2
        trial = angles.compare(predicted, actual, [1, 1, 1], self.context.design)
        self.assertEqual(trial["misses"], [[0, 2], [1, 1]])
        self.assertEqual(trial["hits"], 19)
        self.assertRaises(DomainError, angles.compare, predicted, actual, [1, 0, 1], self.context.design)
        for index in range(7):
            bad = copy.deepcopy(self.support)
            target = bad["held"][index]["transfer"] if index < 6 else bad["fine_TZ"]
            target["within"] = False
            self.assertRaises(DomainError, mesh.permitted, bad)

    def test_mesh_paired_statistics(self):
        self.assertEqual(mesh.assess(self.gas["rows"]), self.gas["checks"])
        for r, old in zip(self.gas["rows"], self.context.baseline["rows"], strict=True):
            self.assertEqual(r["seeds"], old["seeds"])
            b = {k: np.array(x) for k, x in r["blocks"].items()}
            for key, saved in (("coarse", "corrected"), ("coarse_rotating", "rotating")):
                np.testing.assert_allclose(b[key], old["blocks"][saved], atol=1e-10, rtol=0)
            for name in mesh.METHODS:
                final = b[name + "_rotating"]
                delta = final - b[name]
                for term, samples in (
                    ("rotation", delta),
                    ("shift", final - b["coarse_rotating"]),
                    ("rotation_shift", delta - b["coarse_rotating"] + b["coarse"]),
                ):
                    z = r["terms"][name][term]
                    np.testing.assert_allclose(samples.mean(axis=0), z["slice_means"], atol=1e-12)
                    self.assertAlmostEqual(samples[:, 2].std(ddof=1) / math.sqrt(8), z["SE"])
                    self.assertEqual(samples.shape, (8, 3))
        altered = copy.deepcopy(self.gas["rows"])
        altered[-1]["terms"]["fine"]["rotation"]["SE"] = 1.0
        altered[1]["terms"]["smooth"]["shift"]["SE"] = 1.0
        self.assertFalse(mesh.assess(altered)["negative_400"]["fine"])
        self.assertFalse(mesh.assess(altered)["gas_shift"])

    def test_hidden_mode_and_symmetry(self):
        x = np.linspace(-1, 1, 513)
        np.testing.assert_allclose(witness.polar(x), eval_legendre(4, x) ** 2, atol=1e-13)
        self.assertLessEqual(float(witness.polar(x).max()), 1.0)
        peak = self.probe["peak_A"]
        for a, b, _, _ in self.rule:
            self.assertLess(witness.mode(peak, a, b), 1e-26)
        self.assertEqual(witness.mode(peak, 1.0, -1.0), 1.0)
        for r in [1.8, 2.4, 5.5, 19]:
            self.assertEqual(witness.mode(r, 1.0, 1.0), 0)
        np.testing.assert_allclose(witness.mode(3.2, x, 0.2), witness.mode(3.2, -0.2, -x))
        lock = self.context.design
        nodes = lock["rule"]["length_A"]
        ref = lock["rigid_A"]
        for w, z in zip(self.context.weights[[0, -1]], self.probe["factors"], strict=True):
            val = sum(
                w[i] * w[j] * ((a + b) / 2 - ref) / (nodes[-1] - ref)
                for i, a in enumerate(nodes)
                for j, b in enumerate(nodes)
            )
            self.assertAlmostEqual(val, z)

    def test_independent_classical_trace(self):
        # Direct tensor products on the two polar cells, counting each ordered pair once.
        x, w = np.polynomial.legendre.leggauss(18)
        c = self.context
        base = angular.Surface(c.design["r_A"], c.surfaces["high_rigid"] + c.composite[:, :, 0, 2], 2, 3)
        amplitude = 8 * self.probe["factors"][0]
        actual = witness.Changed(base, amplitude).classical(400)
        edges = [0.0, base.bins[0][0], 1.0]
        step = np.diff(base.r)[:, None] / 2
        r = base.r[:-1, None] + step * (x + 1)
        plain = base.spline(r.ravel())
        factor = amplitude * witness.shell(r.ravel()) / 400
        trace = np.zeros(r.size)
        for a in range(2):
            for b in range(2):

                def direction(i):
                    width = edges[i + 1] - edges[i]
                    return eval_legendre(4, edges[i] + (x + 1) * width / 2) ** 2, w * width / 2

                u, p = direction(a)
                v, q = direction(b)
                delta = np.outer(factor, (u[:, None] + v).ravel() / 2)
                for j in range(3):
                    trace += (
                        (-np.expm1(-plain[3 * (a + b) + j, :, None] / 400 - delta))
                        @ np.outer(p, q).ravel()
                        / 3
                    )
        expected = (
            2
            * math.pi
            / fluid.MOLAR
            * (base.r[0] ** 3 / 3 + np.sum(w * step * r * r * trace.reshape(r.shape)))
        )
        self.assertAlmostEqual(actual, expected, places=9)

    def test_counterfactual_blocks_and_refusal(self):
        controls = self.gas["rows"][-1]
        blocks = {k: np.array(v) for k, v in self.probe["blocks"].items()}
        for key, saved in (("average0", "coarse"), ("rotating0", "coarse_rotating")):
            np.testing.assert_allclose(blocks[key], controls["blocks"][saved], rtol=0, atol=1e-10)
        self.assertEqual(witness.checks(self.probe["rows"]), self.probe["checks"])
        for row in self.probe["rows"]:
            label = str(row["amplitude_K"])
            diff = blocks["rotating" + label] - blocks["average" + label]
            change = diff - blocks["rotating0"] + blocks["average0"]
            for values, term in ((diff, "rotation"), (change, "paired_change")):
                self.assertAlmostEqual(values[:, 2].mean(), row[term]["mean"])
                self.assertAlmostEqual(values[:, 2].std(ddof=1) / math.sqrt(8), row[term]["SE"])
            self.assertEqual(
                row["signs"],
                [witness.sign({"mean": z.mean(), "SE": z.std(ddof=1) / math.sqrt(8)}) for z in diff.T],
            )
        self.assertRaises(DomainError, witness.checks, self.probe["rows"][1:])
        self.assertEqual(witness.sign({"mean": 3, "SE": 1}), 0)

    def test_only_mesh_predictions_enter_diagnostics(self):
        data = score.diagnostics({"species": "H2", "B2_cm3_mol": [[r["T_K"], 0.0] for r in self.gas["rows"]]})
        self.assertFalse(any("witness" in k for k in data))
        for name in mesh.METHODS:
            for row in self.gas["rows"]:
                estimate = data["angular_response/" + name]["rows"][str(row["T_K"])]["error"]
                self.assertEqual(estimate, row["quantum"][name + "_rotating"]["mean"])
        for record in (self.support, self.gas, self.probe):
            self.assertFalse(record["writes_to_chemdb"] or record["admitted"] or record["grants"])
            self.assertEqual(record["colour"], "Estimated")


if __name__ == "__main__":
    unittest.main()
