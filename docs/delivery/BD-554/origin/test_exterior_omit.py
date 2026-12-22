"""Keep each omitted distance unseen by its estimator and recompute the resulting response."""

import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_check
import exterior_gas as gas
import exterior_omit as trial
import score
from study import DomainError
from test_exterior_grid import direct_nodes, direct_shifts, direct_values


class Reconstruction(unittest.TestCase):
    def test_no_leakage_or_endpoint_extrapolation(self):
        grid = np.arange(72, dtype=float).reshape(9, 8)
        for method in gas.METHODS:
            for j in range(1, 7):
                keep = np.arange(8) != j
                changed = grid.copy()
                changed[:, j] = np.nan
                estimate = trial.replace_shell(changed, j, method)
                np.testing.assert_array_equal(estimate[:, keep], grid[:, keep])
                np.testing.assert_array_equal(estimate, trial.replace_shell(grid, j, method))
                xs = np.linspace(2.4, 6.7, 92)[1:-1]
                no_column = direct_values(xs, gas.R[keep], grid[:, keep], method == "scaled")
                np.testing.assert_allclose(gas.interpolate(estimate, xs, method), no_column, atol=1e-12)
        for bad in (-1, 0, True, 7, 8, 2.5):
            self.assertRaises(DomainError, trial.replace_shell, grid, bad, "scaled")
        self.assertRaises(DomainError, trial.replace_shell, grid, 2, "unsupported")
        self.assertRaises(DomainError, trial.replace_shell, grid[:, 1:], 2, "linear")
        self.assertRaises(DomainError, trial.compare_energy, grid, -np.ones_like(grid))

    def test_exact_interpolation_and_ties(self):
        r = gas.R[None, :]
        y = np.arange(9)[:, None]
        for method, field in (("scaled", (y + 2 / r) / r**6), ("linear", y + 2 * r)):
            for j in range(1, 7):
                np.testing.assert_allclose(trial.replace_shell(field, j, method), field, rtol=1e-13)
        for row in trial.compare_energy(np.zeros((9, 8)), np.ones((9, 8))):
            self.assertFalse(row["scaled_smaller"])
            if "new_test" in row:
                self.assertFalse(row["new_test"]["passed"])
                self.assertFalse(row["new_test"]["separated"])


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.omit = score.load_diagnostic(trial.ARCHIVE)
        cls.result = score.load_diagnostic(gas.ARCHIVE)
        cls.x = np.asarray(cls.result["D_K"])
        cls.noise = np.asarray(cls.result["noise_K"])

    def test_new_groups_only(self):
        actual = exterior_check.archived()
        self.assertEqual(self.omit["comparisons"], trial.compare_energy(self.x, self.noise))
        for j, row in enumerate(self.omit["comparisons"], 1):
            r = gas.R[j]
            self.assertEqual(row["r_A"], r)
            keep = np.arange(8) != j
            for method in ("scaled", "linear"):
                pred = direct_values(
                    np.array([r]), gas.R[keep], self.x[:, keep], method == "scaled"
                ).ravel()
                values = row[method]
                np.testing.assert_allclose(pred, values["predicted_K"], atol=1e-14)
                np.testing.assert_allclose(pred - self.x[:, j], values["errors_K"], atol=1e-14)
            if r not in (2.7, 5.1):
                self.assertNotIn("new_test", row)
                continue
            targets = [p["pose"] for z in actual["radii"] if z["r_A"] == r for p in z["rows"] if p["new"]]
            fresh = row["new_test"]
            self.assertEqual(fresh["poses"], targets)
            for method in ("scaled", "linear"):
                error = abs(np.array(row[method]["errors_K"])[np.array(targets) - 1])
                self.assertAlmostEqual(fresh[method]["mae_K"], float(error.mean()), places=14)
            self.assertIs(fresh["passed"], fresh["scaled"]["mae_K"] < fresh["linear"]["mae_K"])
            self.assertIs(self.omit["tests"][f"new_{r:.2f}"], fresh["passed"])

    def test_all_contributions_without_imputing_any_column(self):
        cfg, data, _ = score.hydrogen_excitation()
        k = np.asarray(cfg["r_A"])
        w = np.asarray(cfg["orientations"])[:, 3]
        x, dr = direct_nodes(k, 2.4, 6.7, 2)
        far, weights = direct_nodes(k, 1.8, 19, 5)
        result = trial.evaluate()
        for (t, fields), row, original, fresh in zip(
            gas.references(cfg, data), self.omit["rows"], self.result["rows"], result["rows"], strict=True
        ):
            self.assertEqual(t, row["T_K"])
            for model, a, b in (("native", "conventional", "ci"), ("transfer", "full", "post")):
                before, after = fields[a], fields[b]
                full = direct_shifts(far, weights, k, before, w, t, after=after)
                part = row[model]["DZ_only"]
                self.assertAlmostEqual(part["total"], float(full.sum()), delta=1e-10)
                self.assertAlmostEqual(part["inner"], float(full[:, far < 2.4].sum()), delta=1e-10)
                self.assertAlmostEqual(part["tail"], float(full[:, far > 6.7].sum()), delta=1e-10)
                self.assertAlmostEqual(
                    part["missing_net_fraction"],
                    abs((part["inner"] + part["tail"]) / part["total"]),
                    places=13,
                )
                for method in gas.METHODS:
                    trial_row = row[model][method]
                    changes = trial_row["omitted"]
                    self.assertEqual(len(changes), 6)
                    base = direct_values(x, gas.R, self.x, method == "scaled")
                    reference = direct_shifts(x, dr, k, after, w, t, delta=base)
                    whole = original[model][method]["bands"]["covered"]
                    for j, entry in enumerate(changes, 1):
                        self.assertEqual(entry["omit_A"], gas.R[j])
                        keep = np.arange(8) != j
                        for direction, key in ((0, "signed"), (-1, "low"), (1, "high")):
                            pred = direct_values(
                                x,
                                gas.R[keep],
                                (self.x + direction * self.noise)[:, keep],
                                method == "scaled",
                            )
                            shift = direct_shifts(x, dr, k, after, w, t, delta=pred)
                            if direction:
                                opposing = whole["high" if direction < 0 else "low"]
                                self.assertAlmostEqual(
                                    entry[key], float(shift.sum()) - opposing, delta=1e-11
                                )
                            else:
                                change = shift - reference
                                self.assertAlmostEqual(entry["signed"], float(change.sum()), delta=1e-11)
                                self.assertAlmostEqual(
                                    entry["absolute"], float(abs(change).sum()), delta=1e-11
                                )
                                np.testing.assert_allclose(
                                    entry["pose_changes"], change.sum(axis=1), rtol=0, atol=1e-11
                                )
                        self.assertLessEqual(entry["max_quadrature_difference"], 1e-9)
                        replay = fresh[model][method]["omitted"][j - 1]
                        self.assertAlmostEqual(replay["signed"], entry["signed"], delta=1e-12)
                    worst = max(changes, key=lambda e: abs(e["signed"]))
                    self.assertEqual(worst["omit_A"], trial_row["largest_signed_at_A"])
                    self.assertIs(
                        abs(worst["signed"]) > trial_row["numerical_change"], trial_row["exceeds_numerical"]
                    )
        self.assertEqual(result["tests"], self.omit["tests"])
        self.assertIs(self.omit["passed"], all(result["tests"].values()))
        self.assertFalse(result["admitted"])
        self.assertFalse(result["writes_to_chemdb"])
        self.assertEqual(result["colour"], "Estimated")


if __name__ == "__main__":
    unittest.main()
