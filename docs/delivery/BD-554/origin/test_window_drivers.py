"""Controls for mixed hydrogen fields, their joint perturbation and all 50 predeclared screens."""

import copy
import math
import statistics
import subprocess
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.integrate import quad
from scipy.interpolate import PchipInterpolator

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_gas as gas
import score
import stretch_angles
import window_drivers as drivers
import window_paths as paths
from study import DomainError, read_json


class Replacements(unittest.TestCase):
    def test_five_terms_and_physical_endpoints(self):
        cfg, data, _ = score.hydrogen_excitation()
        ctx = stretch_angles.inputs()
        parts = drivers.components(cfg, data, ctx)
        ci, common, motion = parts
        dz = np.array(data["interaction_K"])
        # Derive the replacement from the 5Z MP2 split and independently archived steps.
        five = np.array([c["energies_K"] for c in score.load_diagnostic("H2.5z.json")["curves"]])
        six = score.hydrogen_six()[1]
        expected = [
            five[..., 0] + six["rhf_step_K"] - dz[..., 4],
            five[..., 1] - five[..., 0] + six["step_K"] - (dz[..., 5] - dz[..., 4]),
            ctx.surfaces["high_rigid"] - five[..., 1] - (dz[..., 7] - dz[..., 5]),
            ctx.composite[:, :, 0, 2],
        ]
        np.testing.assert_allclose(common, expected, rtol=0, atol=1e-10)
        np.testing.assert_array_equal(ci, dz[..., 8])
        for i, (_, fields) in enumerate(gas.references(cfg, data)):
            grids, error = drivers.substitute(parts, i, fields, 1e-10)
            self.assertLess(error, 1e-10)
            for bit, term in zip([1, 2, 4, 8, 16], [*common, motion[..., i]], strict=True):
                for mask in range(32):
                    if not mask & bit:
                        np.testing.assert_allclose(
                            grids[..., mask + bit] - grids[..., mask], term, atol=1e-10, rtol=0
                        )
            np.testing.assert_allclose(
                grids[..., 7],
                fields["post"] - ctx.composite[:, :, 0, 2] - ctx.composite[:, :, i + 1, 2],
                rtol=0,
                atol=1e-10,
            )
        self.assertRaises(DomainError, drivers.substitute, parts, -1, fields, 1e-10)
        common[0, 2, 7] += 1e-5
        self.assertRaises(DomainError, drivers.substitute, parts, 5, fields, 1e-10)

    def test_rebuild_cubics_after_switching(self):
        knots = np.array([1.8, 2.4, 2.7, 3.0, 6.7, 19])
        a = np.array([2.0, 0.0, 2.0, 1.0, 0.0, -1.0])
        b = np.array([-1.0, -2.0, 1.0, 4.0, -2.0, 1.0])
        grid = np.array([a, b, a + b]).T[None, :, :] + np.arange(9)[:, None, None]
        spline = PchipInterpolator(knots, grid, axis=1)
        r = np.array([[0, 1.7999, 1.8, 2.41, 2.62, 3, 18.9999, 19, 20]])
        cells = np.arange(9)[None, :]
        values = drivers.actions(spline, r, cells, 100)
        self.assertTrue(np.isposinf(values[0, :2]).all())
        self.assertTrue((values[0, -2:] == 0).all())
        for j in range(2, 7):
            for k in range(3):
                self.assertAlmostEqual(
                    values[0, j, k] * 100, PchipInterpolator(knots, grid[j, :, k])(r[0, j]), places=12
                )
        self.assertGreater(abs(values[0, 4, 2] * 100 - values[0, 4, :2].sum() * 100 + 4), 1e-3)
        self.assertRaises(DomainError, drivers.actions, spline, r, -cells, 100)

    def test_joint_switch_with_signed_weights_and_core(self):
        rng = np.random.default_rng(445)
        u = rng.uniform(-0.5, 1, (5, 64, 4))
        u[0, 3, 2] = np.inf
        u[1, ::2, 0] = np.inf
        weights = np.array([2, -1, 1.2, -0.4, 0.7])
        labels = rng.integers(0, 5, (5, 64))
        delta = rng.uniform(-0.1, 0.1, (5, 64))
        delta[labels == 4] = 0
        delta[3] = 0
        delta[4] = 0
        labels[4, :2] = [0, 3]
        delta[4, :2] = [-0.2, 0.2]
        values, error = drivers.measure(u, delta, labels, weights)
        self.assertLess(error, 1e-12)
        for j, stride in enumerate((4, 2, 1)):
            for i in range(4):
                a = u[:, ::stride, i]
                d = delta[:, ::stride]
                for k, mark in enumerate(([0], [2, 3], [0, 1, 2, 3])):
                    part = d * np.isin(labels[:, ::stride], mark)

                    def derivative(lam, a=a, d=d, part=part):
                        f = a + lam * d
                        return weights @ (
                            np.exp(-f.mean(axis=1)) * part.mean(axis=1) - (np.exp(-f) * part).mean(axis=1)
                        )

                    self.assertAlmostEqual(values[i, j, k], quad(derivative, 0, 1)[0], places=13)
        delta[labels == 4] = 0.01
        self.assertRaises(DomainError, drivers.measure, u, delta, labels, weights)

    def test_required_caps(self):
        self.assertEqual(paths.protocol()["cumulative_s"], 3600)
        for args in ([], ["--spent-s", "3600"], ["--spent-s", "-1"]):
            proc = subprocess.run(
                [sys.executable, "-IB", "-Werror", drivers.__file__, *args],
                check=False,
                capture_output=True,
                timeout=25,
            )
            self.assertEqual(proc.returncode, 2)
            self.assertEqual(proc.stdout, b"")
            self.assertEqual(read_json(proc.stderr)["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = drivers.archived()
        cls.old = score.load_diagnostic(paths.RAW)
        cls.base = score.load_diagnostic(gas.ARCHIVE)
        cls.plan = paths.protocol()

    def test_exact_paired_attribution_and_gates(self):
        counts = {"sign": [0, 0], "electronic": [0, 0], "correlation": [0, 0], "rotation": [0, 0]}

        def check_stat(want, x):
            # Use the scalar sample variance of eight paired values.
            for v, r in ((x[:, 2], want), (x[:, 2] - x[:, 1], want["last"])):
                self.assertAlmostEqual(r["mean"], statistics.mean(v), places=13)
                self.assertAlmostEqual(r["SE"], statistics.stdev(v) / math.sqrt(8), places=13)

        def passed(x):
            mean, last = x[:, 2], x[:, 2] - x[:, 1]
            return (
                statistics.mean(mean) > 3 * statistics.stdev(mean) / math.sqrt(8)
                and abs(statistics.mean(last)) + 3 * statistics.stdev(last) / math.sqrt(8) <= 0.001
            )

        for row in self.data["rows"]:
            for method in ("scaled", "linear"):
                entry = row[method]
                v = np.array(entry["blocks"])
                u = v[..., 1] - v[..., 0]
                phi = []
                for j, name in enumerate(
                    ["RHF", "MP2_correlation", "CCSD_T_minus_MP2", "ground_bond", "centrifugal"]
                ):
                    block = entry["terms"][name]
                    effect = np.zeros_like(v[0])
                    for mask in range(32):
                        if mask & (1 << j):
                            continue
                        dv = v[mask | (1 << j)] - v[mask]
                        # The number of paths reaching this predecessor is k! (4-k)!.
                        count = mask.bit_count()
                        effect += dv * math.factorial(count) * math.factorial(4 - count) / 120
                        check_stat(block["marginals"][str(mask)], dv[..., 1] - dv[..., 0])
                    for k, b in enumerate(["inner", "outer", "total"]):
                        check_stat(block["contribution"][b], effect[..., k])
                    phi.append(effect[..., 1] - effect[..., 0])
                    check_stat(block["contribution"]["outer_minus_inner"], phi[-1])
                change = u[-1] - u[0]
                np.testing.assert_allclose(sum(phi), change, atol=1e-13, rtol=0)
                check_stat(entry["group_interaction"]["outer_minus_inner"], (u[-1] - u[7]) - (u[24] - u[0]))
                comparisons = {
                    "electronic": [sum(phi[:3]) - 0.75 * change],
                    "rotation": [change / 10 - phi[4], change / 10 + phi[4]],
                }
                if row["T_K"] == 300:
                    comparisons["sign"] = [x for i in (0, 8, 16, 24) for x in (-u[i], u[i + 7])]
                    comparisons["correlation"] = [phi[1], *[phi[1] - phi[j] for j in (0, 2, 3, 4)]]
                self.assertEqual(set(entry["tests"]), set(comparisons))
                for name, series in comparisons.items():
                    reports = list(entry["tests"][name].values())
                    for x, r in zip(series, reports, strict=True):
                        check_stat(r["contrast"], x)
                        self.assertEqual(r["passed"], passed(x))
                    hits = [passed(x) for x in series]
                    if name == "rotation":
                        hits = [all(hits)]
                    counts[name][0] += len(hits)
                    counts[name][1] += sum(hits)
        for name, (tested, correct) in counts.items():
            self.assertEqual(self.data["tests"][name], {"tested": tested, "passed": correct})
        self.assertEqual(sum(v[0] for v in counts.values()), 50)
        self.assertEqual(self.data["passed"], all(a == b for a, b in counts.values()))

    def test_refuse_relabelled_or_unpaired_archive(self):
        record = copy.deepcopy(self.data)
        item = record["rows"][0]["scaled"]
        for obj, k, val in [
            (record, "admitted", True),
            (record, "passed", not record["passed"]),
            (record["rows"][0], "max_closure", 1.1e-11),
            (item["blocks"][0][1][0], 0, 0.2),
            (item["blocks"][11][7][1], 2, 0.3),
            (item["orderings"][2], "SE", True),
        ]:
            old = obj[k]
            obj[k] = val
            self.assertRaises(DomainError, drivers.verify, record, self.plan, self.old, self.base)
            obj[k] = old


if __name__ == "__main__":
    unittest.main()
