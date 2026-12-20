"""Check the power forecasts and component arithmetic independently of the sixth-basis run."""

import bz2
import copy
import math
import sys
import unittest
import zipfile
from decimal import Decimal
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import basis_limit
import score
import six_check as audit
import six_gas
import six_zeta as plan
import stretch_angles
from study import DomainError

HERE = Path(__file__).resolve().parent


def contractions(shells):
    """Canonical unmerged radial functions, including each contraction column separately."""
    return sorted(
        (l, tuple(sorted((row[0], row[c]) for row in lines if row[c])))
        for l, *lines in shells
        for c in range(1, len(lines[0]))
    )


def check_sources(path):
    """Audit JSON parsing against the wheel's separate original ccRepo and Turbomole files."""
    with zipfile.ZipFile(path) as data:

        def lines(suffix):
            name = "basis_set_exchange/tests/sources/aug-cc-pv6z" + suffix + ".bz2"
            return iter(bz2.decompress(data.read(name)).decode().splitlines())

        direct = lines(".1.gbasis")
        next(record for record in direct if record.startswith("H:aug-cc-pV6Z:"))
        angular = "SPDFGHI"
        expected = []
        for l in range(int(next(direct)) + 1):
            symbol, n, k = next(direct).split()
            if symbol != angular[l]:
                raise ValueError("orbital order")
            rows = [list(map(float, next(direct).split())) for _ in range(int(n))]
            if any(len(row) != int(k) + 1 for row in rows):
                raise ValueError("orbital contractions")
            expected.append([l, *rows])

        aux = lines("-rifit.1.tm")
        next(record for record in aux if record.strip().lower().startswith("h aug-cc-pv6z"))
        next(aux)
        fit = []
        for line in aux:
            if line.strip() == "*":
                break
            count, letter = line.split()
            fit.append(
                [
                    angular.index(letter.upper()),
                    *[list(map(float, next(aux).split())) for _ in range(int(count))],
                ]
            )
    observed = plan.library(path)
    for shell, reference, size in zip(observed, (expected, fit), (127, 189), strict=True):
        if (
            contractions(shell) != contractions(reference)
            or sum(2 * l + 1 for l, _ in contractions(shell)) != size
        ):
            raise ValueError("different contracted functions")
    print("All 127 orbital and 189 fitting functions per H match the two source formats.")


class Forecast(unittest.TestCase):
    def test_power_law_forecast_on_every_earlier_pair(self):
        lock = plan.protocol()
        self.assertEqual(len(lock["jobs"]), len({tuple(j) for j in lock["jobs"]}))
        self.assertEqual(len(lock["jobs"]), 270)
        four, five = [score.load_diagnostic(name)["curves"] for name in ("H2.qz.json", "H2.5z.json")]
        for i, (a, b) in enumerate(zip(four, five, strict=True)):
            for j, (lo, hi) in enumerate(zip(a["energies_K"], b["energies_K"], strict=True)):
                x, y = lo[1] - lo[0], hi[1] - hi[0]
                for key, p in lock["powers"].items():
                    limit = (5**p * y - 4**p * x) / (5**p - 4**p)
                    six = limit + (y - limit) * (5 / 6) ** p
                    self.assertAlmostEqual(lock["predictions_K"][key][i][j], six - y, delta=1e-10)
                self.assertEqual(lock["predictions_K"]["zero"][i][j], 0)

    def test_refuse_different_basis_library(self):
        self.assertRaises(DomainError, plan.library, HERE / "diagnostics" / plan.LOCK)
        self.assertRaises(DomainError, plan.extended, [[0, [2.0, 1.0], [1.0, 0.3]]])
        self.assertEqual(
            plan.extended([[1, [9.0, 1.0]], [1, [1.0, 1.0]]]),
            [[1, [9.0, 1.0]], [1, [3.0, 1.0]], [1, [1.0, 1.0]]],
        )

    def test_decisions_can_fail(self):
        lock = plan.protocol()
        zeros = np.zeros((9, 26))
        actual = np.ones_like(zeros)
        baseline = audit.compare(zeros, actual, lock)
        hit = audit.compare(actual, actual, lock)
        self.assertEqual(hit["hits"], 234)
        self.assertEqual(baseline["hits"], 0)
        for k, value in [("hits", 210), ("well", False), ("MAE_K", 0.5)]:
            results = {"zero": baseline, "primary": {**hit, k: value}}
            self.assertFalse(audit.assess(lock, [{"within": True}] * 9, results)["passed"])
        for count in (0, 8):
            self.assertFalse(
                audit.assess(lock, [{"within": True}] * count, {"zero": baseline, "primary": hit})["passed"]
            )
        self.assertRaises(DomainError, audit.compare, zeros[:, :-1], actual[:, :-1], lock)
        self.assertRaises(DomainError, six_gas.grids, None, lock, {"integrate": False}, 0, None)

    def test_same_inverse_cube_recovers_every_previous_limit(self):
        ctx = stretch_angles.inputs()
        lock = plan.protocol()
        changes = basis_limit.steps(ctx)
        model = {
            "integrate": True,
            "step_K": lock["predictions_K"]["primary"],
            "rhf_step_K": np.zeros((9, 26)),
        }
        for i in range(6):
            fields = six_gas.grids(ctx, lock, model, i, changes[0])
            self.assertTrue(np.array_equal(fields["prior"], basis_limit.grids(ctx, changes, i)["mp2"]))
            for k in ("fixed", "continued"):
                np.testing.assert_allclose(fields[k], fields["prior"], rtol=0, atol=1e-10)
        self.assertRaises(DomainError, six_gas.grids, ctx, lock, model, 0, -changes[0])

    def test_separate_pair_falsifiers(self):
        pair = {k: {"classical": 0, "quantum": {"mean": 0, "SE": 0}} for k in six_gas.PAIR_LIMITS}
        rows = [{"T_K": t, "pair": copy.deepcopy(pair)} for t in [100, 150, 200, 250, 300, 400]]
        self.assertRaises(DomainError, six_gas.assess_pair, rows[:-1])
        self.assertTrue(six_gas.assess_pair(rows)["passed"])
        for k, tolerance in [("update", 0.10), ("reference", 0.02), ("reference_limit", 0.02)]:
            for field in ("classical", "mean", "SE"):
                case = copy.deepcopy(rows)
                v = case[-1]["pair"][k]
                if field == "classical":
                    v[field] = -1.1 * tolerance
                else:
                    v["quantum"][field] = tolerance * (0.4 if field == "SE" else 1.1)
                self.assertFalse(six_gas.assess_pair(case)["passed"])


class Evidence(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock = plan.protocol()
        cls.raw = score.load_diagnostic(plan.RAW)
        cls.test = score.load_diagnostic(plan.SCORE)
        cls.values = audit.records(cls.raw, cls.lock)

    def test_all_subtractions(self):
        for row in self.raw["rows"]:
            a, b, pair = [[Decimal(str(x)) for x in v] for v in row["hartree"]]
            corr = (pair[2] - a[2] - b[2]) - (pair[0] - a[0] - b[0])
            measured = self.values[tuple(row["job"])][1]
            self.assertAlmostEqual(float(corr) * self.lock["hartree_K"], measured, delta=1e-6)
        self.assertEqual(audit.evaluate((HERE / "diagnostics" / plan.RAW).read_bytes()), self.test)

    def test_every_error_and_mean(self):
        old = score.load_diagnostic("H2.5z.json")
        for key, predicted in self.lock["predictions_K"].items():
            result = self.test["errors"][key]
            errors = []
            count = 0
            for j, r in enumerate(self.lock["r_A"]):
                signed = []
                for i, geom in enumerate(self.lock["orientations"]):
                    hf, total = old["curves"][i]["energies_K"][j]
                    current = self.values["six", i, r][1] - total + hf
                    error = predicted[i][j] - current
                    self.assertAlmostEqual(error, result["error_K"][i][j], places=9)
                    errors.append(error)
                    signed.append(geom[3] * error)
                    count += abs(error) <= max(0.15, 0.3 * abs(current))
                self.assertAlmostEqual(math.fsum(signed), result["mean_K"][j], places=9)
            self.assertAlmostEqual(math.fsum(map(abs, errors)) / 234, result["MAE_K"], places=9)
            self.assertEqual(count, result["hits"])
            self.assertEqual(sum(a["count"] for a in result["regions"]), 234)
            self.assertEqual(sum(a["hits"] for a in result["regions"]), count)

    def test_reject_mutations(self):
        for path, value in [
            (["lock"], "other"),
            (["wheel_sha256"], ""),
            (["admitted"], True),
            (["elapsed_s"], 3000),
            (["prior_charge_s"], -1),
            (["prior_charge_s"], 2499),
            (["rows", 2, "wall_s"], 0),
            (["rows", 4, "peak_MiB"], 4000),
            (["rows", 0, "job", 1], False),
            (["rows", 1, "job"], self.raw["rows"][0]["job"]),
            (["rows", 3, "hartree", 1, 2], -1),
            (["rows", 4, "hartree", 0, 1], math.inf),
            (["rows"], self.raw["rows"][:-1]),
        ]:
            raw = copy.deepcopy(self.raw)
            obj = raw
            for k in path[:-1]:
                obj = obj[k]
            obj[path[-1]] = value
            self.assertRaises(DomainError, audit.records, raw, self.lock)

    def test_each_control_blocks_propagation(self):
        earlier = np.array([c["energies_K"] for c in score.load_diagnostic("H2.5z.json")["curves"]])
        for mode in ("five", "repeat", "wide5", "wide6"):
            data = copy.deepcopy(self.values)
            row = data[mode, 4, 3.32]
            row[1] += 1
            row[2] += 1
            checks = audit.controls(data, self.lock, earlier)
            self.assertFalse(audit.assess(self.lock, checks, self.test["errors"])["numerics"])


class Gas(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock, result, cls.gas = score.hydrogen_six()
        if not result["integrate"]:
            if cls.gas is not None:
                raise AssertionError("gas results without numerical controls")
            raise unittest.SkipTest("fitting controls blocked gas integration")
        cls.rows = cls.gas["rows"]

    def test_pairing_and_radial_integrals(self):
        _, prior = score.hydrogen_basis_limit()
        for row, old in zip(self.rows, prior["rows"], strict=True):
            self.assertEqual(row["seeds"], old["seeds"])
            self.assertEqual(row["blocks"]["finite"], old["blocks"]["finite"])
            self.assertEqual(row["matched"]["finite"], old["matched"]["finite"])
            for key, errors in row["errors"].items():
                forecast = "finite" if key == "zero" else key
                diffs = [
                    a[-1] - b[-1]
                    for a, b in zip(row["blocks"][forecast], row["blocks"]["direct"], strict=True)
                ]
                self.assertEqual(len(diffs), 8)
                mean = math.fsum(diffs) / 8
                se = math.sqrt(math.fsum((x - mean) ** 2 for x in diffs) / 56)
                self.assertAlmostEqual(mean, errors["quantum"]["mean"], places=12)
                self.assertAlmostEqual(se, errors["quantum"]["SE"], places=12)
                bands = errors["bands"]
                self.assertEqual(len(bands["signed"]), 4)
                for x, y in zip(bands["signed"], bands["absolute"], strict=True):
                    self.assertLessEqual(abs(x), y + 1e-12)
                self.assertAlmostEqual(
                    math.fsum(bands["signed"]),
                    row["classical"][forecast] - row["classical"]["direct"],
                    delta=1e-8,
                )

    def test_fixed_reference_limit(self):
        ctx = stretch_angles.inputs()
        result = score.load_diagnostic(plan.SCORE)
        _, prior = score.hydrogen_basis_limit()
        old_correlation = basis_limit.steps(ctx)[0]
        self.assertEqual(six_gas.assess_pair(self.rows), self.gas["pair_checks"])
        for i, row in enumerate(self.rows):
            self.assertEqual(row["blocks"]["prior"], prior["rows"][i]["blocks"]["mp2"])
            fields = six_gas.grids(ctx, self.lock, result, i, old_correlation)
            step = np.array(result["step_K"])
            np.testing.assert_allclose(
                fields["fixed"] - fields["finite"], 216 * step / 91, atol=1e-10, rtol=0
            )
            np.testing.assert_allclose(
                fields["continued"] - fields["fixed"], result["rhf_step_K"], atol=1e-10, rtol=0
            )
            diffs = {}
            for key, new, old in (
                ("update", "fixed", "prior"),
                ("reference", "full", "direct"),
                ("reference_limit", "continued", "fixed"),
                ("net", "continued", "prior"),
            ):
                pair = row["pair"][key]
                q = pair["quantum"]
                x = np.subtract(row["blocks"][new], row["blocks"][old])
                diffs[key] = x
                np.testing.assert_allclose(x.mean(axis=0), q["slice_means"], atol=1e-12, rtol=0)
                self.assertAlmostEqual(
                    q["SE"] ** 2, math.fsum((b[-1] - q["mean"]) ** 2 for b in x) / 56, places=12
                )
                delta = row["classical"][new] - row["classical"][old]
                self.assertAlmostEqual(pair["classical"], delta, places=12)
                self.assertAlmostEqual(math.fsum(pair["bands"]["signed"]), delta, delta=1e-8)
            np.testing.assert_allclose(
                diffs["net"], diffs["update"] + diffs["reference_limit"], atol=1e-12, rtol=0
            )

    def test_decisions_and_wrong_schedules(self):
        self.assertEqual(six_gas.assess(self.lock, self.rows), self.gas["checks"])
        for path in (["seeds", 2], ["matched", "full", "seeds", 3], ["T_K"]):
            rows = copy.deepcopy(self.rows)
            x = rows[-1]
            for k in path[:-1]:
                x = x[k]
            x[path[-1]] += 1
            self.assertRaises(DomainError, six_gas.assess, self.lock, rows)
        rows = copy.deepcopy(self.rows)
        case = rows[0]
        error = case["errors"]["primary"]
        error["classical"] = 0.1
        error["quantum"].update(mean=0, SE=0)
        self.assertTrue(six_gas.assess(self.lock, rows)["limits"]["primary"][0])
        error["quantum"].update(mean=-0.08, SE=0.01)
        self.assertFalse(six_gas.assess(self.lock, rows)["limits"]["primary"][0])
        case["matched"]["full"]["combined"]["mean"] = 0
        case["matched"]["finite"]["switch_changes"][0]["mean"] = 1
        case["quantum"]["direct"]["last_step"]["mean"] = 1
        checks = six_gas.assess(self.lock, rows)
        self.assertFalse(any([checks["passed"], checks["sign"][0], checks["joins"], checks["slices"]]))


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--wheel":
        check_sources(Path(sys.argv[2]))
    else:
        unittest.main()
