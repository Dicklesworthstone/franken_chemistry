"""Analytic grand laws, archive integrity and independent finite-size tests."""

import copy
import hashlib
import json
import math
import subprocess
import sys
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import dense
import dense_check
import explore
import grand
import grand_check as gc
import isobar
import isobar_windows
import matched_fluid
import repeat_check
import repeat_grand
import score
import size_check
import size_windows
import windows
from study import DomainError, read_json

DATA = HERE / "diagnostics"


class GrandLimits(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        plan = list(size_windows.cases())
        cls.grid = plan[0][2]
        cls.job = {
            **grand.protocol(plan)["jobs"][0],
            "length": 5,
            "temperature": 100,
            "activity": 2 / 125,
            "warmup": 500,
            "initial": 1,
            "upper": 3,
            "seed": 17830,
        }

    def sample(self, core=0.0, factor=1, **options):
        job = {**self.job, **options}
        shell = -job["temperature"] * math.log(factor)
        grid = {**self.grid, "knots": [core, 2.2], "polynomials": [[[0, 0, 0, shell]]] * 24}
        (row,) = grand.simulate(grid, [job])
        blocks = gc.moments(row, job)
        counts = np.array([r["counts"] for r in row["records"]])
        return counts.sum(axis=0) / counts.sum(), blocks

    def test_truncated_poisson(self):
        for lo, hi in ((0, 4), (2, 6)):
            p, blocks = self.sample(lower=lo, upper=hi, initial=lo)
            q = np.array([2**n / math.factorial(n) for n in range(lo, hi + 1)])
            np.testing.assert_allclose(p, q / q.sum(), rtol=0, atol=0.018)
            self.assertTrue(np.all(blocks[:, 2] == 0))
            self.assertTrue(np.all(blocks[:, 3:5] > 0))

    def test_three_hard_spheres(self):
        # L > 3d excludes winding triangles. Three forbidden pair regions
        # overlap in pairs with mass s² and all together with mass 15s²/32.
        d = 1.6
        s = 4 * math.pi * d**3 / (3 * 125)
        q = np.array([1, 2, 2 * (1 - s), 8 / 6 * (1 - 3 * s + (3 - 15 / 32) * s * s)])
        p, blocks = self.sample(core=d)
        np.testing.assert_allclose(p, q / q.sum(), rtol=0, atol=0.018)
        self.assertTrue(np.all(blocks[:, 2] == 0))

    def test_two_body_well(self):
        # Includes a nonzero energy assertion to catch reversed deletion signs.
        p, blocks = self.sample(core=1, factor=4, upper=2)
        excluded = 4 * math.pi / (3 * 125)
        shell = excluded * (2.2**3 - 1)
        q = np.array([1, 2, 2 * (1 - excluded + 3 * shell)])
        np.testing.assert_allclose(p, q / q.sum(), rtol=0, atol=0.018)
        self.assertAlmostEqual(blocks[:, 2].mean(), -100 * math.log(4) * 2 * 4 * shell / q.sum(), delta=3)

    def test_activity_inverse(self):
        n = np.arange(60, 200)
        weights = -(((n - 156) / 6.0) ** 2)
        energy = -10 * n**2
        p = np.exp(weights)
        for shift in [-0.12, 0, 0.07]:
            w = p * np.exp(n * shift)
            r = gc.conditional(weights - 3000, energy, n, w @ n / sum(w))
            np.testing.assert_allclose(r, [shift, p @ n / p.sum(), p @ energy / p.sum()], atol=1e-11)
        for target in [60, 199, np.nan]:
            self.assertRaises(DomainError, gc.conditional, weights, energy, n, target)

    def test_error_conventions(self):
        values = np.array([0, 1, 5, 2, 3, 0, 1, 9])
        self.assertAlmostEqual(
            gc.jackknife(gc.omissions(values)), values.std(ddof=1) / math.sqrt(len(values))
        )
        self.assertEqual(gc.residual(0.02, 0.002)["within"], True)
        self.assertTrue(gc.residual(-0.01, 0.002)["beyond_3SE"])
        self.assertFalse(gc.residual(-0.04, 0.02)["within"])
        self.assertFalse(gc.residual(0.04, 0.02)["beyond_3SE"])

    def test_count_and_flux_under_tilt(self):
        # A truncated Poisson law tilted away from the input activity.
        # Walls intentionally carry appreciable probability.
        lo = 5
        n = np.arange(lo, 11)
        volume = 5000
        z = 0.0015
        means = np.zeros((len(n), len(windows.COLUMNS)))
        for col, mult in ((0, 1), (3, 2)):
            a = windows.PARAMS["activity"] * volume * mult
            means[:, col] = a / (a + n + 1)
            means[:, col + 1] = n / (a + n)
        for shift in (-0.31, 0.0, 0.17):
            hist = np.array([(z * volume * math.exp(shift)) ** i / math.factorial(i) for i in n])
            np.testing.assert_allclose(dense_check.infer(means, hist, z, lo), shift, atol=1e-11)
            walls = means.copy()
            walls[0, [1, 4]] = 0
            walls[-1, [0, 3]] = 0
            np.testing.assert_allclose(dense_check.infer(walls, hist, z, lo), shift, atol=1e-11)
        for bad in (np.zeros(len(n)), np.ones(3), -hist):
            self.assertRaises(DomainError, dense_check.infer, means, bad, z, lo)
        means[1, 0] = 0
        self.assertRaises(DomainError, dense_check.infer, means, hist, z, lo)

    def test_no_shared_seeds(self):
        old = {j["seed"] for t in (131, 135, 139) for j in windows.tasks(t)}
        old.update(j["seed"] for _, _, _, jobs in matched_fluid.cases() for j in jobs)
        old.update(j["seed"] for _, jobs, *_ in isobar_windows.cases() for j in jobs)
        plan = list(size_windows.cases())
        fresh = [j["seed"] for _, jobs, *_ in plan for j in jobs]
        fresh.extend(j["seed"] for j in grand.protocol(plan)["jobs"])
        self.assertEqual(len(set(fresh)), 1212)
        self.assertFalse(old.intersection(fresh))
        repeat = [j["seed"] for j in repeat_grand.protocol(plan)["jobs"]]
        self.assertEqual(len(set(repeat)), 32)
        self.assertFalse(old.union(fresh).intersection(repeat))
        header, pairs = dense.protocol(plan)
        new = [j["seed"] for pair in pairs for j in pair] + [j["seed"] for j in header["jobs"]]
        self.assertEqual(len(set(new)), 576)
        self.assertFalse(old.union(fresh, repeat).intersection(new))


class SizeStudy(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.canonical = (DATA / "N2.size.windows.json").read_bytes()
        cls.grand = (DATA / "N2.grand.json").read_bytes()
        cls.raw = read_json(cls.grand)
        cls.plan = list(size_windows.cases())

    def test_replay(self):
        result = size_check.compare(self.canonical, self.grand)
        self.assertEqual(result, score.load_diagnostic("size.json"))
        for name, digest in result["input_sha256"].items():
            self.assertEqual(hashlib.sha256((DATA / name).read_bytes()).hexdigest(), digest)
        self.assertTrue(result["finite_boxes_only"] and result["post_reveal"] and result["numerical_only"])
        self.assertFalse(result["grants"] or result["writes_to_chemdb"] or result["admitted"])
        self.assertEqual(len(result["cases"]), 3)
        for i, case in enumerate(result["cases"]):
            self.assertEqual("transfer" in case, i != 1)
            self.assertTrue(case["resolved"] and case["response"]["mobile"])
            self.assertNotIn("refusal", case)
            for box in ("small", "large"):
                self.assertEqual(case[box]["jackknife_resolved_count"], 16)
                for row in case[box]["seed_runs"] + case[box]["chronological_halves"]:
                    self.assertTrue(row["resolved"])
            for group in ["volume"] if i == 1 else ["transfer", "volume"]:
                self.assertEqual(set(case[group]), set(isobar.LIMITS))
                for key, r in case[group].items():
                    self.assertEqual(r["simulation"], case["large"]["primary"][key])
                    if group == "volume":
                        self.assertEqual(r["prediction"], case["small"]["primary"][key])
                    self.assertAlmostEqual(r["signed_pct"], 100 * (r["prediction"] / r["simulation"] - 1))
                    self.assertEqual(r["within"], abs(r["signed_pct"]) <= 100 * isobar.LIMITS[key])
                    self.assertEqual(r["beyond_3SE"], abs(r["difference"]) > 3 * r["SE_difference"])
            a = case["response"]
            self.assertAlmostEqual(
                a["gas_minus_dense"]["delta_mu_over_kT"],
                a["gas"]["delta_mu_over_kT"] - a["dense"]["delta_mu_over_kT"],
            )
            for k in ("gas", "dense", "gas_minus_dense"):
                self.assertGreater(a[k]["SE"], 0)
                self.assertEqual(a[k]["within"], abs(a[k]["delta_mu_over_kT"]) <= 0.02)

    def test_post_selection(self):
        blob = (DATA / "N2.grand-repeat.json").read_bytes()
        record = read_json(blob)
        test = repeat_check.compare(blob)
        self.assertEqual(test, score.load_diagnostic("grand-repeat.json"))
        self.assertEqual(test["input_sha256"], hashlib.sha256(blob).hexdigest())
        first = score.load_diagnostic("size.json")["cases"][-1]["response"]
        self.assertEqual(test["first"], first)
        self.assertFalse(first["dense"]["within"] or first["gas_minus_dense"]["within"])
        self.assertTrue(test["post_selection"] and test["post_reveal"])
        self.assertTrue(test["numerical_only"] and test["finite_boxes_only"])
        self.assertFalse(test["admitted"] or test["grants"] or test["writes_to_chemdb"])
        self.assertEqual(len(test["individual"]), 8)
        self.assertTrue(all(r["mobile"] for r in test["individual"]))
        self.assertNotIn("refusal", test)
        for k in repeat_check.KEYS:
            row = test["fresh_only"][k]
            self.assertEqual(row["repeats_within"], sum(r[k]["within"] for r in test["individual"]))
            self.assertAlmostEqual(
                row["first_minus_fresh"], first[k]["delta_mu_over_kT"] - row["delta_mu_over_kT"]
            )
            self.assertAlmostEqual(row["SE"], math.hypot(row["SE_canonical"], row["SE_grand_repeats"]))
            if k != "gas_minus_dense":
                means = np.array([r[k]["grand_N"] for r in test["individual"]])
                self.assertAlmostEqual(row["grand_N"], means.mean())
                self.assertAlmostEqual(row["SE_grand_N"], means.std(ddof=1) / math.sqrt(len(means)))
        self.assertRaises(DomainError, repeat_check.compare, self.grand)
        record["rows"][0] = record["rows"][4]
        self.assertRaises(DomainError, repeat_check.compare, json.dumps(record).encode())

    def test_dense_crossings(self):
        blob = (DATA / "N2.dense.json").read_bytes()
        result = dense_check.compare(blob)
        self.assertEqual(result, score.load_diagnostic("dense.json"))
        self.assertTrue(result["numerical_only"] and result["post_selection"] and result["finite_boxes_only"])
        self.assertFalse(result["admitted"] or result["writes_to_chemdb"] or result["grants"])
        matrix = result["by_canonical_then_grand"]
        self.assertEqual(result["primary"], matrix["new"]["new"]["methods"]["count"])
        for c, streams in (("first", 2), ("new", 4)):
            for g, groups in (("first", 2), ("repeat", 8), ("new", 8)):
                r = matrix[c][g]
                self.assertEqual(r["canonical_streams"], streams)
                self.assertEqual(r["grand_groups"], groups)
                self.assertAlmostEqual(np.mean(r["grand_stream_N"]), r["grand_N"])
                self.assertEqual(set(r["methods"]), set(dense_check.METHODS))
                for m in r["methods"].values():
                    self.assertAlmostEqual(m["SE"], math.hypot(m["SE_grand"], m["SE_canonical"]))
                    self.assertEqual(m["within"], abs(m["delta_mu_over_kT"]) <= 0.02)
        raw = read_json(blob)
        raw["fixed"].reverse()
        self.assertRaises(DomainError, dense_check.compare, json.dumps(raw).encode())
        raw = read_json(blob)
        raw["fixed"][0][0]["blocks"][0][0] = -1
        self.assertRaises(DomainError, dense_check.compare, json.dumps(raw).encode())

    def test_explorer(self):
        data = explore.size_series()
        self.assertEqual(len(data), 3)
        for i, row in enumerate(data):
            self.assertEqual("transfer" in row, i != 1)
            self.assertEqual("repeat" in row, i == 2)
        self.assertEqual(data[-1]["dense"], score.load_diagnostic("dense.json")["primary"])

    def test_tamper(self):
        header = grand.protocol(self.plan)
        self.assertRaises(DomainError, gc.rows, {**self.raw, "admitted": 0}, header)
        altered = copy.deepcopy(self.raw)
        altered["jobs"][1]["activity"] *= 1.001
        self.assertRaises(DomainError, gc.rows, altered, header)
        self.assertRaises(DomainError, size_check.compare, b"[]", self.grand)
        self.assertRaises(
            DomainError, size_check.compare, self.canonical, json.dumps({**self.raw, "rows": []})
        )
        self.assertRaises(DomainError, gc.rows, read_json(self.canonical)[0], self.plan[2][0])
        row = self.raw["rows"][0]
        job = header["jobs"][0]
        self.assertRaises(DomainError, gc.moments, row, header["jobs"][1])
        for k, v in (
            ("start", 999),
            ("end", False),
            ("added", 0),
            ("drift_K", 0.01),
            ("mean_U_K", True),
            ("counts", [0] * 60),
            ("counts", [True] + row["records"][0]["counts"][1:]),
        ):
            bad = copy.deepcopy(row)
            bad["records"][0][k] = v
            self.assertRaises(DomainError, gc.moments, bad, job)

    def test_fresh_streams(self):
        raw = read_json(self.canonical)
        for sample, (_, jobs, grid, _) in zip(raw, self.plan, strict=True):
            for i in (5, 230):
                observed = windows.run(grid, [jobs[i]])[0]
                np.testing.assert_allclose(
                    observed["blocks"], sample["rows"][i]["blocks"], rtol=1e-11, atol=1e-9
                )
        # Replay a full gas run and the complete warmup plus two blocks of a
        # dense run. The second one exercises rare insertions and nonzero U.
        for i, length in ((0, 16), (10, 2)):
            job = {**self.raw["jobs"][i], "blocks": length}
            (actual,) = grand.simulate(self.plan[0][2], [job])
            raw = self.raw["rows"][i]
            original = {**raw, "records": raw["records"][:length]}
            np.testing.assert_allclose(
                gc.moments(actual, job), gc.moments(original, job), rtol=1e-11, atol=1e-9
            )
            self.assertEqual(
                [b["counts"] for b in actual["records"]], [b["counts"] for b in original["records"]]
            )

    def test_cli_refusals(self):
        # Both analysis and generation must fail before publishing a result.
        for cli, args in [
            ("size_check", ["N2.grand.json", "N2.grand.json"]),
            ("repeat_check", ["N2.grand.json"]),
            ("dense_check", ["N2.grand.json"]),
            ("grand", ["N2.grand.json"]),
        ]:
            result = subprocess.run(
                [sys.executable, "-IB", "-Werror", HERE / (cli + ".py"), *(DATA / name for name in args)],
                capture_output=True,
                timeout=20,
                check=False,
            )
            self.assertEqual(result.returncode, 2)
            self.assertFalse(result.stdout)
            error = read_json(result.stderr)
            self.assertEqual(error["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            self.assertTrue(error["fix"])
            self.assertFalse(error["admitted"] or error["grants"])
        self.assertEqual((DATA / "N2.grand.json").read_bytes(), self.grand)


if __name__ == "__main__":
    unittest.main()
