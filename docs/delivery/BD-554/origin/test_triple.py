"""Direct checks of the frozen basis comparison, costs and limits of radial inference."""

import copy
import json
import math
import sys
import unittest
from decimal import Decimal
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import triple
import triple_check as audit
from study import DomainError


class Forecast(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plan = triple.protocol()

    def test_locked_grid(self):
        cfg = self.plan
        old, result, _ = score.hydrogen_excitation()
        self.assertEqual(cfg["orientations"], old["orientations"])
        self.assertEqual(cfg["bond_A"], old["bond_A"])
        self.assertEqual(cfg["orbitals"], {"dz": 36, "tz": 92})
        main = [(i, r) for k, i, r in cfg["jobs"] if k == "tz"]
        self.assertEqual(
            main, [(i, r) for r in (2.7, 3.32, 4.55) for i in range(9) if r == 3.32 or i % 3 == 1]
        )
        for (i, r), f in zip(main, cfg["forecast_K"], strict=True):
            values = result["interaction_K"][i][old["r_A"].index(r)]
            self.assertEqual(f, values[-1] - values[-2])
        self.assertEqual(len(cfg["jobs"]), len(set(map(tuple, cfg["jobs"]))))
        self.assertEqual(cfg["limits"]["required"], 14)

    def test_each_forecast_rule_matters(self):
        jobs = [tuple(t) for t in self.plan["jobs"] if t[0] == "tz"]
        values = {job: [0, 0, 0, f] for job, f in zip(jobs, self.plan["forecast_K"], strict=True)}

        def verdict():
            return audit.compare(values, self.plan)

        self.assertTrue(verdict()["passed"])
        before = values[jobs[0]][3]
        values[jobs[0]][3] = -before
        self.assertEqual(verdict()["tests"], {"negative": False, "poses": True, "well": True})
        self.assertFalse(verdict()["passed"])
        values[jobs[0]][3] = 2 * before
        values[jobs[-1]][3] *= 2
        self.assertEqual(verdict()["tests"], {"negative": True, "poses": False, "well": True})
        values = {
            job: [0, 0, 0, f - (0.17 if job[2] == 3.32 else 0)]
            for job, f in zip(jobs, self.plan["forecast_K"], strict=True)
        }
        self.assertEqual(verdict()["tests"], {"negative": True, "poses": True, "well": False})

    def test_no_averaging_a_partial_radius(self):
        self.assertRaises(
            DomainError, audit.shell, [{"r_A": 2.7, "pose": 2}], self.plan["orientations"], [100]
        )


class Fragments(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plan = triple.protocol()
        cls.raw = score.load_diagnostic(triple.RAW)
        cls.score = audit.archived()

    def test_independent_counterpoise(self):
        self.assertTrue(self.score["usable"])
        self.assertTrue(all(self.score["controls"]["checks"].values()))
        actual = {tuple(x["job"]): x for x in self.raw["rows"]}
        rows = self.score["comparison"]["rows"]
        self.assertEqual(len(rows), 15)
        for row in rows:
            states = actual["tz", row["pose"] - 1, row["r_A"]]["hartree"]
            estimates = []
            for j in range(4):
                a, b, d = [Decimal.from_float(x["energies"][j]) for x in states]
                estimates.append(float((d - a - b) * Decimal.from_float(self.plan["hartree_K"])))
            np.testing.assert_allclose(estimates, row["interaction_K"], rtol=0, atol=1e-10)
            self.assertAlmostEqual(row["actual_K"], estimates[-1] - estimates[-2], delta=1e-10)
            self.assertAlmostEqual(row["error_K"], row["forecast_K"] - row["actual_K"], delta=1e-12)
            self.assertEqual(row["hit"], abs(row["error_K"]) <= max(0.02, 0.15 * abs(row["forecast_K"])))

    def test_angular_mean_and_local_integrand(self):
        test = self.score["comparison"]
        rows = [row for row in test["rows"] if row["r_A"] == 3.32]
        w = np.array([v[3] for v in self.plan["orientations"]])
        e = np.array([v["interaction_K"] for v in rows])
        pred = np.array([v["forecast_K"] for v in rows])
        self.assertAlmostEqual(test["well_actual_K"], w @ e[:, 3] - w @ e[:, 2], places=12)
        self.assertAlmostEqual(test["well_error_K"], w @ pred - test["well_actual_K"], places=12)
        self.assertEqual(test["hits"], sum(row["hit"] for row in test["rows"]))
        self.assertEqual(test["passed"], all(test["tests"].values()))
        for shell in self.score["classical_change_at_well_cm3_mol_A"]:

            def integrand(v, temperature=shell["T_K"]):
                return 2 * math.pi * 3.32**2 * 0.602214076 * (1 - w @ np.exp(-v / temperature))

            ref = integrand(e[:, 2])
            self.assertAlmostEqual(shell["using_DZ"], integrand(e[:, 2] + pred) - ref, places=12)
            self.assertAlmostEqual(shell["using_TZ"], integrand(e[:, 3]) - ref, places=12)
        self.assertNotIn("B2_cm3_mol", self.score)

    def test_bad_runs_are_rejected(self):
        for path, value in [
            (["rows", 3, "job", 1], True),
            (["rows", 3, "job", 2], 3.32),
            (["rows", 7], self.raw["rows"][6]),
            (["rows", 3, "hartree", 0, "orbitals"], 36),
            (["rows", 3, "hartree", 2, "electrons"], 2),
            (["rows", 1, "hartree", 2, "energies", 3], False),
            (["rows", -1, "hartree", 1, "residual"], -1.0),
            (["rows", 1, "peak_MiB"], 13001),
            (["rows", 1, "wall_s"], self.raw["elapsed_s"]),
            (["rows", 1, "hartree", 2, "calls"], None),
            (["rows", 3, "hartree", 0, "independent"], float("nan")),
            (["prior_charge_s"], 2400),
            (["blas_threads"], 6),
            (["workers"], True),
            (["admitted"], True),
            (["grants"], ["phase"]),
            (["lock"], "changed"),
            (["rows"], self.raw["rows"][:-1]),
        ]:
            with self.subTest(path=path):
                data = copy.deepcopy(self.raw)
                target = data
                for k in path[:-1]:
                    target = target[k]
                target[path[-1]] = value
                self.assertRaises(DomainError, audit.recover, data, self.plan)

    def test_first_bad_repeat_survives_a_good_last_repeat(self):
        # The duplicate here is a synthetic repeat of a *different* pose.
        plan, raw = copy.deepcopy((self.plan, self.raw))
        extra = copy.deepcopy(raw["rows"][3])
        extra["job"][0] = "tight"
        extra["peak_MiB"] = raw["rows"][-1]["peak_MiB"]
        extra["hartree"][2]["energies"][3] += 1e-7
        for state in extra["hartree"]:
            state.update(residual=1e-10, independent=1e-10)
        raw["rows"].insert(-1, extra)
        plan["jobs"].insert(-1, extra["job"])
        raw["elapsed_s"] += extra["wall_s"]
        _, controls = audit.recover_jobs(raw, plan, triple.LOCK, "fchem.h2.triple.v1")
        self.assertFalse(controls["checks"]["repeat"])
        self.assertAlmostEqual(controls["max_repeat_K"], 1e-7 * plan["hartree_K"], delta=1e-9)

    def test_absent_or_unpaired_controls_refuse(self):
        for missing in ["dz", "tight", "tz", "symmetric"]:
            plan, raw = copy.deepcopy((self.plan, self.raw))

            def keep(row, missing=missing):
                mode, i, _ = row["job"]
                return i // 3 == 1 if missing == "symmetric" else mode != missing

            raw["rows"] = [row for row in raw["rows"] if keep(row)]
            plan["jobs"] = [row["job"] for row in raw["rows"]]
            with self.subTest(missing=missing), self.assertRaises(DomainError):
                audit.recover_jobs(raw, plan, triple.LOCK, "fchem.h2.triple.v1")
        for job in (["other", 4, 3.32], ["tight", -1, 3.32], ["tight", 1, 5.1]):
            plan, raw = copy.deepcopy((self.plan, self.raw))
            plan["jobs"][-1] = raw["rows"][-1]["job"] = job
            with self.subTest(job=job), self.assertRaises(DomainError):
                audit.recover_jobs(raw, plan, triple.LOCK, "fchem.h2.triple.v1")

    def test_physical_controls_can_veto(self):
        for idx, frag, j, key in [
            (0, 2, 3, "recovery"),
            (-1, 2, 3, "repeat"),
            (3, 1, 3, "monomer"),
            (3, 1, 0, "symmetry"),
            (7, 2, None, "residual"),
        ]:
            data = copy.deepcopy(self.raw)
            f = data["rows"][idx]["hartree"][frag]
            if j is None:
                f["independent"] = 1e-6
            else:
                f["energies"][j] += 1e-7
            outcome = audit.evaluate(json.dumps(data).encode())
            self.assertFalse(outcome["controls"]["checks"][key])
            self.assertFalse(outcome["usable"])
            self.assertIsNone(outcome["comparison"])
            self.assertIsNone(outcome["classical_change_at_well_cm3_mol_A"])


if __name__ == "__main__":
    unittest.main()
