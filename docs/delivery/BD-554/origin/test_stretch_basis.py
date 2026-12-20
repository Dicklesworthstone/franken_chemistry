"""Independent checks for the displaced high-basis calculation and its consumers."""

import copy
import hashlib
import json
import math
import sys
import unittest
from io import BytesIO
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import score
import stretch_basis as plan
import stretch_basis_check as response
import stretch_basis_paths as paths
from study import DomainError


class Design(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock = plan.protocol()

    def test_training_separation(self):
        jobs = self.lock["jobs"]
        self.assertEqual(len({tuple(j) for j in jobs}), 246)
        self.assertEqual(
            [sum(j[0] == k for j in jobs) for k in ("train", "rigid", "repeat", "hold")], [180, 3, 3, 60]
        )
        self.assertTrue(all(j[0] == "train" for j in jobs[:180]))
        self.assertEqual(len(set(plan.TRAIN) | set(plan.HOLD)), 12)
        self.assertEqual(sorted(j[0] for j in self.lock["reserved"]), sorted(list(range(9)) * 2))
        for tag in ("train", "hold"):
            for i in range(9):
                cells = [(r, j, k) for mode, a, r, j, k in jobs if mode == tag and a == i]
                for r in {v[0] for v in cells}:
                    expected = {(0, 0), (1, 1), (0, 1)}
                    if 3 <= i <= 5:
                        expected.add((1, 0))
                    self.assertEqual({(a, b) for t, a, b in cells if t == r}, expected)

    def test_angular_exchange(self):
        # A mixed displacement at unequal polar angles cannot be filled by exchange.
        for i in range(9):
            pairs = {("m", i, 3.0, j, k): 2 * j + k for j, k in ((0, 0), (0, 1), (1, 1))}
            if 3 <= i <= 5:
                self.assertRaises(KeyError, response.field, pairs, self.lock, "m", i, 3.0)
                pairs["m", i, 3.0, 1, 0] = 2
            field = response.field(pairs, self.lock, "m", i, 3.0)
            self.assertEqual(field[1, 0], 2 if 3 <= i <= 5 else 1)
            self.assertEqual(field[0, 1], 1)

    def test_weighted_projection_and_rotation(self):
        v = np.array([[[4.0, -3.0], [7.0, 2.0]], [[2.0, -0.5], [6.0, 8.0]]])
        weights = np.column_stack((np.linspace(0, 1, 7), np.linspace(1, 0, 7)))
        result = response.project(v, weights)
        expected = []
        for x, y in weights:
            a = x * x * v[0, 0] + x * y * (v[0, 1] + v[1, 0]) + y * y * v[1, 1]
            expected.append([*a, a.sum()])
        expected = np.array(expected)
        expected[1:] -= expected[0].copy()
        np.testing.assert_allclose(result, expected, atol=1e-12)
        np.testing.assert_allclose(result, response.project(v.swapaxes(0, 1), weights), atol=1e-12)
        np.testing.assert_allclose(result[1:], response.project(v + 19, weights)[1:], atol=1e-12)
        self.assertRaises(DomainError, response.project, v, weights.T)

    def test_mixed_radial_law_and_continuation(self):
        x = np.array(plan.TRAIN)
        r = np.sort(np.unique([*plan.TRAIN, *plan.HOLD, 1.8, 19.0]))
        seed = np.arange(72).reshape(9, 1, 2, 2, 2) - 35
        for n in (5, 6):
            values = seed / x[None, :, None, None, None] ** n
            actual = response.interpolate(x, values, r, n)
            np.testing.assert_allclose(actual, seed / r[None, :, None, None, None] ** n, atol=1e-14)
            column = seed * (x[None, :, None, None, None] - 3)
            restored = response.interpolate(x, column, r, n)
            np.testing.assert_allclose(restored[:, np.searchsorted(r, x)], column, atol=1e-12)
        for t in (np.ones_like(x), x[::-1]):
            self.assertRaises(DomainError, response.interpolate, t, values, r, 6)
        self.assertRaises(DomainError, response.interpolate, x, values, r, 0)

    def test_reconstruct_earlier_shifts(self):
        five, qz, tz, w = response.inputs(self.lock)
        self.assertEqual(tz.shape, (9, 26, 2, 2, 2))
        control, relax, _ = score.hydrogen_stretch()
        averaged = control["CCSD_T_K"]["averaged"]
        old = np.asarray(control["CCSD_T_K"]["rigid"])
        for i, weights in enumerate(w):
            change = np.zeros_like(old)
            for j in (0, 1):
                for k in (0, 1):
                    change += weights[j] * weights[k] * tz[:, :, j, k].sum(axis=2)
            target = averaged - old
            if i:
                target += np.asarray(relax["rotation"]["rows"][i - 1]["shift_K"])
            np.testing.assert_allclose(change, target, rtol=0, atol=1e-9)
        fixed = response.parts(five, qz).sum(axis=-1)
        np.testing.assert_allclose(fixed, five[..., 1] + qz[..., 3] - qz[..., 1], atol=1e-10, rtol=0)

    def test_each_control_can_block_propagation(self):
        zero = np.zeros((18, 7, 3))
        z = zero.copy()
        z[3, 0, 0] = 0.05
        z[4, 6, 2] = 0.005
        test = response.errors(z, zero, self.lock)
        self.assertEqual(test["misses"], [])
        z[3, 0, 0] = np.nextafter(0.05, 1)
        z[4, 6, 2] = np.nextafter(0.005, 1)
        bad = response.errors(z, zero, self.lock)
        self.assertEqual(bad["misses"], [[3, 0, 0], [4, 6, 2]])
        self.assertEqual(bad["shift_hits"], [17, 18, 18])
        self.assertEqual(bad["rotation_hits"], [108, 108, 107])
        self.assertRaises(DomainError, response.errors, z, zero[:1], self.lock)
        models = {"5": zero[None, ...], "6": zero[None, ...]}
        control = {"integrate": True, "numerics": True, "rotation": False}
        fixed = np.ones((1, 18))
        args = (fixed, zero[None, ...], models)
        for key in ("numerics", "integrate"):
            self.assertRaises(DomainError, paths.grids, *args, control | {key: False}, 0)
        self.assertNotIn("rotating", paths.grids(*args, control, 0))
        self.assertIn("rotating", paths.grids(*args, control | {"rotation": True}, 0))

    def test_paired_terms_and_nonlinear_cross(self):
        x = np.arange(24.0).reshape(8, 3)
        v = {
            "transfer": x,
            "mp2": x + 4,
            "increment": x - 1,
            "corrected": x + 5,
            "alternate": x + 7,
            "rotating": x + 6,
            "rotating_alt": x + 11,
            "rotating_transfer": x - 1,
        }
        terms = paths.contrasts(v)
        for k, a in {
            "total": 5,
            "mp2": 5,
            "increment": 0,
            "cross": 2,
            "interpolation": 2,
            "centrifugal": 1,
            "centrifugal_transfer": -1,
            "centrifugal_change": 2,
            "centrifugal_interpolation": 3,
        }.items():
            np.testing.assert_array_equal(terms[k], np.full((8, 3), a))
            self.assertEqual(paths.statistics(terms[k])["SE"], 0)
        self.assertGreater(paths.statistics(x)["SE"], 0)
        self.assertRaises(DomainError, paths.statistics, x[:-1])

    def test_rotating_law_follows_paired_limits(self):
        def estimate(x, se=0):
            return {"mean": x, "SE": se, "last_step": {"within": True}}

        rows = [
            {
                "T_K": t,
                "quantum": {"corrected": estimate(0.2)},
                "changes": {
                    "total": estimate(-0.04),
                    "interpolation": estimate(-0.09),
                    "centrifugal": estimate(0.002),
                    "centrifugal_interpolation": estimate(0.009),
                },
            }
            for t in self.lock["T_K"]
        ]
        self.assertTrue(all(paths.assess(rows, self.lock).values()))
        rows[-1]["changes"]["centrifugal"] = estimate(0.002, 0.001)
        rows[2]["changes"]["interpolation"] = estimate(-0.09, 0.004)
        rows[0]["changes"]["total"] = estimate(-0.05, 0.02)
        verdict = paths.assess(rows, self.lock)
        for key in ("positive_rotation_400", "interpolation", "decrease_100"):
            self.assertFalse(verdict[key])
        for row in rows:
            row["changes"].pop("centrifugal")
        self.assertIsNone(paths.assess(rows, self.lock)["positive_rotation_400"])


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock = plan.protocol()
        cls.raw = score.load_diagnostic(plan.RAW)
        cls.proof = score.load_diagnostic(plan.SCORE)
        cls.reference = response.inputs(cls.lock)

    def test_recovery_with_original_data(self):
        class Ledger(BytesIO):
            def read_bytes(self):
                return self.getvalue()

        row = self.raw["rows"][0] | {"lock": score.DIAGNOSTICS[plan.LOCK]}
        line = json.dumps(row).encode() + b"\n"
        digest = hashlib.sha256(line).hexdigest()
        valid = plan.restored(self.lock, 1000, Ledger(line), digest)
        self.assertEqual(list(valid.values()), [row])
        for lock in ("0" * 64, None):
            other = dict(row)
            if lock is None:
                other.pop("lock")
            else:
                other["lock"] = lock
            data = json.dumps(other).encode() + b"\n"
            self.assertRaises(
                DomainError, plan.restored, self.lock, 1000, Ledger(data), hashlib.sha256(data).hexdigest()
            )
        self.assertRaises(DomainError, plan.restored, self.lock, 0, Ledger(line), digest)
        self.assertRaises(DomainError, plan.restored, self.lock, 1000, Ledger(line), "")
        self.assertRaises(
            DomainError,
            plan.restored,
            self.lock,
            1000,
            Ledger(line * 2),
            hashlib.sha256(line * 2).hexdigest(),
        )
        self.assertRaises(DomainError, plan.restored, self.lock, 1, Ledger(line), digest)

    def test_provenance_and_fragment_refusals(self):
        for key, value in (
            ("admitted", True),
            ("grants", ["x"]),
            ("numerical_only", 1),
            ("post_reveal", False),
            ("writes_to_chemdb", True),
            ("lock", ""),
            ("elapsed_s", 2850),
            ("peak_worker_MiB", 0),
            ("previous_s", -1),
            ("recovered", True),
            ("previous_sha256", "untrusted"),
        ):
            self.assertRaises(DomainError, response.records, self.raw | {key: value}, self.lock)
        original = self.raw["rows"][0]
        for basis in ("five", "qz"):
            row = copy.deepcopy(original)
            row["hartree"][basis].pop(1)
            self.assertRaises(DomainError, response.validate, row, original["job"], self.lock)
            row = copy.deepcopy(original)
            row["hartree"][basis][0][1] += 1e-4
            self.assertRaises(DomainError, response.validate, row, original["job"], self.lock)
        modified = copy.deepcopy(original)
        modified["job"][1] = False
        self.assertRaises(DomainError, response.validate, modified, original["job"], self.lock)
        wrong = self.raw["rows"][:180]
        wrong[1] = wrong[0]
        self.assertRaises(DomainError, response.predict, wrong, self.lock, self.reference)

    def test_independent_thermal_and_fragment_calculation(self):
        # Reconstruct the held responses from all three electronic energies, never from fitted deltas.
        fields = {}
        factor = self.lock["hartree_K"]
        five, qz, _, weights = self.reference
        for row in self.raw["rows"]:
            tag, i, r, j, k = row["job"]
            if tag != "hold":
                continue
            idx = self.lock["r_A"].index(r)
            a, b, c = row["hartree"]["five"]
            m = (c[1] - (a[1] + b[1])) * factor - five[i, idx, 1]

            def increment(u):
                return u[3] - u[1]

            a, b, c = row["hartree"]["qz"]
            corr = (increment(c) - increment(a) - increment(b)) * factor - increment(qz[i, idx])
            fields[i, r, j, k] = np.array([m, corr, m + corr])
            if self.lock["orientations"][i][0] == self.lock["orientations"][i][1]:
                fields[i, r, k, j] = fields[i, r, j, k]
        for pose, (i, r) in enumerate(self.lock["reserved"]):

            def average(w, i=i, r=r):
                x, y = w
                return (
                    x * x * fields[i, r, 0, 0]
                    + x * y * (fields[i, r, 0, 1] + fields[i, r, 1, 0])
                    + y * y * fields[i, r, 1, 1]
                )

            avg = average(weights[0])
            expected = [avg, *[average(w) - avg for w in weights[1:]]]
            np.testing.assert_allclose(self.proof["actual_K"][pose], expected, atol=1e-9, rtol=0)

    def test_frozen_predictions_and_eligibility(self):
        prediction = score.load_diagnostic(plan.PRED)
        self.assertEqual(response.predict(self.raw["rows"][:180], self.lock, self.reference), prediction)
        self.assertRaises(DomainError, response.predict, self.raw["rows"], self.lock, self.reference)
        self.assertEqual(response.evaluate((HERE / "diagnostics" / plan.RAW).read_bytes()), self.proof)
        actual = np.array(self.proof["actual_K"])
        for k, y in prediction["predictions_K"].items():
            delta = y - actual
            limits = np.maximum(abs(actual) * 0.10, np.array([0.05] + [0.005] * 6)[None, :, None])
            misses = np.argwhere(abs(delta) > limits).tolist()
            result = self.proof["results"][k]
            self.assertEqual(result["misses"], misses)
            np.testing.assert_array_equal(delta, result["errors_K"])
            np.testing.assert_array_equal(limits, result["limit_K"])
        for mode in ("rigid", "repeat"):
            raw = copy.deepcopy(self.raw)
            row = next(item for item in raw["rows"] if item["job"][0] == mode)
            row["hartree"]["five"][2][1] += 1e-5
            failed = response.evaluate(json.dumps(raw).encode())
            self.assertFalse(failed["integrate"] or failed["rotation"] or failed["numerics"])

    def test_rotational_attribution_on_identical_paths(self):
        baseline = score.hydrogen_response()[2]
        if not self.proof["rotation"]:
            self.assertNotIn("H2.stretch-basis-split.json", score.DIAGNOSTICS)
            return
        split = score.load_diagnostic("H2.stretch-basis-split.json")
        self.assertEqual(split["source"], score.DIAGNOSTICS[plan.PATHS])
        self.assertEqual(split["factors"], ["average", "mp2", "increment"])
        for row, prev in zip(split["rows"], baseline["rows"], strict=True):
            self.assertEqual((row["seeds"], row["T_K"]), (prev["seeds"], prev["T_K"]))
            blocks = {k: np.array(z) for k, z in row["blocks"].items()}
            self.assertEqual(paths.split_row(prev, row["classical"], blocks), row)
            # A chosen factor can enter first, last or after either of the other two.
            for source in (blocks, row["classical"]):
                effects = [source[str(m)] - source["corrected" if m & 1 else "transfer"] for m in range(8)]
                parts = paths.attribute(source)
                for bit, name in zip((1, 2, 4), split["factors"], strict=True):
                    marginal = sum(
                        (effects[m + bit] - effects[m]) / (6 if m.bit_count() == 1 else 3)
                        for m in range(8)
                        if not (m & bit)
                    )
                    np.testing.assert_allclose(marginal, parts[name], atol=1e-12)
                np.testing.assert_allclose(
                    sum(parts[k] for k in split["factors"]), effects[7] - effects[0], atol=1e-12
                )
            blocks["7"][0, 1] += 0.0001
            self.assertRaises(DomainError, paths.split_row, prev, row["classical"], blocks)
        self.assertEqual(paths.split_report(split["rows"]), split)
        terms = copy.deepcopy(split["rows"][-1]["terms"])
        terms["mp2_margin"]["SE"] = terms["average_lower"]["SE"] = 1
        self.assertFalse(any(paths.split_report([{"T_K": 400, "terms": terms}])["checks_400"].values()))

    def test_offline_results_and_paired_errors(self):
        control, _, gas = score.hydrogen_response()
        self.assertEqual(control, self.proof)
        table = score.diagnostics({"species": "H2", "B2_cm3_mol": [[t, 0.0] for t in self.lock["T_K"]]})
        if not control["integrate"]:
            self.assertIsNone(gas)
            self.assertFalse(any(k.startswith("basis_response/") for k in table))
            return
        self.assertEqual(paths.assess(gas["rows"], self.lock), gas["checks"])
        prior = score.hydrogen_stretch()[2]
        for prev, row in zip(prior["rows"], gas["rows"], strict=True):
            b = {k: np.array(v) for k, v in row["blocks"].items()}
            self.assertEqual(row["seeds"], prev["seeds"])
            np.testing.assert_allclose(
                b["transfer"], np.array(prev["blocks"]["high_averaged"])[:, 2], atol=1e-10, rtol=0
            )
            for k, values in b.items():
                self.assertEqual(values.shape, (8, 3))
                self.assertAlmostEqual(row["quantum"][k]["mean"], values[:, -1].mean())
                if k != "rigid":
                    self.assertAlmostEqual(
                        table["basis_response/" + k]["rows"][str(row["T_K"])]["error"], values[:, -1].mean()
                    )
            change = paths.contrasts(b)
            np.testing.assert_allclose(
                change["mp2"] + change["increment"], b["corrected"] - b["transfer"], atol=1e-11
            )
            for k, z in change.items():
                vals = row["changes"][k]
                self.assertAlmostEqual(vals["mean"], sum(z[:, 2]) / 8)
                self.assertAlmostEqual(
                    vals["SE"], math.sqrt(sum((v - vals["mean"]) ** 2 for v in z[:, 2]) / 56)
                )
                self.assertAlmostEqual(vals["last_step"]["mean"], (z[:, 2] - z[:, 1]).mean())
            for k, z in row["bands"].items():
                self.assertAlmostEqual(sum(z["signed"]), row["classical_changes"][k], places=8)


if __name__ == "__main__":
    unittest.main()
