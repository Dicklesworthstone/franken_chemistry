"""Reconstruct the declared hydrogen tests without using the scoring helpers."""

import copy
import math
import statistics
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_gas
import score
import window_check as audit
import window_paths as paths
from study import DomainError


def summary(values):
    return statistics.mean(values), statistics.stdev(values) / math.sqrt(8)


class Score(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock = paths.protocol()
        cls.raw = score.load_diagnostic(paths.RAW)
        cls.base = score.load_diagnostic("H2.excitation-gas.json")
        cls.classical = score.load_diagnostic(exterior_gas.ARCHIVE)
        cls.report = audit.archived()

    def test_replay_all_controls_and_eligibility(self):
        count = 0
        for row, prior in zip(self.raw["rows"], self.base["rows"], strict=True):
            for k, surface in (("native", "ci"), ("transfer", "post")):
                for block, old in zip(row["controls"][k], prior["blocks"][surface], strict=True):
                    for u, v in zip(block, old, strict=True):
                        self.assertAlmostEqual(u, v, delta=1e-10)
                        count += 1
        self.assertEqual(count, 288)
        self.assertEqual(self.report["control_values"], count)
        self.assertLessEqual(self.report["max_batch_error"], 1e-11)
        self.assertIs(self.report["pose_forecast_passed"], False)
        for data in (self.report, self.raw, self.lock):
            self.assertEqual(data["colour"], "Estimated")
            self.assertIs(data["admitted"], False)
            self.assertIs(data["writes_to_chemdb"], False)
            self.assertIs(data["numerical_only"], True)
            self.assertIs(data["post_reveal"], True)
            self.assertEqual(data["grants"], [])

    def test_independent_paired_screens(self):
        tally = {}
        for row, raw, ref in zip(
            self.report["rows"], self.raw["rows"], self.classical["rows"], strict=True
        ):
            t = row["T_K"]
            for model in ("native", "transfer"):
                for method in ("scaled", "linear"):
                    case = row[model][method]
                    data = raw["blocks"][model][method]
                    for i, scenario in enumerate(("low", "signed", "high")):
                        c = ref[model][method]["bands"]
                        stats = case["scenarios"][scenario]["quantum"]
                        prev = []
                        for j in range(3):
                            table = []
                            for b in data:
                                inner, window, near, far = b["parts"][i][j]
                                self.assertAlmostEqual(
                                    inner + window + near + far, b["whole"][i][j], delta=1e-11
                                )
                                total = b["whole"][i][j] + c["covered"][scenario]
                                inner += c["inner"][scenario]
                                outer = near + far + c["near"][scenario] + c["far"][scenario]
                                table.append(
                                    {
                                        "total": total,
                                        "inner": inner,
                                        "outer": outer,
                                        "outer_minus_inner": outer - inner,
                                        "quantum_minus_classical": b["whole"][i][j],
                                    }
                                )
                            for key in table[0]:
                                values = [r[key] for r in table]
                                self.assertAlmostEqual(
                                    stats[key]["slice_means"][j], statistics.mean(values), delta=1e-12
                                )
                                if j == 2:
                                    mean, se = summary(values)
                                    self.assertAlmostEqual(stats[key]["mean"], mean, delta=1e-12)
                                    self.assertAlmostEqual(stats[key]["SE"], se, delta=1e-12)
                                    delta, err = summary(
                                        [r[key] - s[key] for r, s in zip(table, prev, strict=True)]
                                    )
                                    self.assertAlmostEqual(stats[key]["last"]["mean"], delta, delta=1e-12)
                                    self.assertAlmostEqual(stats[key]["last"]["SE"], err, delta=1e-12)
                            prev = table
                    tests = {"negative_total": ("total", -1, 0)}
                    if t in (100, 400):
                        tests.update(
                            negative_inner=("inner", -1, 0),
                            negative_outer=("outer", -1, 0),
                            ordering=("outer_minus_inner", 1 if t == 400 else -1, 0),
                        )
                    if t == 100 and method == "scaled":
                        tests["weaker"] = ("quantum_minus_classical", 1, 0.001)
                    self.assertEqual(set(tests), set(case["tests"]))
                    for label, (key, sign, target) in tests.items():
                        stat = case["scenarios"]["signed"]["quantum"][key]
                        step = stat["last"]
                        ok = (
                            sign * (stat["mean"] - target) > 3 * stat["SE"]
                            and abs(step["mean"]) + 3 * step["SE"] <= 0.001
                        )
                        self.assertIs(case["tests"][label]["passed"], ok)
                        n = tally.setdefault(label, {"tested": 0, "passed": 0})
                        n["tested"] += 1
                        n["passed"] += int(ok)
        self.assertEqual(self.report["tests"], tally)
        self.assertEqual(sum(z["passed"] for z in tally.values()), 50)
        self.assertTrue(self.report["passed"])

    def test_raw_anchor_conservation_and_reversals(self):
        reversals = []
        for row, raw in zip(self.report["rows"], self.raw["rows"], strict=True):
            for model in ("native", "transfer"):
                for method in ("scaled", "linear"):
                    blocks = raw["blocks"][model][method]
                    contrast = row[model][method]["raw64"]["outer_minus_inner"]
                    for b in blocks:
                        self.assertAlmostEqual(math.fsum(b["anchor"]), math.fsum(b["direct"]), delta=1e-11)

                    def order(v):
                        return v[2] + v[3] - v[0]

                    diff = [order(b["anchor"]) - order(b["direct"]) for b in blocks]
                    mean, se = summary(diff)
                    self.assertAlmostEqual(contrast["anchor_minus_direct"]["mean"], mean)
                    self.assertAlmostEqual(contrast["anchor_minus_direct"]["SE"], se)
                    if contrast["direct"]["mean"] * contrast["anchor"]["mean"] < 0:
                        reversals.append((row["T_K"], model, method))
        self.assertEqual(
            reversals, [(300, "transfer", "scaled"), (300, "transfer", "linear"), (400, "native", "linear")]
        )

    def test_threshold_equality_does_not_count_or_override_step(self):
        limits = self.lock["limits"]
        stat = {"mean": 0.375, "SE": 0.125, "last": {"within": True}}
        self.assertFalse(audit.screen(stat, 1, 0, limits)["passed"])
        stat["mean"] = math.nextafter(0.375, 1)
        self.assertTrue(audit.screen(stat, 1, 0, limits)["passed"])
        stat["last"]["within"] = False
        self.assertFalse(audit.screen(stat, 1, 0, limits)["passed"])
        data = audit.array([[0, 0, 0.001] for _ in range(8)], (8, 3))
        self.assertTrue(audit.statistics(data, limits)["last"]["within"])
        self.assertFalse(audit.statistics(data * 1.01, limits)["last"]["within"])

    def test_refusals(self):
        for key in (
            "grants",
            "admitted",
            "lock",
            "rows",
            "temperature",
            "surface",
            "block",
            "wrong_shift",
            "nan",
            "sum",
            "anchor",
            "boolean",
        ):
            raw = copy.deepcopy(self.raw)
            row = raw["rows"][0]
            blocks = row["blocks"]["transfer"]["linear"]
            match key:
                case "grants":
                    raw[key] = ["validated"]
                case "admitted":
                    raw[key] = 0
                case "lock":
                    raw[key] = "wrong"
                case "rows":
                    raw[key].pop()
                case "temperature":
                    row["T_K"] = 101
                case "surface":
                    row["controls"]["transfer"] = row["controls"]["native"]
                case "block":
                    blocks.pop()
                case "wrong_shift":
                    blocks[0]["parts"].reverse()
                case "nan":
                    blocks[0]["whole"][0][0] = math.nan
                case "sum":
                    blocks[1]["parts"][1][1][1] += 1e-8
                case "anchor":
                    blocks[7]["anchor"][4] += 1e-8
                case "boolean":
                    blocks[0]["direct"][0] = False
            with self.subTest(key=key), self.assertRaises(DomainError):
                audit.analyze(raw, self.lock, self.base, self.classical)


if __name__ == "__main__":
    unittest.main()
