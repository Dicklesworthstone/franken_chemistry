"""Independent quadrature, fragment reconstruction and failure cases for the polar test."""

import copy
import hashlib
import json
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.special import eval_legendre, roots_jacobi

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fluid
import offgrid
import offgrid_check as audit
import score
import stretch_basis as plan
import stretch_basis_check as basis
from study import DomainError


class AngularRule(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock = offgrid.protocol()
        cls.grid = cls.lock["orientations"][:12]

    def test_rule_including_poles(self):
        a, b, phi, w = np.array(self.grid).T
        np.testing.assert_allclose(np.unique(a), [*roots_jacobi(4, 1, 1)[0][2:], 1], atol=1e-14)
        self.assertTrue((w > 0).all())
        for k in range(0, 9, 2):
            for j in range(0, 9, 2):
                v = (a**k * b**j + b**k * a**j) / 2
                self.assertAlmostEqual(w @ v, 1 / ((k + 1) * (j + 1)), places=13)
        for k in range(1, 6):
            self.assertAlmostEqual(w @ ((1 - a * a) * (1 - b * b) * np.cos(k * phi)), 0, places=13)
        self.assertAlmostEqual(w @ ((eval_legendre(4, a) ** 2 + eval_legendre(4, b) ** 2) / 2), 1 / 9)
        self.assertEqual((a[-1], b[-1]), (1, 1))
        self.assertEqual(len(set(map(tuple, self.lock["jobs"]))), 114)

    def test_unlike_polar_angles_use_both_bond_assignments(self):
        jobs = self.lock["jobs"]
        for r in offgrid.RADII:
            for i, (a, b, *_) in enumerate(self.grid):
                self.assertIn(["rigid", i, r, 0, 0], jobs)
                self.assertIn(["hold", i, r, 0, 1], jobs)
                self.assertEqual(["hold", i, r, 1, 0] in jobs, a != b)

    def test_all_thermal_and_component_limits(self):
        for j in (0, 1):
            x = np.array(self.lock["transferred_K"])[:, j]
            for k in range(7):
                for term in range(3):
                    bad = x.copy()
                    bad[:, k, term] += 5
                    row = audit.compare(self.lock, j, bad)
                    for key in ("coarse", "transfer"):
                        self.assertEqual(row[key]["misses"], [[k, term]])
                        self.assertFalse(row[key]["within"])
        changed = copy.deepcopy(self.lock)
        changed["transferred_K"][2][0][4][1] += 0.01
        self.assertRaises(DomainError, audit.compare, changed, 0, x)

    def test_axial_normalization_and_refusal(self):
        values = np.zeros((1, 7, 3))
        for amp in (-8, -3, 3, 8):
            values[0, :, 2] = np.asarray(self.lock["pole_K"]) + amp * np.array(self.lock["factors"])
            outcome = audit.probe(self.lock, values)
            np.testing.assert_allclose(outcome["equivalent_K"], amp)
            self.assertEqual(outcome["within"], abs(amp) < 4)
        self.assertRaises(DomainError, audit.replay, {"replay": False})

    def test_hidden_mode_at_both_radii(self):
        # Integrate the individual bond displacements and all 12 directions,
        # independently of the analytic mean used in the diagnostic.
        a, b, _, w = np.array(self.grid).T
        polar = (eval_legendre(4, a) ** 2 + eval_legendre(4, b) ** 2) / 2
        lengths = self.lock["rule"]["length_A"]
        fixed = self.lock["rigid_A"]
        for j, r in enumerate(offgrid.RADII):
            t = (r - 2.4) / 3.1
            scale = 64 * t**3 * (1 - t) ** 3 * (w @ polar)
            bond = np.array(
                [
                    sum(
                        p * q * ((x + y) / 2 - fixed) / (lengths[-1] - fixed)
                        for p, x in zip(weights, lengths, strict=True)
                        for q, y in zip(weights, lengths, strict=True)
                    )
                    for weights in self.lock["weights"]
                ]
            )
            bond[1:] -= bond[0]
            direct = np.array(self.lock["transferred_K"])[:, j].copy()
            direct[:, :, 2] += 8 * scale * bond
            result = audit.hidden_change(self.lock, audit.compare(self.lock, j, direct))
            for key, amp in (("plus_four_K", 4), ("plus_eight_K", 8), ("direct_minus_predicted_K", 8)):
                np.testing.assert_allclose(result[key], amp * scale * bond, atol=1e-13, rtol=0)

    def test_classical_nonlinearity(self):
        weights = np.array([0.25, 0.75])
        fixed = np.array([-25.0, 15.0])
        shifts = np.array([[1.0, -2.0, 3.0], [-1.0, 4.0, -5.0]])
        out = audit.trace(2.7, [100, 400], weights, fixed, shifts)
        for j, t in enumerate((100, 400)):

            def integral(k, t=t):
                return (
                    2
                    * math.pi
                    * 2.7**2
                    / fluid.MOLAR
                    * sum(
                        w * (1 - math.exp(-(u + r[0] + (r[k] if k else 0)) / t))
                        for w, u, r in zip(weights, fixed, shifts, strict=True)
                    )
                )

            self.assertAlmostEqual(out["ground"][j], integral(0), places=13)
            self.assertAlmostEqual(out["rotation"][j], integral(j + 1) - integral(0), places=13)


class Ledger:
    def __init__(self, *rows):
        self.raw = b"".join(json.dumps(z).encode() + b"\n" for z in rows)
        self.digest = hashlib.sha256(self.raw).hexdigest()

    def read_bytes(self):
        return self.raw


class ElectronicResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock = dict(offgrid.protocol(), _digest=score.DIAGNOSTICS[offgrid.LOCK])
        cls.raw = score.load_diagnostic(offgrid.RAW)
        cls.data = basis.records(cls.raw, cls.lock, schema=offgrid.SCHEMA)
        cls.result = score.load_diagnostic(offgrid.SCORE)

    def test_recover_partial_bases(self):
        row, other = self.raw["rows"][:2]

        def five(z):
            return z | {"hartree": {"five": z["hartree"]["five"]}, "wall_s": 1}

        pair = {tuple(row["job"]): row}

        def restore(rows, digest=None, t=520):
            source = Ledger(*rows)
            return plan.recover_five(self.lock, t, source, digest or source.digest, pair)

        self.assertEqual(list(restore([five(row), five(other)])), [tuple(other["job"])])
        self.assertRaises(DomainError, restore, [five(other)], "a" * 64)
        self.assertRaises(DomainError, restore, [five(other)], t=0)
        mismatch = copy.deepcopy(five(row))
        mismatch["hartree"]["five"][2][0] -= 1e-4
        for rows in (
            [mismatch, five(other)],
            [five(row)],
            [five(other), five(other)],
            [other],
            [five(other) | {"lock": score.DIAGNOSTICS[plan.LOCK]}],
            [five(other) | {"job": ["hold", 1, 4.0, 0, 0]}],
        ):
            self.assertRaises(DomainError, restore, rows)
        source = Ledger(five(other))
        self.assertRaises(DomainError, plan.restored, self.lock, 520, source, source.digest)

    def test_ledger_binding_and_resource_charge(self):
        first = self.raw["rows"][0]
        for change in (
            {"lock": score.DIAGNOSTICS[plan.LOCK]},
            {"recovered_five": 115},
            {"previous_five_sha256": "x"},
            {"previous_s": 0, "recovered_five": 1, "previous_five_sha256": "a" * 64},
            {"previous_s": self.raw["elapsed_s"]},
            {"incore_cc": 1},
            {"rows": self.raw["rows"][::-1]},
            {"schema": plan.SCHEMA},
        ):
            self.assertRaises(DomainError, basis.records, self.raw | change, self.lock, schema=offgrid.SCHEMA)
        row = first.copy()
        row.pop("lock")
        self.assertRaises(DomainError, basis.validate, row, first["job"], self.lock)
        self.assertRaises(DomainError, basis.validate, first | {"wall_s": 2850}, first["job"], self.lock)

    def test_each_control_can_fail(self):
        self.assertTrue(self.result["numerics"])
        for test in self.result["controls"]:
            data = copy.deepcopy(self.data)
            data[tuple(test["job"])]["qz"][1] += 0.02
            self.assertEqual(sum(not c["within"] for c in audit.controls(self.lock, data)), 1)
        self.assertRaises(DomainError, audit.replay, self.result | {"numerics": False})

    def test_direct_from_fragment_energies(self):
        rows = {tuple(z["job"]): z["hartree"] for z in self.raw["rows"]}

        def energies(job):
            def cp(k, n):
                left, right, pair = rows[job][k]
                return (pair[n] - left[n] - right[n]) * self.lock["hartree_K"]

            x, y = cp("five", 1), cp("qz", 3) - cp("qz", 1)
            return np.array([x, y, x + y])

        for j, r in enumerate((*offgrid.RADII, offgrid.PEAK)):
            indices = range(12) if j < 2 else [11]
            for i in indices:
                a, b, *_ = self.lock["orientations"][i]
                fixed = energies(("rigid", i, r, 0, 0))
                x = energies(("hold", i, r, 0, 0))
                y = energies(("hold", i, r, 1, 1))
                xy = energies(("hold", i, r, 0, 1))
                yx = xy if a == b else energies(("hold", i, r, 1, 0))
                values = np.array(
                    [p * p * x + q * q * y + p * q * (xy + yx) - fixed for p, q in self.lock["weights"]]
                )
                values[1:] -= values[0]
                if j < 2:
                    expected = self.result["rows"][j]["direct_K"][i]
                else:
                    expected = self.result["probe"]["direct_K"]
                    values = values[:, 2]
                np.testing.assert_allclose(values, expected, atol=1e-10, rtol=0)

    def test_frozen_result(self):
        blob = (HERE / "diagnostics" / offgrid.RAW).read_bytes()
        self.assertEqual(self.result, audit.evaluate(blob))
        self.assertEqual(score.hydrogen_offgrid(), (offgrid.protocol(), self.result))
        # The original ledger was unavailable after reboot. Charge the first
        # attempt even though no earlier electronic rows could be recovered.
        self.assertEqual(self.raw["previous_s"], 700)
        self.assertEqual(self.raw["recovered"] + self.raw["recovered_five"], 0)
        self.assertTrue(self.raw["incore_cc"])
        self.assertFalse(self.result["admitted"])
        self.assertEqual(self.result["grants"], [])
        self.assertFalse(self.result["writes_to_chemdb"])
        self.assertEqual(self.result["T_K"], [100, 150, 200, 250, 300, 400])
        self.assertEqual(
            self.result["replay"],
            self.result["numerics"]
            and all(not r[k]["misses"] for r in self.result["rows"] for k in ("coarse", "transfer")),
        )


if __name__ == "__main__":
    unittest.main()
