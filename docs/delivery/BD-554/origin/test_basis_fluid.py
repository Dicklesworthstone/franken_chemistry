"""Paired isotherm checks against both electronic meshes and fresh canonical samples."""

import copy
import hashlib
import math
import sys
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import basis_fluid as analysis
import fluid
import increment
import matched_fluid as protocol
import score
import virial
import windows
from study import DomainError, read_json

DATA = HERE / "diagnostics"


class Comparison(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.blob = (DATA / "N2.pair.windows.json").read_bytes()
        cls.raw = read_json(cls.blob)

    def test_common_interactions(self):
        primary = virial.frozen("N2", "primary")
        larger = read_json((DATA / "N2.grid.json").read_bytes())
        correction = score.load_diagnostic("bond.json")
        for (identity, pair, grid, _), record in zip(protocol.cases(), [primary, larger], strict=True):
            angle, mp2 = increment.mesh(record)
            knots = np.array(grid["knots"])
            self.assertEqual(knots[-1], 9)
            self.assertEqual(grid["knots"], primary["r_A"][:-2])
            # Evaluate every polynomial at both ends and every interior quadrature node.
            a, b, c, d = np.moveaxis(np.asarray(grid["polynomials"]), -1, 0)
            expected = (mp2 + correction["delta_K"])[:, :-2]
            h = np.diff(knots)
            np.testing.assert_allclose(d, expected[:, :-1], rtol=0, atol=1e-12)
            np.testing.assert_allclose(((a * h + b) * h + c) * h + d, expected[:, 1:], rtol=0, atol=1e-9)
            nodes, weights = np.polynomial.legendre.leggauss(16)
            x = (nodes + 1) * h[:, None] / 2
            u = ((a[..., None] * x + b[..., None]) * x + c[..., None]) * x + d[..., None]
            np.testing.assert_allclose(u.ravel(), pair.u, rtol=1e-12, atol=1e-9)
            # The direct Mayer integral is independent of the chosen density closure.
            actual = pair.state(100).b2 / fluid.MOLAR
            shell = (1 - np.exp(-u / 100)) * (knots[:-1, None] + x) ** 2
            radial = (shell @ weights) @ (h / 2)
            direct = 2 * math.pi * (knots[0] ** 3 / 3 + angle[:, -1] @ radial)
            self.assertAlmostEqual(actual, direct / fluid.MOLAR, places=10)
            self.assertEqual(identity["basis"], "TZ" if record is primary else "QZ")

    def test_independent_streams(self):
        old = {j["seed"] for t in (131, 135, 139) for j in windows.tasks(t)}
        new = {j["seed"] for _, _, _, jobs in protocol.cases() for j in jobs}
        self.assertEqual(len(new), 512)
        self.assertFalse(old & new)
        for sample, (_, _, grid, jobs) in zip(self.raw["systems"], protocol.cases(), strict=True):
            indices = [0, 2, 20, 160, 208]
            replay = windows.run(grid, [jobs[j] for j in indices])
            for j, row in zip(indices, replay, strict=True):
                np.testing.assert_allclose(sample["rows"][j]["blocks"], row["blocks"], rtol=1e-11, atol=1e-9)

    def test_both_systems(self):
        result = analysis.diagnose(self.blob)
        self.assertEqual(result, score.load_diagnostic("basis-fluid.json"))
        self.assertEqual(result["input_sha256"], hashlib.sha256(self.blob).hexdigest())
        self.assertEqual(result["bond_sha256"], score.DIAGNOSTICS["bond.json"])
        self.assertTrue(result["finite_boxes_only"] and result["post_reveal"])
        self.assertFalse(result["admitted"] or result["writes_to_chemdb"] or result["grants"])
        self.assertEqual(set(result["systems"]), {"TZ", "QZ"})
        for box in result["systems"].values():
            p = np.array(box["primary"]["probability"])
            self.assertAlmostEqual(sum(p), 1)
            self.assertAlmostEqual(sum(p[:38]), 0.5)
            self.assertAlmostEqual(
                -math.log(2 * p[0]) * 100 * fluid.PA_PER_K_A3 / 18.5**3,
                box["primary"]["pressure_Pa"],
                places=6,
            )
            self.assertEqual(box["all_peaks_resolved"], analysis.resolved(box))
        for name, test in result["QZ_minus_TZ"].items():
            tz, qz = (result["systems"][k] for k in ("TZ", "QZ"))
            self.assertEqual(test["simulation"], qz["primary"][name] - tz["primary"][name])
            self.assertAlmostEqual(test["SE"], math.sqrt(sum(b["block_SE"][name] ** 2 for b in (tz, qz))))
            self.assertEqual(
                test["resolved"],
                tz["all_peaks_resolved"]
                and qz["all_peaks_resolved"]
                and abs(test["simulation"]) > 3 * test["SE"],
            )

    def test_fail_closed(self):
        def case(x, y):
            return {
                "primary": {"p": x, "resolved": True},
                "closure": {"p": y},
                "block_SE": {"p": 0.0},
                "seed_runs": [{"resolved": True} for _ in range(2)],
                "chronological_halves": [{"resolved": True} for _ in range(2)],
                "jackknife_resolved_count": 16,
            }

        a, b = case(10, 10), case(20, 21)
        self.assertTrue(analysis.contrast(a, b, "p")["reproduced"])
        for x, y in [(10, 10), (20, 21.1), (20, 9)]:
            self.assertFalse(analysis.contrast(a, case(x, y), "p")["reproduced"])
        b["block_SE"]["p"] = 4
        self.assertFalse(analysis.contrast(a, b, "p")["resolved"])
        b["block_SE"]["p"] = 0
        b["jackknife_resolved_count"] = 15
        self.assertFalse(analysis.contrast(a, b, "p")["resolved"])
        for field in ["seed_runs", "chronological_halves"]:
            bad = case(20, 20)
            bad[field][0]["resolved"] = False
            self.assertFalse(analysis.contrast(a, bad, "p")["reproduced"])

    def test_cannot_swap(self):
        first, second = self.raw["systems"]
        for changed in [
            second,
            {**first, "rows": second["rows"]},
            {**first, "grid_sha256": second["grid_sha256"]},
            {**first, "basis": "QZ"},
        ]:
            with self.assertRaises(DomainError):
                list(analysis.samples({**self.raw, "systems": [changed, second]}))
        for key, bad in [("admitted", 0), ("cutoff_A", 14), ("bond_sha256", "changed")]:
            with self.assertRaises(DomainError):
                list(analysis.samples({**self.raw, key: bad}))
        raw = copy.deepcopy(self.raw)
        raw["systems"][1]["rows"][0]["blocks"][0][0] = 0.01
        with self.assertRaises(DomainError):
            list(analysis.samples(raw))


if __name__ == "__main__":
    unittest.main()
