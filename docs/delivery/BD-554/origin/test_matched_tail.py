"""Independent integration, uncertainty, phase equilibrium and charge correction tests."""

import copy
import json
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.integrate import quad

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import charge
import charge_check
import composite_tail_check
import explore
import fluid
import hydrogen_phase
import matched_tail as model
import score
from study import DomainError


class Charge(unittest.TestCase):
    def test_robust_projection(self):
        rng = np.random.default_rng(58)
        a, b, q, target = [rng.normal(size=s) for s in ((11, 11), (11, 25), (11, 2), (2, 25))]
        j = a.T @ a + np.eye(11)
        h = q.T @ np.linalg.solve(j, q)
        c = np.linalg.solve(j, b)
        d = target - q.T @ c
        fixed = c + np.linalg.solve(j, q) @ np.linalg.solve(h, d)
        np.testing.assert_allclose(q.T @ fixed, target, atol=1e-13)
        rank = charge.factors(d.reshape(2, 5, 5), h).reshape(2, -1)
        robust = fixed.T @ b + b.T @ fixed - fixed.T @ j @ fixed
        np.testing.assert_allclose(robust, b.T @ c - rank.T @ rank, atol=1e-13)

    def test_score_and_negative_result(self):
        blob = (HERE / "diagnostics/H2.charge.json").read_bytes()
        verdict = charge_check.evaluate(blob)
        self.assertEqual(verdict, score.load_diagnostic("H2.charge-score.json"))
        self.assertTrue(verdict["within"])
        for label, n in [("TZ", 36), ("5Z", 2)]:
            self.assertEqual(verdict["results"][label]["cases"], n)
        bad = json.loads(blob)
        for row in bad["rows"]:
            row["energies_K"][1] = row["energies_K"][0]
        result = charge_check.evaluate(json.dumps(bad).encode())
        self.assertFalse(result["within"])
        self.assertEqual(result["results"]["TZ"]["reduction"], 0)

    def test_unmatched_inputs(self):
        raw = score.load_diagnostic("H2.charge.json")
        for path, value in [
            (("source",), "other"),
            (("admitted",), True),
            (("rows", 0, "job", 2), False),
            (("rows", 0, "energies_K", 0), 0),
            (("rows", 9, "energies_K", 2), True),
            (("monomers", "5Z", "deficit_e"), 1e-8),
            (("rows",), raw["rows"][:-1]),
        ]:
            bad = copy.deepcopy(raw)
            obj = bad
            for k in path[:-1]:
                obj = obj[k]
            obj[path[-1]] = value
            self.assertRaises(DomainError, charge_check.evaluate, json.dumps(bad).encode())


class Composite(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.blob = (HERE / "diagnostics/H2.constrained-5z.json").read_bytes()
        cls.raw = score.load_diagnostic("H2.constrained-5z.json")
        cls.expected = score.load_diagnostic("H2.constrained-score.json")

    def test_training_subset(self):
        subset = {**self.raw, "rows": self.raw["rows"][:36]}
        prediction = composite_tail_check.evaluate(json.dumps(subset).encode(), prediction=True)
        self.assertEqual(prediction, score.load_diagnostic("H2.constrained-prediction.json"))
        self.assertEqual(prediction["forecast_K"], self.expected["forecast_K"])
        self.assertRaises(DomainError, composite_tail_check.evaluate, json.dumps(subset).encode())

    def test_increment_and_scores(self):
        result = composite_tail_check.evaluate(self.blob)
        self.assertEqual(result, self.expected)
        self.assertTrue(result["usable"])
        tz = score.load_diagnostic("H2.direct.json")
        old = score.load_diagnostic("H2.tail-lock.json")

        def combined(m, c):
            return m["energies_K"][1] + (c["energies_K"][3] - c["energies_K"][1])

        raw = (
            np.array(
                [combined(m, c) for m, c in zip(self.raw["rows"][36:72], tz["rows"][36:72], strict=True)]
            )
            .reshape(4, 9)
            .T
        )
        np.testing.assert_array_equal(raw, result["energy"]["direct_K"])
        tol = np.maximum(5e-6, 0.05 * abs(raw))
        self.assertEqual(result["old_forecast_count"], int((abs(old["predicted_K"] - raw) <= tol).sum()))
        self.assertTrue((abs(result["forecast_K"] - raw) <= tol).all())
        for row, other in zip(
            result["rows"], score.load_diagnostic("H2.asymptote-score.json")["rows"], strict=True
        ):
            self.assertLess(abs(row["error"]), 0.01)
            self.assertEqual(row["change_from_TZ"], row["direct"]["classical"] - other["direct"]["classical"])

    def test_noise_or_pose_miss_withholds_integrals(self):
        for index in (36, 72, 86):
            bad = copy.deepcopy(self.raw)
            bad["rows"][index]["energies_K"][1] += 0.001
            record = composite_tail_check.evaluate(json.dumps(bad).encode())
            self.assertFalse(record["usable"])
            self.assertEqual(record["rows"], [])
            self.assertEqual(record["forecast_K"], self.expected["forecast_K"])

    def test_reject_wrong_control_or_protocol(self):
        for key, value in [
            ("basis", "aug-cc-pvtz"),
            ("admitted", True),
            ("workers", 8),
            ("tolerances", [1e-8, 1e-5]),
        ]:
            self.assertRaises(
                DomainError, composite_tail_check.evaluate, json.dumps({**self.raw, key: value}).encode()
            )
        bad = copy.deepcopy(self.raw)
        bad["rows"][27]["energies_K"][0] += 1e-4
        self.assertRaises(DomainError, composite_tail_check.evaluate, json.dumps(bad).encode())


class Joined(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock, cls.inner, cls.coeff, cls.base = model.inputs()
        cls.study, cls.phase = score.hydrogen_tail()

    def test_independent_scalar_integral(self):
        # Integrate directly in angstroms, splitting every spline knot.
        for row in self.study["rows"]:
            t = row["T_K"]
            for start, terms in zip([11, 14, 16], row["classical_terms"], strict=True):

                def integrand(r, start=start, t=t):
                    outer = self.coeff @ np.array([(19 / r) ** k for k in range(5, 9)])
                    prior = self.inner.spline(r) if r < 19 else np.zeros(9)
                    u = min((r - start) / (19 - start), 1)
                    new = prior + (3 * u**2 - 2 * u**3) * (outer - prior)
                    return (
                        2
                        * math.pi
                        * 0.602214076
                        * r**2
                        * (self.inner.w @ (np.expm1(-prior / t) - np.expm1(-new / t)))
                    )

                knots = self.inner.r[(self.inner.r > start) & (self.inner.r < 19)]
                intervals = [(start, 19, knots), (19, 40, None), (40, math.inf, None)]
                for key, (a, b, points) in zip(["join", "to_40", "past_40"], intervals, strict=True):
                    actual = quad(integrand, a, b, points=points, epsabs=1e-11)[0]
                    self.assertAlmostEqual(actual, terms[key], places=10)

    def test_crossovers(self):
        for start in [11, 14, 16]:
            for endpoint, limit in [(start, 0), (19, 1)]:
                self.assertEqual(model.blend(endpoint, start), limit)
                for h in [-1e-6, 1e-6]:
                    self.assertLess(abs((model.blend(endpoint + h, start) - limit) / h), 4e-7)
        self.assertRaises(DomainError, model.blend, 14, 12)
        self.assertRaises(DomainError, model.outer, self.coeff, 10, 0)

    def test_all_path_contrasts(self):
        def verify(stats, samples):
            self.assertAlmostEqual(stats["mean"], np.mean(samples), places=13)
            self.assertAlmostEqual(stats["SE"], np.std(samples, ddof=1) / math.sqrt(8), places=13)

        seen = set()
        for i, row in enumerate(self.study["rows"]):
            traces = np.array(row["quantum_minus_classical"])
            self.assertEqual(traces.shape, (8, 3, 3))
            self.assertEqual(row["seeds"], list(range(7123000 + 100 * i, 7123008 + 100 * i)))
            self.assertFalse(seen.intersection(row["seeds"]))
            seen.update(row["seeds"])
            shift = traces + np.array([sum(t.values()) for t in row["classical_terms"]])[None, :, None]
            verify(row["change"], shift[:, 0, -1])
            verify(row["quantum_correction"], traces[:, 0, -1])
            verify(row["slice_change"], shift[:, 0, 2] - shift[:, 0, 1])
            for j in [1, 2]:
                verify(row["switch_changes"][j - 1], shift[:, j, -1] - shift[:, 0, -1])
            inner = self.base["rows"][i]["quantum"]["five"]
            self.assertEqual(row["inner"], inner)
            self.assertAlmostEqual(row["quantum"]["mean"], inner["mean"] + shift[:, 0, -1].mean())
            self.assertAlmostEqual(row["quantum"]["SE"], math.hypot(inner["SE"], row["change"]["SE"]))
            for seeds in [row["seeds"][:1] * 8, self.base["rows"][i]["seeds"]]:
                self.assertRaises(
                    DomainError,
                    model.summarize,
                    row["T_K"],
                    self.base["rows"][i],
                    row["classical_terms"],
                    traces,
                    seeds,
                )

    def test_corrupt_evidence(self):
        record = score.load_diagnostic("H2.asymptote-score.json")
        for key, bad in [
            ("usable", False),
            ("rows", record["rows"][:-1]),
            ("admitted", True),
            ("energy", {"supported": False}),
            ("coefficients_K", [[True] * 4] * 9),
        ]:
            self.assertRaises(DomainError, model.coefficients, {**record, key: bad})

    def test_thermodynamic_identity(self):
        result = hydrogen_phase.evaluate()
        self.assertEqual(result, score.load_diagnostic("H2.phase-tail.json"))
        self.assertTrue(result["within"])
        for key, (pair, archived) in hydrogen_phase.models().items():
            self.assertLess(max(map(abs, result["order_64_over_32_minus_one"][key])), 1e-5)
            for i, row in enumerate(self.study["rows"]):
                target = self.base["rows"][i]["classical"]["five"] if key == "h2_19" else row["classical"]
                self.assertAlmostEqual(pair.state(row["T_K"]).b2 / fluid.MOLAR, target, delta=1e-8)
            self.assertEqual(archived, self.phase[key])

    def test_every_coexistence_point(self):
        data = explore.tables("H2", post_reveal=True)
        for name, (pair, record) in hydrogen_phase.models().items():
            curve = data[name]["points"]
            self.assertEqual(len(curve), 61)
            self.assertEqual(curve[0], record["normal"])
            self.assertEqual(curve[-1]["pressure_Pa"], record["critical"]["pressure_Pa"])
            for point in curve[:-1]:
                state = pair.state(point["T_K"])
                v, l = [
                    point[k] * state.volume / (fluid.MOLAR * 1000) for k in ("vapor_mol_L", "liquid_mol_L")
                ]
                self.assertTrue(0 < v < fluid.ETA_C < l < 1)
                self.assertAlmostEqual(state.mu(v), state.mu(l), delta=1e-8)
                for eta in (v, l):
                    self.assertGreater(state.stiffness(eta), 0)
                    self.assertAlmostEqual(state.pascals(eta), point["pressure_Pa"], delta=1e-3)


if __name__ == "__main__":
    unittest.main()
