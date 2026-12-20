"""Verify the isolation of the five-pose forecast and reconstruct the nine-direction score."""

import copy
import sys
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import score
import sparse_trial as trial
import sparse_trial_check as audit
import stretch_basis as plan
import stretch_basis_check as basis
from study import DomainError


class Schedule(unittest.TestCase):
    def test_prefix(self):
        lock = trial.protocol()
        self.assertFalse(any(job[2] == trial.R for job in plan.protocol()["jobs"]))
        jobs = lock["jobs"]
        self.assertEqual(len(set(map(tuple, jobs))), 36)
        self.assertEqual(lock["forecast_count"], 17)
        for group, indices in ((jobs[:17], [0, 1, 3, 5, 8]), (jobs[17:30], [2, 4, 6, 7])):
            expected = set()
            for i in indices:
                a, b, *_ = lock["orientations"][i]
                for j in range(2):
                    for k in range(2):
                        if a != b or j <= k:
                            expected.add((i, 3.48, j, k))
            self.assertEqual({tuple(row[1:]) for row in group}, expected)

    def test_publish_before_reserve(self):
        events = []

        def calculate(seq):
            events.append(list(seq))
            return [{"job": job} for job in seq]

        def stop(rows):
            raise OSError("no forecast written")

        jobs = list(range(36))
        self.assertRaises(OSError, plan.forecast_first, jobs, 17, calculate, stop)
        self.assertEqual(events, [jobs[:17]])
        events.clear()
        plan.forecast_first(jobs, 17, calculate, events.append)
        self.assertEqual(events, [jobs[:17], [{"job": i} for i in jobs[:17]], jobs[17:]])
        for count in (0, 36, True, -1):
            self.assertRaises(DomainError, plan.forecast_first, jobs, count, calculate, events.append)
        self.assertRaises(
            DomainError, plan.forecast_first, jobs, 17, lambda x: calculate(x[::-1]), events.append
        )


class Evidence(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock = trial.protocol()
        cls.raw = score.load_diagnostic(trial.RAW)
        cls.prediction = score.load_diagnostic(trial.PRED)
        cls.result = score.load_diagnostic(trial.SCORE)

    def test_prefix_identity(self):
        rows = self.raw["rows"]
        self.assertEqual(trial.predict(rows[:17]), self.prediction)
        for bad in (rows, rows[:16], rows[:18], rows[:17][::-1], [*rows[:16], rows[17]]):
            self.assertRaises(DomainError, trial.predict, bad)

    def test_limits(self):
        tests = [{"within": True} for _ in range(6)]
        errors = {"absolute_hits": 21, "hits": [4, 4, 6]}
        self.assertTrue(audit.passed(self.lock, tests, errors))
        for change in ({"hits": [7, 7, 5]}, {"hits": [2, 4, 7]}, {"absolute_hits": 20}):
            self.assertFalse(audit.passed(self.lock, tests, errors | change))
        for row in tests:
            row["within"] = False
            self.assertFalse(audit.passed(self.lock, tests, errors))
            row["within"] = True

    def test_controls_and_replay(self):
        self.assertEqual(score.hydrogen_sparse_trial(), (self.lock, self.prediction, self.result))
        lock = dict(self.lock, _digest=score.DIAGNOSTICS[trial.LOCK])
        data = basis.records(self.raw, lock, schema=trial.SCHEMA)
        for test in self.result["controls"]:
            altered = copy.deepcopy(data)
            altered[tuple(test["job"])]["qz"][3] += 0.03
            self.assertEqual(sum(not z["within"] for z in audit.controls(lock, altered)), 1)
        blob = (HERE / "diagnostics" / trial.RAW).read_bytes()
        prediction = (HERE / "diagnostics" / trial.PRED).read_bytes()
        self.assertRaises(DomainError, audit.evaluate, blob, prediction + b" ")
        self.assertEqual(audit.evaluate(blob, prediction), self.result)
        self.assertFalse(self.result["admitted"])
        self.assertFalse(self.result["writes_to_chemdb"])

    def test_conditional_roundoff_margin(self):
        # Perturb only the new counterpoise energies, keeping all previous inputs fixed.
        w = np.asarray(self.lock["orientations"])[:, 3]
        v = np.zeros_like(w)
        v[self.lock["sparse"]["indices"]] = self.lock["sparse"]["weights"]
        g = np.array(self.lock["weights"])
        q = g[:, :, None] * g[:, None, :]
        q[1:] -= q[0]
        # The increment is a difference of two components. The sum uses three.
        amplification = abs(q).sum(axis=(1, 2))[:, None] * np.array([1, 2, 3])
        errors = self.result["errors"]
        gap = np.abs(errors["original_error_K"]) - 2 * np.abs(errors["sparse_error_K"])
        sensitivity = amplification * (1 + 2 * abs(v - w).sum())
        sufficient = gap / sensitivity
        self.assertGreater(sufficient.min(), 1.20e-5)
        self.assertGreater(sufficient[:, 2].min(), 2.99e-4)
        self.assertLess(amplification[6, 2] * abs(v - w).sum() * 1e-5, 6.90e-7)

    def test_nine_directions_from_fragments(self):
        pairs = {}
        for row in self.raw["rows"][:30]:
            _, i, _, j, k = row["job"]
            cp = {}
            for name, values in row["hartree"].items():
                a, b, pair = np.array(values)
                cp[name] = (pair - a - b) * self.lock["hartree_K"]
            pairs[i, j, k] = np.array([cp["five"][1], cp["qz"][3] - cp["qz"][1]])
            if self.lock["orientations"][i][0] == self.lock["orientations"][i][1]:
                pairs[i, k, j] = pairs[i, j, k]
        values = []
        for i, rigid in enumerate(self.lock["fixed_K"]):
            changes = []
            for p, q in self.lock["weights"]:
                change = (
                    p**2 * pairs[i, 0, 0]
                    + q**2 * pairs[i, 1, 1]
                    + p * q * (pairs[i, 0, 1] + pairs[i, 1, 0])
                    - rigid
                )
                changes.append([*change, sum(change)])
            field = np.array(changes)
            field[1:] -= field[0]
            values.append(field)
        direct = np.array(values)
        np.testing.assert_allclose(self.result["direct_K"], direct, atol=1e-11, rtol=0)
        original = np.array(self.lock["original_K"])
        errors = self.result["errors"]
        w = np.array(self.lock["orientations"])[:, 3]
        idx, held = [0, 1, 3, 5, 8], [2, 4, 6, 7]
        delta = np.average((direct - original)[idx], weights=self.lock["sparse"]["weights"], axis=0)
        predicted = np.average(original, weights=w, axis=0) + delta
        np.testing.assert_allclose(self.prediction["mean_K"], predicted, atol=1e-11, rtol=0)
        actual = np.average(direct, weights=w, axis=0)
        np.testing.assert_allclose(errors["direct_mean_K"], actual, atol=1e-11, rtol=0)
        np.testing.assert_allclose(
            errors["reserve_error_K"], (predicted - actual) / sum(w[held]), atol=1e-11, rtol=0
        )
        before = (original - direct)[held]
        np.testing.assert_array_equal(errors["point_regressions"], (abs(before + delta) > abs(before)).sum(0))
        hits = 2 * abs(predicted - actual) <= abs(np.average(original, weights=w, axis=0) - actual)
        np.testing.assert_array_equal(errors["hits"], hits.sum(0))
        self.assertEqual(
            self.result["passed"], audit.passed(self.lock, self.result["controls"], self.result["errors"])
        )


if __name__ == "__main__":
    unittest.main()
