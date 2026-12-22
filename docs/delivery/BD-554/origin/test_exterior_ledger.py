"""Replay every paired electronic difference, propagation and decision from public study inputs."""

import copy
import hashlib
import json
import math
import subprocess
import sys
import unittest
from decimal import Decimal, localcontext
from itertools import product
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import exterior
import exterior_check as audit
import exterior_gas as gas
import exterior_grid as grid
import exterior_inputs as inputs
import gas_support as prior
import score
import tilt
import triple
from study import DomainError
from test_exterior_grid import direct_nodes, direct_shifts, direct_values

DIAG = HERE / "diagnostics"


def recalculate(plan, raw):
    """Subtract coupled-cluster from full CI inside each fragment before combining the three fragments."""
    values = {}
    with localcontext() as ctx:
        ctx.prec = 45
        for row in raw["rows"]:
            (a, b, pair) = [
                Decimal(str(f["energies"][3])) - Decimal(str(f["energies"][2])) for f in row["hartree"]
            ]
            mode, i, r = row["job"]
            values[mode, i + 1, r] = float((pair - a - b) * Decimal(str(plan["hartree_K"])))
    return values


def set_value(data, path, value):
    for element in path[:-1]:
        data = data[element]
    data[path[-1]] = value


class Ledger(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plan = exterior.protocol()
        cls.raw = score.load_diagnostic(exterior.RAW)
        cls.study = audit.archived()
        cls.result = score.load_diagnostic(gas.ARCHIVE)
        cls.stress = score.load_diagnostic(grid.ARCHIVE)
        cls.values = recalculate(cls.plan, cls.raw)

    def test_identity_and_replay(self):
        for name, item in [
            (exterior.LOCK, self.plan),
            (exterior.RAW, self.raw),
            (exterior.SCORE, self.study),
            (gas.ARCHIVE, self.result),
            (grid.ARCHIVE, self.stress),
        ]:
            blob = (DIAG / name).read_bytes()
            self.assertEqual(hashlib.sha256(blob).hexdigest(), score.DIAGNOSTICS[name])
            self.assertEqual(item["colour"], "Estimated")
            self.assertEqual(item["grants"], [])
            self.assertIs(item["admitted"], False)
            self.assertIs(item["writes_to_chemdb"], False)
            self.assertIs(item["numerical_only"], True)
            self.assertIs(item["post_reveal"], True)
            for filename, digest in item.get("sources", {}).items():
                self.assertEqual(hashlib.sha256((DIAG / filename).read_bytes()).hexdigest(), digest)
        self.assertEqual(tilt.encode(self.plan), (DIAG / exterior.LOCK).read_bytes())
        self.assertEqual(
            tilt.encode(audit.evaluate((DIAG / exterior.RAW).read_bytes())),
            (DIAG / exterior.SCORE).read_bytes(),
        )
        self.assertEqual([r["job"] for r in self.raw["rows"]], self.plan["jobs"])
        self.assertLess(self.raw["elapsed_s"] + self.raw["prior_charge_s"], 3100)
        self.assertLess(max(x["peak_MiB"] for x in self.raw["rows"]), 13000)
        self.assertTrue(self.study["usable"])
        self.assertTrue(all(self.study["controls"]["checks"].values()))
        # The new work cannot replace the phase forecasts or promote the previous failed energy test.
        earlier = score.load_diagnostic(triple.SCORE)["comparison"]
        self.assertEqual((earlier["hits"], earlier["passed"]), (13, False))
        self.assertEqual(score.load_diagnostic(triple.LOCK)["limits"]["required"], 14)
        for name, digest in score.FROZEN.items():
            self.assertEqual(
                hashlib.sha256((HERE / "frozen" / name / "forecast.json").read_bytes()).hexdigest(), digest
            )

    def test_tighter_paired_controls(self):
        controls, values = self.study["controls"], self.values
        repeats = []
        self.assertEqual(len(controls["repeats"]), 7)
        for row in controls["repeats"]:
            i, r = row["pose"], row["r_A"]
            a = values["dz_tight", i, r] - values["dz", i, r]
            b = values["tight", i, r] - values["tz", i, r]
            for key, x in (("D_change_K", b - a), ("dz_change_K", a), ("tz_change_K", b)):
                self.assertAlmostEqual(row[key], x, delta=2e-9)
            repeats.append(abs(b - a))
        self.assertAlmostEqual(max(repeats), controls["max_paired_repeat_K"], delta=2e-9)
        monomer, symmetry = [], []
        for row in self.raw["rows"]:
            a, b, _ = row["hartree"]
            for ghost in (a, b):
                self.assertEqual(ghost["electrons"], 2)
                monomer.append(abs(ghost["energies"][1] - ghost["energies"][3]) * self.plan["hartree_K"])
            if row["job"][1] not in (3, 4, 5):
                symmetry.extend(
                    abs(x - y) * self.plan["hartree_K"]
                    for x, y in zip(a["energies"], b["energies"], strict=True)
                )
        self.assertEqual(controls["max_monomer_K"], max(monomer))
        self.assertEqual(controls["max_symmetry_K"], max(symmetry))
        self.assertAlmostEqual(
            controls["noise_K"], max(2e-5, 2 * max(repeats), 8 * max(monomer + symmetry)), delta=4e-9
        )

    def test_forecasts_from_fragments_and_angular_means(self):
        values = self.values
        weights = np.array(self.plan["orientations"])[:, 3]
        predictions = {(r["pose"], r["r_A"]): r["D_K"] for r in self.plan["forecasts"]}
        seen = set()
        for shell in self.study["radii"]:
            r = shell["r_A"]
            errors, refs, noise, predicted = [], [], [], []
            counts = {"negative": 0, "positive": 0, "unresolved": 0}
            for row in shell["rows"]:
                i = row["pose"]
                if row["new"]:
                    key = i, r
                    self.assertNotIn(key, seen)
                    seen.add(key)
                    dz, tz = values["dz", i, r], values["tz", i, r]
                    direct, forecast = tz - dz, predictions[key]
                    errors.append(forecast - direct)
                    self.assertAlmostEqual(dz, row["dz_K"], delta=5e-10)
                    self.assertAlmostEqual(tz, row["tz_K"], delta=5e-10)
                    self.assertAlmostEqual(errors[-1], row["error_K"], delta=1e-9)
                    counts[row["sign"]] += 1
                    noise.append(self.study["controls"]["noise_K"])
                else:
                    direct = forecast = next(
                        x["actual_K"] - x["forecast_K"]
                        for x in score.load_diagnostic(triple.SCORE)["comparison"]["rows"]
                        if x["r_A"] == r and x["pose"] == i
                    )
                    self.assertIsNone(row["error_K"])
                    noise.append(1e-3)
                self.assertAlmostEqual(direct, row["D_K"], delta=1e-9)
                self.assertAlmostEqual(forecast, row["forecast_K"], delta=1e-12)
                self.assertEqual(row["noise_K"], noise[-1])
                self.assertEqual(
                    row["sign"],
                    "unresolved" if abs(direct) <= noise[-1] else "negative" if direct < 0 else "positive",
                )
                refs.append(direct)
                predicted.append(forecast)
            self.assertEqual(shell["directions"], counts)
            self.assertEqual(shell["count"], len(errors))
            avg, cutoff = weights @ refs, weights @ noise
            err = np.abs(errors)
            null = np.mean([abs(v) for i, v in enumerate(refs, 1) if (i, r) in predictions])
            signed = weights @ predicted - avg
            for key, value in (
                ("mean_K", avg),
                ("mae_K", err.mean()),
                ("max_K", err.max()),
                ("mean_noise_K", cutoff),
                ("mean_error_K", signed),
                ("null_mae_K", null),
            ):
                self.assertAlmostEqual(shell[key], float(value), delta=1e-9)
            verdict = {
                "mae": err.mean() * r**6 <= 45,
                "maximum": err.max() * r**6 <= 100,
                "improvement": err.mean() <= 0.5 * null,
                "negative": avg < -cutoff,
                "mean": abs(signed) * r**6 <= 30,
            }
            self.assertEqual(shell["tests"], verdict)
            self.assertIs(shell["passed"], all(verdict.values()))
        self.assertEqual(seen, set(predictions))
        self.assertEqual(len(seen), 39)
        self.assertIs(self.study["passed"], all(r["passed"] for r in self.study["radii"]))

    def test_bad_schedules_and_provenance_refuse(self):
        for path, value in [
            (["rows", 0, "job", 1], False),
            (["rows", 2, "job", 0], "tz"),
            (["rows", 1, "job", 2], 6.7),
            (["rows", 0, "hartree", 2, "orbitals"], 92),
            (["rows", 0, "hartree", 0, "electrons"], 4),
            (["rows", 0, "hartree", 1, "energies", 2], None),
            (["rows", 1, "hartree", 2, "calls"], 0),
            (["rows", 1, "peak_MiB"], 13000),
            (["rows", 0, "wall_s"], self.raw["elapsed_s"]),
            (["lock"], "stale"),
            (["pyscf"], "wrong"),
            (["grants"], ["phase"]),
            (["admitted"], True),
            (["writes_to_chemdb"], True),
            (["prior_charge_s"], 3100),
            (["workers"], 2),
            (["blas_threads"], 6),
        ]:
            with self.subTest(path=path):
                data = copy.deepcopy(self.raw)
                set_value(data, path, value)
                self.assertRaises(DomainError, audit.evaluate, tilt.encode(data))
        self.assertRaises(
            DomainError, audit.evaluate, tilt.encode({**self.raw, "rows": self.raw["rows"][:-1]})
        )

    def test_veto_withholds_predictions(self):
        for mode, fragment, reason in [
            ("tight", 2, "repeat"),
            ("dz_tight", 2, "repeat"),
            ("dz", 2, "recovery"),
            ("tz", 0, "monomer"),
            ("tz", 2, "residual"),
        ]:
            data = copy.deepcopy(self.raw)
            row = next(x for x in data["rows"] if x["job"][0] == mode)
            state = row["hartree"][fragment]
            if reason == "residual":
                state["independent"] = 1.1e-8
            else:
                state["energies"][3] += 1e-7
            rejected = audit.evaluate(tilt.encode(data))
            self.assertFalse(rejected["controls"]["checks"][reason])
            self.assertFalse(rejected["usable"])
            self.assertEqual(rejected["radii"], [])
            self.assertIsNone(rejected["passed"])

    def test_cli_refusal(self):
        for path in (DIAG / triple.RAW, DIAG / exterior.LOCK):
            process = subprocess.run(
                [sys.executable, "-IB", "-Werror", HERE / "exterior_check.py", path],
                text=True,
                capture_output=True,
                check=False,
                timeout=30,
            )
            self.assertEqual(process.returncode, 2)
            self.assertEqual(process.stdout, "")
            detail = json.loads(process.stderr)
            self.assertEqual(detail["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            self.assertTrue(detail["fix"])
            self.assertEqual(detail["grants"], [])

    def test_withhold_partial_or_mismatched_evidence(self):
        cfg, data, _ = score.hydrogen_excitation()
        for path, value in [
            (["usable"], False),
            (["lock"], "unrelated"),
            (["controls", "checks"], {}),
            (["radii", 0, "rows", 0, "pose"], 2),
            (["radii", 1, "rows", 8, "noise_K"], 0),
            (["radii", 0, "rows", 0, "D_K"], float("nan")),
            (["radii", 3, "rows", 1, "D_K"], 42),
            (["radii", 4, "rows"], self.study["radii"][4]["rows"][:1] + self.study["radii"][4]["rows"][2:]),
        ]:
            with self.subTest(path=path):
                damaged = copy.deepcopy(self.study)
                set_value(damaged, path, value)
                self.assertRaises(DomainError, gas.samples, self.plan, damaged, cfg, data)
        self.assertRaises(DomainError, gas.samples, self.plan, self.study, {**cfg, "bond_A": 0.7}, data)

    def test_replay_gas_and_control(self):
        # A numerical replay tolerates roundoff from different supported BLAS implementations.
        def equivalent(replayed, saved):
            if type(replayed) is float:
                self.assertTrue(math.isclose(replayed, saved, rel_tol=1e-11, abs_tol=1e-12))
            elif type(replayed) is dict:
                self.assertEqual(replayed.keys(), saved.keys())
                for k, v in replayed.items():
                    equivalent(v, saved[k])
            elif isinstance(replayed, list):
                for a, b in zip(replayed, saved, strict=True):
                    equivalent(a, b)
            else:
                self.assertEqual(replayed, saved)

        equivalent(gas.evaluate(), self.result)
        equivalent(grid.evaluate(), self.stress)
        self.assertIs(self.result["pose_forecast_passed"], self.study["passed"])
        self.assertEqual(self.result["radii_A"], [2.4, 2.7, 2.95, 3.32, 3.96, 4.55, 5.1, 6.7])
        self.assertEqual(self.result["unit"], "cm3/mol")
        self.assertEqual(
            self.result["ranges_A"],
            {"inner": [2.4, 2.7], "window": [2.7, 4.55], "near": [4.55, 5.1], "far": [5.1, 6.7]},
        )

    def test_direct_classical_response(self):
        cfg, data, _ = score.hydrogen_excitation()
        knots = np.asarray(cfg["r_A"])
        anchors = np.array(self.result["radii_A"])
        weights = np.asarray(cfg["orientations"])[:, 3]
        main = np.asarray(self.result["D_K"])
        noise = np.asarray(self.result["noise_K"])
        _, points = prior.observations(cfg, data)
        for i in range(9):
            for j, r in enumerate(anchors):
                if (i, r) in points:
                    value, level = points[i, r], 0.001
                else:
                    value = self.values["tz", i + 1, r] - self.values["dz", i + 1, r]
                    level = self.study["controls"]["noise_K"]
                self.assertAlmostEqual(main[i, j], value, delta=1e-9)
                self.assertEqual(noise[i, j], level)
        x, dr = direct_nodes(knots, 2.4, 6.7, 3, 27)
        regions = {**self.result["ranges_A"], "outer": [4.55, 6.7], "covered": [2.4, 6.7]}
        tests = {}
        for (t, fields), row in zip(gas.references(cfg, data), self.result["rows"], strict=True):
            self.assertEqual(t, row["T_K"])
            for model, base in (("native", "ci"), ("transfer", "post")):
                for method in ("scaled", "linear"):
                    saved = row[model][method]
                    self.assertLessEqual(saved["max_quadrature_difference"], 1e-9)
                    self.assertEqual(set(saved["bands"]), set(regions))
                    for sign, key in [(-1, "low"), (0, "signed"), (1, "high")]:
                        shift = direct_values(x, anchors, main + sign * noise, method == "scaled")
                        contrib = direct_shifts(x, dr, knots, fields[base], weights, t, delta=shift)
                        for band, (a, b) in regions.items():
                            section = saved["bands"][band]
                            subtotal = contrib[:, (x >= a) & (x < b)].sum(axis=1)
                            self.assertAlmostEqual(float(subtotal.sum()), section[key], delta=1e-11)
                            if sign == 0:
                                np.testing.assert_allclose(subtotal, section["poses"], atol=1e-11, rtol=0)
                                label = (
                                    "negative"
                                    if section["high"] < 0
                                    else "positive"
                                    if section["low"] > 0
                                    else "unresolved"
                                )
                                self.assertEqual(section["sign"], label)
                    if model == "native" and t in (100, 400):
                        a, b = (saved["bands"][x] for x in ("inner", "outer"))
                        if t == 100:
                            a, b = b, a
                        tests.setdefault(str(t), {})[method] = a["high"] < b["low"] and b["high"] < 0
        self.assertEqual(tests, self.result["tests"])
        self.assertIs(self.result["ordering_passed"], all(all(v.values()) for v in tests.values()))

    def test_shared_input_perturbations_at_all_corners(self):
        cfg, data, _ = score.hydrogen_excitation()
        _, old = prior.observations(cfg, data)
        weights = np.array(self.plan["orientations"])[:, 3]
        corners = np.array(list(product((-0.001, 0.001), repeat=12)))
        pivots = np.repeat([1, 4, 7], 3)
        archived = score.load_diagnostic(inputs.ARCHIVE)
        self.assertEqual(archived, inputs.evaluate())
        self.assertTrue(archived["registered_after_scoring"])
        self.assertIs(archived["forecast_passed"], self.study["passed"])
        for shell, sensitivity in zip(self.study["radii"], archived["groups"], strict=True):
            r = shell["r_A"]
            edge = 4.55 if r > 4 else 2.7
            anchors = corners[:, :3] + [old[i, edge] for i in (1, 4, 7)]
            twists = corners[:, 3:] + [old[i, 3.32] for i in range(9)]
            predicted = np.repeat(anchors, 3, axis=1) * (edge / r) ** 6
            predicted += (twists - twists[:, pivots]) * (3.32 / r) ** 6
            keep = [row["new"] for row in shell["rows"]]
            actual = np.array([row["D_K"] for row in shell["rows"]])
            errors = predicted - actual
            errors[:, np.logical_not(keep)] = 0  # The known pivot is identical on the two sides.
            scored = (errors @ weights) * r**6
            d = r**6 * weights[keep].sum() * self.study["controls"]["noise_K"]
            self.assertAlmostEqual(float(scored.min() - d), sensitivity["low"], delta=1e-10)
            self.assertAlmostEqual(float(scored.max() + d), sensitivity["high"], delta=1e-10)
            # The all-positive corner leaves the twist contrasts unchanged.
            expected = scored[-1] if edge == 4.55 else shell["scaled_mean_error_K_A6"]
            self.assertAlmostEqual(float(expected), sensitivity["common_positive_4.55"], delta=1e-10)
            for x in sensitivity["rows"]:
                i = x["pose"] - 1
                values = predicted[:, i]
                label = "negative" if max(values) < 0 else "positive" if min(values) > 0 else "unresolved"
                self.assertEqual(label, x["forecast_sign"])
                self.assertAlmostEqual(float(np.ptp(values) / 2), x["forecast_width_K"], delta=1e-12)
        for i in (1, 4, 7):
            self.assertRaises(DomainError, inputs.coefficients, i, 4.55)

    def test_old_limits_and_new_windows(self):
        saved = score.load_diagnostic(prior.ARCHIVE)
        tests = self.stress["tests"]
        for region, state in self.stress["limits"].items():
            self.assertEqual(len(state["points"]), 9 if region == "core" else 18)
            for multiplier, counts in state["counts"].items():
                observed = dict.fromkeys(("outside", "inside", "unresolved"), 0)
                for r in state["points"]:
                    cap = (
                        saved["core_scale_K"]
                        if region == "core"
                        else saved["tail_scale_K_A6"] / r["r_A"] ** 6
                    )
                    magnitude = abs(r["D_K"])
                    test = int(multiplier) * cap
                    word = (
                        "outside"
                        if magnitude - r["noise_K"] > test
                        else "inside"
                        if magnitude + r["noise_K"] <= test
                        else "unresolved"
                    )
                    self.assertEqual(word, r["verdict"][multiplier])
                    observed[word] += 1
                self.assertEqual(counts, observed)
        outside = sum(s["counts"]["1"]["outside"] for s in self.stress["limits"].values())
        self.assertIs(tests["outside_original_limits"], outside > 0)
        for row, ref, expanded in zip(self.stress["rows"], saved["rows"], self.result["rows"], strict=True):
            native = row["native"]
            self.assertIs(
                tests["smaller_absolute_error"][str(row["T_K"])],
                native["scaled"]["covered"]["absolute_error"]
                < native["linear"]["covered"]["absolute_error"],
            )
            if row["T_K"] == 100:
                self.assertIs(
                    tests["twists_improve_window_100K"],
                    native["scaled"]["window"]["absolute_error"]
                    < native["sparse"]["window"]["absolute_error"],
                )
            for model in ("native", "transfer"):
                for method, sparse in (("scaled", "five"), ("linear", "linear")):
                    change = row["windows"][model][method]
                    self.assertEqual(change["sparse"], ref[model]["additional"]["window"][sparse])
                    self.assertEqual(
                        change["completed"], expanded[model][method]["bands"]["window"]["signed"]
                    )
                    self.assertAlmostEqual(
                        change["difference"], change["completed"] - change["sparse"], places=14
                    )


if __name__ == "__main__":
    unittest.main()
