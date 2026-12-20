"""Independent checks of four-electron algebra, fragment subtraction and paired gas comparisons."""

import copy
import math
import sys
import time
import unittest
from decimal import Decimal
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import excitation as plan
import excitation_check as audit
import excitation_gas as gas
import four_electron
import score
from study import DomainError


def example(n):
    rng = np.random.default_rng(2091)
    h = rng.normal(size=(n, n)) * 0.01
    h = h + h.T + np.diag(np.arange(n) * 0.2)
    z = rng.normal(size=(12, n, n)) * 0.008
    z = z + z.transpose(0, 2, 1)
    v = np.einsum("aij,akl->ijkl", z, z, optimize=True)
    m = n * (n - 1) // 2
    return h, v, rng.normal(size=m * m)


def product_action(h, eri, c):
    """Embed a normalized determinant basis into four labelled coordinates and act on every pair."""
    n = len(h)
    u = np.eye(n)
    wedge = np.array(
        [(np.outer(u[i], u[j]) - np.outer(u[j], u[i])) / math.sqrt(2) for i in range(n) for j in range(i)]
    )
    tensor = np.einsum("aij,ak,kst->ijst", wedge, c.reshape(len(wedge), -1), wedge)
    out = np.zeros_like(tensor)
    for i in range(4):
        x = np.moveaxis(tensor, i, 0)
        out += np.moveaxis(np.einsum("pi,ijkl->pjkl", h, x), 0, i)
        for j in range(i):
            x = np.moveaxis(tensor, (j, i), (0, 1))
            y = np.einsum("piqj,ijkl->pqkl", eri, x)
            out += np.moveaxis(y, (0, 1), (j, i))
    return np.einsum("aij,ijst,kst->ak", wedge, out, wedge).ravel()


def check_solver():
    """Optional PySCF determinant test without a molecular input or held-out energy."""
    from pyscf import fci

    for n in (5, 8, 36):
        h, v, c = example(n)
        c /= np.linalg.norm(c)
        op = four_electron.Hamiltonian(h, v)
        stock = fci.direct_spin1
        effective = stock.absorb_h1e(h, v, n, 4, 0.5)
        np.testing.assert_allclose(
            op.action(c), stock.contract_2e(effective, c, n, 4).ravel(), atol=1e-12, rtol=0
        )
        np.testing.assert_allclose(op.diagonal(), stock.make_hdiag(h, v, n, 4), atol=1e-12, rtol=0)
        e, x, residual, _ = four_electron.solve(h, v, 1e-9, time.monotonic() + 60)
        if residual > 1e-9 or np.linalg.norm(stock.contract_2e(effective, x, n, 4).ravel() - e * x) > 1.05e-9:
            raise ValueError("unmatched solver residual")
        if n == 5:
            matrix = np.column_stack([product_action(h, v, b) for b in np.eye(len(c))])
            np.testing.assert_allclose(e, np.linalg.eigvalsh(matrix)[0], atol=1e-11, rtol=0)
        print(n, "orbitals,", len(c), "determinants, both actions, diagonal and Ritz residual agree")


class Operator(unittest.TestCase):
    def test_action_on_non_exchange_symmetric_vectors(self):
        for n in (3, 4, 6):
            h, v, x = example(n)
            op = four_electron.Hamiltonian(h, v)
            np.testing.assert_allclose(op.action(x), product_action(h, v, x), rtol=0, atol=1e-12)
            y = x[::-1]
            self.assertAlmostEqual(np.dot(x, op.action(y)), np.dot(y, op.action(x)), delta=1e-11)

    def test_matrix_diagonal_and_hermiticity(self):
        h, v, x = example(4)
        op = four_electron.Hamiltonian(h, v)
        a = np.column_stack([product_action(h, v, b) for b in np.eye(len(x))])
        np.testing.assert_allclose(op.diagonal(), np.diag(a), rtol=0, atol=1e-13)
        np.testing.assert_allclose(a, a.T, rtol=0, atol=1e-13)
        self.assertRaises(DomainError, four_electron.Hamiltonian, h, v[:2])
        self.assertRaises(DomainError, four_electron.Hamiltonian, np.eye(37), v)

    def test_predictions_and_controls(self):
        cfg = plan.protocol()
        self.assertEqual(len({tuple(x) for x in cfg["jobs"]}), 243)
        prior = score.load_diagnostic(plan.OLD)["curves"][24:]
        for key, factor in [("fitting", 0.01), ("excitation", 0.1)]:
            pred = np.array(cfg["forecasts"][key]["prediction_K"])
            for i, row in enumerate(prior):
                for j, (_, cc, triples, _) in enumerate(row["energies_K"]):
                    self.assertAlmostEqual((triples - cc) * factor, pred[i, j], places=13)
            self.assertTrue(audit.compare(cfg, key, pred)["passed"])
            flipped = pred.copy()
            flipped[:, 7] *= -1
            self.assertFalse(audit.compare(cfg, key, flipped)["checks"]["negative"])
            bad = pred.copy()
            bad[:, :3] += 100
            self.assertFalse(audit.compare(cfg, key, bad)["checks"]["poses"])
            self.assertRaises(DomainError, audit.compare, cfg, key, pred[:, :-1])
        self.assertRaises(DomainError, gas.grids, {}, {"integrate": False})


class Components(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cfg = plan.protocol()
        cls.raw = score.load_diagnostic(plan.RAW)
        cls.test = score.load_diagnostic(plan.SCORE)

    def test_all_fragment_subtractions(self):
        self.assertEqual(audit.evaluate((HERE / "diagnostics" / plan.RAW).read_bytes()), self.test)
        factor = Decimal(str(self.cfg["hartree_K"]))
        for row in self.raw["rows"]:
            mode, i, r = row["job"]
            j = self.cfg["r_A"].index(r)
            a, b, d = (
                [Decimal(str(x)) for x in [*v["fit"], *v["direct"], v["ci"]["total"]]] for v in row["hartree"]
            )
            totals = [float((z - x - y) * factor) for x, y, z in zip(a, b, d, strict=True)]
            target = self.test["interaction_K"][i][j]
            np.testing.assert_allclose(totals, target, rtol=0, atol=5e-9 if mode == "main" else 0.002)
            for k, key in [(7, "fitting"), (8, "excitation")]:
                old = 3 if k == 7 else 7
                fragment_change = [v[k] - v[old] for v in (a, b, d)]
                direct = float(factor * (fragment_change[2] - fragment_change[0] - fragment_change[1]))
                if mode == "main":
                    self.assertAlmostEqual(direct, self.test["errors"][key]["actual_K"][i][j], delta=5e-9)

    def test_angular_averages_and_all_errors(self):
        for key, forecast in self.cfg["forecasts"].items():
            result = self.test["errors"][key]
            hits = 0
            errors = []
            for j in range(26):
                weighted = []
                for i, (_, _, _, weight) in enumerate(self.cfg["orientations"]):
                    pred = forecast["prediction_K"][i][j]
                    act = result["actual_K"][i][j]
                    errors.append(pred - act)
                    weighted.append(weight * act)
                    self.assertAlmostEqual(errors[-1], result["error_K"][i][j])
                    hits += abs(pred - act) <= max(forecast["absolute_K"], 0.5 * abs(pred))
                self.assertAlmostEqual(math.fsum(weighted), result["angular_K"][j], places=12)
            self.assertEqual(hits, result["hits"])
            self.assertEqual(sum(r["hits"] for r in result["region"]), hits)
            self.assertEqual(sum(r["count"] for r in result["region"]), 234)
            self.assertAlmostEqual(math.fsum(map(abs, errors)) / 234, result["MAE_K"], places=12)

    def test_reject_invalid_runs(self):
        for path, bad in [
            (["lock"], "bad"),
            (["grants"], ["validation"]),
            (["prior_charge_s"], -1),
            (["workers"], 5),
            (["elapsed_s"], 2101),
            (["rows"], self.raw["rows"][:-1]),
            (["rows", 0, "job", 1], False),
            (["rows", 0, "job"], self.raw["rows"][1]["job"]),
            (["rows", 0, "wall_s"], 0),
            (["rows", 0, "peak_MiB"], 2500),
            (["rows", 0, "hartree", 2, "ci", "weight"], math.inf),
            (["rows", 0, "hartree", 0, "fit", 3], -100),
            (["rows", 0, "hartree", 2, "ci", "calls"], True),
        ]:
            example = copy.deepcopy(self.raw)
            obj = example
            for k in path[:-1]:
                obj = obj[k]
            obj[path[-1]] = bad
            self.assertRaises(DomainError, audit.recover, example, self.cfg)

    def test_every_control_can_veto_propagation(self):
        for key, row, k in [
            ("ghost", 0, "total"),
            ("residual", 0, "independent"),
            ("repeat", 234, "total"),
            ("replay", 1, "fit"),
        ]:
            raw = copy.deepcopy(self.raw)
            state = raw["rows"][row]["hartree"][0 if key == "ghost" else 2]
            if k == "fit":
                state["fit"][1] += 1e-5
            else:
                state["ci"][k] += 1e-5
            self.assertFalse(audit.recover(raw, self.cfg)[1]["checks"][key])


class Paths(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cfg, cls.comparison, cls.ledger = score.hydrogen_excitation()
        if not cls.comparison["integrate"]:
            if cls.ledger is not None:
                raise AssertionError("failed controls must veto integration")
            raise unittest.SkipTest("numerical controls withheld gas comparison")
        cls.rows = cls.ledger["rows"]

    def test_native_and_transferred_interactions(self):
        x = np.array(self.comparison["interaction_K"])
        baseline = np.full(x.shape[:2], 10.0)
        fields = gas.grids(dict.fromkeys(["rigid", "finite", "full"], baseline), self.comparison)
        np.testing.assert_array_equal(fields["fitted"], x[:, :, 3])
        np.testing.assert_array_equal(fields["conventional"], x[:, :, 7])
        np.testing.assert_array_equal(fields["ci"], x[:, :, 8])
        expected = (x[:, :, 8] - x[:, :, 5]) - (x[:, :, 3] - x[:, :, 1])
        np.testing.assert_allclose(fields["combined"] - baseline, expected, atol=1e-10, rtol=0)
        np.testing.assert_allclose(fields["post"] - baseline, x[:, :, 8] - x[:, :, 7], atol=1e-10, rtol=0)

    def test_paired_estimates_and_bands(self):
        _, _, prior = score.hydrogen_six()
        for row, old in zip(self.rows, prior["rows"], strict=True):
            for control in ("finite", "full"):
                self.assertEqual(old["matched"][control], row["matched"][control])
                self.assertEqual(old["blocks"][control], row["blocks"][control])
            for method, (a, b) in self.ledger["contrasts"].items():
                diff = np.subtract(row["blocks"][b], row["blocks"][a])
                self.assertEqual(diff.shape, (8, 3))
                pair = row["contrasts"][method]
                q = pair["quantum"]
                mean = math.fsum(diff[:, -1]) / 8
                self.assertAlmostEqual(q["mean"], mean, places=12)
                self.assertAlmostEqual(
                    q["SE"], math.sqrt(math.fsum((x - mean) ** 2 for x in diff[:, -1]) / 56), places=12
                )
                self.assertAlmostEqual(
                    pair["classical"], row["classical"][b] - row["classical"][a], places=12
                )
                bands = pair["bands"]
                self.assertEqual(len(bands["signed"]), 4)
                self.assertAlmostEqual(math.fsum(bands["signed"]), pair["classical"], delta=1e-8)
                for left, right in zip(bands["signed"], bands["absolute"], strict=True):
                    self.assertLessEqual(abs(left), right + 1e-12)

    def test_outer_variance_and_decisions(self):
        self.assertEqual(gas.assess(self.cfg, self.rows), self.ledger["checks"])
        for row in self.rows:
            a, b = (row["matched"][k] for k in ("full", "combined"))
            x = np.subtract(b["quantum_minus_classical"], a["quantum_minus_classical"])[:, 0, -1]
            y = np.subtract(row["blocks"]["combined"], row["blocks"]["full"])[:, -1]
            total = row["matched_change"]["quantum"]
            self.assertAlmostEqual(total["SE"] ** 2, (np.var(x, ddof=1) + np.var(y, ddof=1)) / 8, places=14)
            self.assertAlmostEqual(total["mean"], b["combined"]["mean"] - a["combined"]["mean"], places=12)
        altered = copy.deepcopy(self.rows)
        altered[-1]["seeds"][0] += 1
        self.assertRaises(DomainError, gas.assess, self.cfg, altered)
        altered = copy.deepcopy(self.rows)
        altered[0]["matched"]["full"]["seeds"][0] += 1
        self.assertRaises(DomainError, gas.tail_shift, altered[0])
        for label in ("native", "transfer"):
            altered = copy.deepcopy(self.rows)
            changes = altered[0]["contrasts"]
            changes[label + "_fit"]["quantum"].update(mean=-0.04, SE=0.01)
            changes[label + "_post"]["classical"] = -0.10
            altered[0]["quantum"]["ci"]["last_step"]["mean"] = 1
            altered[0]["matched"]["combined"]["quantum_correction"]["mean"] = 1
            tests = gas.assess(self.cfg, altered)
            self.assertEqual(tests["models"][label][0], {"fit": False, "post": False})
            self.assertFalse(tests["joins"] or tests["slices"] or tests["passed"])


if __name__ == "__main__":
    if sys.argv[1:] == ["--solver"]:
        check_solver()
    else:
        unittest.main()
