"""Exercise the dry scorer with public controls and deliberately synthetic in-memory TZ states."""

import hashlib
import itertools
import math
import subprocess
import sys
import unittest
from copy import deepcopy
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import exterior_angles
import exterior_gas
import exterior_precision as proposal
import exterior_precision_check as audit
import score
import tilt
from study import DomainError, read_json


def digest(blob):
    return hashlib.sha256(blob).hexdigest()


def grid(plan):
    old = score.load_diagnostic(exterior_gas.ARCHIVE)
    positions = old["radii_A"]
    values = {(p - 1, 4.55): old["D_K"][p - 1][positions.index(4.55)] for p in (2, 5, 8)}
    for i, row in enumerate(plan["predictions"]):
        values[i, 3.64] = row["well_K"]
        values[i, 7.70] = row["tail_K"]
    return values


def coordinates(plan, i, r, tight, pair):
    """Independent spherical construction of each set of ghost labels and coordinates."""
    a, b, phi, _ = plan["orientations"][i]
    bond = plan["bond_A"]
    out = []
    for index in [1, 0] if tight else [0, 1]:
        cos, twist, z = (a, 0, 0) if index == 0 else (b, phi, r)
        sin = math.sin(math.acos(cos))
        for length in (bond / 2, -bond / 2):
            xyz = [length * sin * math.cos(twist), length * sin * math.sin(twist), z + length * cos]
            out.append([pair[index], *(xyz[-1:] + xyz[:-1] if tight else xyz)])
    return out


def synthetic(plan):
    """An algebra fixture. No generated fragment represents an electronic calculation."""
    dz = score.load_diagnostic("H2.excitation-score.json")
    target = grid(plan)
    rows = []
    for mode, i, r in plan["jobs"]:
        tight = mode in ("dz_tight", "tight")
        large = mode in ("tz", "tight")
        original = dz["interaction_K"][i][dz["r_A"].index(r)]
        energies = [original[j] for j in (4, 6, 7, 8)]
        if large:
            energies[3] += target[i, r]
        ghost = [-1.1, -1.16, -1.16, -1.16]
        full = [2 * g + x / plan["hartree_K"] for g, x in zip(ghost, energies, strict=True)]
        states = []
        for labels, n, data in [
            (("H", "ghost-H"), 2, ghost),
            (("ghost-H", "H"), 2, ghost),
            (("H", "H"), 4, full),
        ]:
            states.append(
                {
                    "atoms_A": coordinates(plan, i, r, tight, labels),
                    "orbitals": 92 if large else 36,
                    "electrons": n,
                    "energies": list(data),
                    "residual": 1e-11,
                    "independent": 2e-11,
                    "calls": None if n == 2 else 10,
                    "reference": 0.95,
                }
            )
        rows.append({"job": [mode, i, r], "wall_s": 1.0, "peak_MiB": 500.0, "hartree": states})
    return {
        "schema": audit.LEDGER,
        "input_kind": "synthetic",
        "lock": audit.LOCK,
        "schedule_sha256": audit.schedule_digest(plan),
        "post_reveal": True,
        "admitted": False,
        "colour": "Estimated",
        "numerical_only": True,
        "writes_to_chemdb": False,
        "grants": [],
        "pyscf": plan["pyscf"],
        "workers": 1,
        "blas_threads": 5,
        "prior_charge_s": 20,
        "elapsed_s": 65.0,
        "rows": rows,
    }


def evaluate(raw):
    blob = tilt.encode(raw)
    return audit.evaluate(blob, digest(blob))


class Receipt(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plan = audit.protocol()
        cls.baseline = synthetic(cls.plan)

    def test_exposure_and_schedule(self):
        result = audit.preview()
        self.assertFalse(result["authorized"] or result["executed"] or result["admitted"])
        self.assertFalse(result["original_forecast_passed"])
        self.assertEqual(result["grants"], [])
        self.assertEqual(result["colour"], "Estimated")
        replay = result["historical_replay"]
        self.assertEqual([replay[k] for k in ("DZ_pairs", "TZ_pairs", "new_TZ_pairs")], [21, 3, 0])
        self.assertLess(replay["max_DZ_discrepancy_K"], 1e-9)
        self.assertLess(replay["max_pivot_discrepancy_K"], 1e-9)
        self.assertEqual(digest((HERE / "diagnostics" / proposal.ARCHIVE).read_bytes()), audit.LOCK)
        self.assertEqual(
            result["schedule_sha256"], "29f18294153fde21f1b60f76aeae64b691b5745711455f087a01ac410eafaff0"
        )
        expected = {(i, r) for i in range(9) for r in (3.64, 7.70)}
        pivots = {(i, 4.55) for i in (1, 4, 7)}
        jobs = result["plan"]["jobs"]
        self.assertEqual(len(jobs), 60)
        self.assertEqual(len({tuple(j) for j in jobs}), 60)
        for mode in ("dz", "tz", "dz_tight", "tight"):
            target = expected | pivots
            if mode in ("dz_tight", "tight"):
                target = {(i, r) for i, r in target if i in (1, 4, 7)}
            self.assertEqual({(i, r) for m, i, r in jobs if m == mode}, target)
        self.assertEqual(self.plan["max_s"] + self.plan["fixed_charge_s"], 1600)
        self.assertEqual(self.plan["fixed_charge_s"], 120)
        self.assertNotIn("pyscf", sys.modules)

    def test_whole_ledger_and_repeated_pivots(self):
        result = evaluate(self.baseline)
        self.assertEqual(result["input_kind"], "synthetic")
        self.assertEqual(result["charged_s"], 205)
        self.assertTrue(result["usable"] and result["passed"])
        self.assertFalse(
            result["admitted"] or result["writes_to_chemdb"] or result["original_forecast_passed"]
        )
        self.assertEqual(result["grants"], [])
        self.assertEqual(result["controls"]["noise_K"], 2e-5)
        self.assertEqual(len(result["controls"]["repeats"]), 9)
        self.assertEqual(len(result["sensitivity"]["pivot_changes"]), 3)
        self.assertEqual([r["r_A"] for r in result["radii"]], [3.64, 7.70])
        self.assertEqual([len(r["tests"]) for r in result["radii"]], [6, 5])
        for shell in result["radii"]:
            self.assertLess(shell["mae_K"], 1e-9)
            self.assertTrue(all(shell["tests"].values()))
            self.assertEqual(shell["count"], 9)
            self.assertEqual(sum(shell["directions"].values()), 9)
        self.assertNotIn("beats_linear", result["radii"][1]["tests"])

    def test_no_counterfeit_provenance(self):
        for key, bad in (
            ("input_kind", "validated"),
            ("grants", ["any"]),
            ("admitted", True),
            ("colour", "Verified"),
            ("schema", "fchem.h2.exterior.v1"),
            ("lock", "0" * 64),
            ("schedule_sha256", "a" * 64),
            ("schedule_sha256", None),
            ("schedule_sha256", "Å"),
            ("post_reveal", 1),
            ("writes_to_chemdb", True),
            ("pyscf", "unknown"),
            ("authorized", True),
        ):
            with self.subTest(key=key), self.assertRaises(DomainError):
                evaluate({**self.baseline, key: bad})
        blob = tilt.encode(self.baseline)
        with self.assertRaises(DomainError):
            audit.evaluate(blob, "f" * 64)
        for blob in (b'{"a":1,"a":2}', b'{"a":1e999}', b"null", b" " * (audit.READ_LIMIT + 1)):
            with self.assertRaises(DomainError):
                audit.evaluate(blob, digest(blob))

    def test_layout_missing_rows_and_fragment_corruption(self):
        for operation in (
            lambda rows: rows.pop(),
            lambda rows: rows.__setitem__(0, rows[1]),
            lambda rows: rows.reverse(),
            lambda rows: rows[0]["hartree"].pop(),
            lambda rows: rows[0]["hartree"][0].update(orbitals=92),
            lambda rows: rows[0]["hartree"][2].update(calls=True),
            lambda rows: rows[0]["hartree"][0]["atoms_A"][0].__setitem__(0, "ghost-H"),
            lambda rows: rows[0]["hartree"][0]["atoms_A"][0].__setitem__(2, False),
            lambda rows: rows[2]["hartree"][0].update(atoms_A=rows[0]["hartree"][0]["atoms_A"]),
            lambda rows: rows[3]["hartree"][2]["atoms_A"].reverse(),
            lambda rows: rows[4]["hartree"][0]["atoms_A"][0].__setitem__(1, 0.2),
            lambda rows: rows[12]["job"].__setitem__(1, False),
        ):
            raw = deepcopy(self.baseline)
            operation(raw["rows"])
            with self.subTest(line=operation.__code__.co_firstlineno), self.assertRaises(DomainError):
                evaluate(raw)

    def test_charged_budget_boundaries(self):
        for change in (
            {"prior_charge_s": -1},
            {"prior_charge_s": True},
            {"prior_charge_s": 1415},
            {"elapsed_s": 59.99},
            {"elapsed_s": 1460},
            {"workers": 2},
            {"blas_threads": 6},
        ):
            with self.subTest(change=change), self.assertRaises(DomainError):
                evaluate({**self.baseline, **change})
        for change in ({"peak_MiB": 13000}, {"peak_MiB": 499}, {"wall_s": -1}):
            raw = deepcopy(self.baseline)
            raw["rows"][-1].update(change)
            with self.subTest(change=change), self.assertRaises(DomainError):
                evaluate(raw)
        # Charge the same 1599 s with a feasible last start at 1379 s.
        near = deepcopy(self.baseline)
        near["rows"][0]["wall_s"] = 1301
        near["rows"][-1]["wall_s"] = 100
        near["elapsed_s"] = 1459
        self.assertEqual(evaluate(near)["charged_s"], 1599)

    def test_startup_and_last_dispatch_are_strict_and_include_prior_charges(self):
        for prior in (1300, 1414):
            with self.subTest(prior=prior), self.assertRaisesRegex(DomainError, "dispatch"):
                evaluate({**self.baseline, "prior_charge_s": prior})
        self.assertEqual(evaluate({**self.baseline, "prior_charge_s": 1299})["charged_s"], 1484)
        # 20 s prior + 1302 s first job + 58 s in jobs 2–59 exhausts the dispatch window.
        # Even if only overhead could have caused a late start, the ledger must establish safety.
        for first, elapsed in ((1302, 1361), (1303, 1362), (1, 1361)):
            raw = deepcopy(self.baseline)
            raw["elapsed_s"] = elapsed
            raw["rows"][0]["wall_s"] = first
            with self.subTest(first=first), self.assertRaisesRegex(DomainError, "dispatch"):
                evaluate(raw)
        raw = deepcopy(self.baseline)
        raw["elapsed_s"] = math.nextafter(1361.0, 0.0)
        self.assertTrue(evaluate(raw)["usable"])

    def test_tiny_overlapping_time_does_not_disappear_in_rounding(self):
        raw = deepcopy(self.baseline)
        raw["elapsed_s"] = 60
        raw["rows"][-1]["wall_s"] = math.nextafter(1.0, 2.0)
        with self.assertRaisesRegex(DomainError, "dispatch"):
            evaluate(raw)

    def test_roundoff_cannot_invent_overlapping_jobs_either(self):
        raw = deepcopy(self.baseline)
        # Exact sum = 960 + 21 ulps. Summing left to right rounds each of the last
        # 28 increments up from 3/4 ulp, inventing 7 ulps of extra work.
        for i, row in enumerate(raw["rows"]):
            row["wall_s"] = 16.0 if i < 32 else 16.0 + 3 * 2**-45
        raw["elapsed_s"] = 960.0 + 22 * 2**-43
        self.assertTrue(evaluate(raw)["usable"])

    def test_only_the_independent_residual_gets_the_allowance(self):
        for mode, profile in (("dz", "main"), ("tight", "tight")):
            tol = self.plan["tolerances"][profile][-1]
            for field, value, accepted in (
                ("residual", tol, True),
                ("residual", math.nextafter(tol, math.inf), False),
                ("residual", 1.02 * tol, False),
                ("independent", 1.02 * tol, True),
                ("independent", 1.06 * tol, False),
            ):
                with self.subTest(mode=mode, field=field, value=value):
                    raw = deepcopy(self.baseline)
                    row = next(r for r in raw["rows"] if r["job"][0] == mode)
                    row["hartree"][0][field] = value
                    result = evaluate(raw)
                    self.assertEqual(result["controls"]["checks"]["residual"], accepted)
                    self.assertEqual(result["usable"], accepted)
                    if not accepted:
                        self.assertIsNone(result["passed"])
                        self.assertEqual(result["radii"], [])
                        self.assertIsNone(result["sensitivity"])

    def test_every_control_withholds_both_groups(self):
        for name, index, slot, field in (
            ("residual", 2, 0, None),
            ("monomer", 1, 0, 3),
            ("symmetry", 1, 1, 0),
            ("recovery", 0, 2, 0),
            ("repeat", 3, 2, 3),
        ):
            raw = deepcopy(self.baseline)
            fragment = raw["rows"][index]["hartree"][slot]
            if field is None:
                fragment["independent"] = 2e-9
            else:
                fragment["energies"][field] += 0.003 / self.plan["hartree_K"]
            result = evaluate(raw)
            with self.subTest(name=name):
                self.assertFalse(result["controls"]["checks"][name])
                self.assertFalse(result["usable"])
                self.assertEqual(result["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
                self.assertIn(name, result["cause"])
                self.assertIsNone(result["passed"])
                self.assertIsNone(result["sensitivity"])
                self.assertEqual(result["radii"], [])

    def test_repeat_can_raise_noise_without_erasing_observations(self):
        raw = deepcopy(self.baseline)
        raw["rows"][3]["hartree"][2]["energies"][3] += 3e-5 / self.plan["hartree_K"]
        result = evaluate(raw)
        self.assertTrue(result["usable"])
        self.assertAlmostEqual(result["controls"]["noise_K"], 6e-5, delta=1e-9)
        tail = result["radii"][1]
        self.assertEqual(tail["directions"]["unresolved"], 2)
        self.assertTrue(all(tail["rows"][i]["D_K"] != 0 for i in (6, 7)))
        self.assertTrue(result["passed"])

    def test_signed_mean_needs_resolution_and_strict_linear_improvement(self):
        values = grid(self.plan)
        zero = {k: 0.0 for k in values}
        miss = audit.compare(zero, 7.70, 2e-5, self.plan)
        self.assertFalse(miss["passed"] or miss["tests"]["negative"] or miss["tests"]["improvement"])
        self.assertEqual(miss["directions"]["unresolved"], 9)
        tie = deepcopy(self.plan)
        for row in tie["predictions"]:
            row["linear_well_K"] = row["well_K"]
        study = audit.compare(values, 3.64, 2e-5, tie)
        self.assertEqual([k for k, ok in study["tests"].items() if not ok], ["beats_linear"])
        self.assertFalse(study["passed"])
        with self.assertRaises(DomainError):
            audit.compare(values, 4.55, 2e-5, self.plan)

    def test_mean_and_point_criteria_are_different(self):
        values = grid(self.plan)
        r = 7.70
        concentrated = dict(values)
        concentrated[7, r] -= 102 / r**6
        diffuse = {k: x - 31 / r**6 for k, x in values.items()}
        for field, failed in ((concentrated, "maximum"), (diffuse, "mean")):
            result = audit.compare(field, r, 2e-5, self.plan)
            self.assertEqual([k for k, ok in result["tests"].items() if not ok], [failed])
            self.assertFalse(result["passed"])

    def test_new_failure_cannot_hide_in_the_average_or_reinterpret_the_miss(self):
        raw = deepcopy(self.baseline)
        for row in raw["rows"]:
            mode, _, radius = row["job"]
            if mode in ("tz", "tight") and radius == 7.7:
                row["hartree"][2]["energies"][3] -= 31 / radius**6 / self.plan["hartree_K"]
        result = evaluate(raw)
        self.assertTrue(result["usable"])
        self.assertFalse(result["passed"])
        well, tail = result["radii"]
        self.assertTrue(well["passed"])
        self.assertFalse(tail["passed"])
        self.assertAlmostEqual(tail["scaled_mean_error_K_A6"], 31, delta=0.0001)
        self.assertEqual([key for key, passed in tail["tests"].items() if not passed], ["mean"])
        self.assertFalse(result["sensitivity"]["original_forecast_passed"])

    def test_shifted_shared_pivots_against_every_joint_corner(self):
        old = score.load_diagnostic(exterior_gas.ARCHIVE)
        data = np.asarray(old["D_K"])
        angles = np.asarray(score.load_diagnostic(exterior_angles.ARCHIVE)["weights"])
        weights = angles.T
        self.assertEqual(angles.shape, (16, 9))
        corners = np.array(list(itertools.product((-1, 1), repeat=12)))
        x = data[:, old["radii_A"].index(3.32)] + corners[:, 3:] * 0.001
        d = x - np.repeat(x[:, [1, 4, 7]], 3, axis=1)
        y = data[:, old["radii_A"].index(6.70)]
        for movement, noise in (((0, 0, 0), 2e-5), ((0.0013, -0.0003, -0.00001), 6e-5)):
            values = grid(self.plan)
            for i, change in zip((1, 4, 7), movement, strict=True):
                values[i, 4.55] += change
            result = audit.sensitivity(values, noise, self.plan)
            v = np.array([values[i, 4.55] for i in (1, 4, 7)])
            p = np.repeat(v + corners[:, :3] * noise, 3, axis=1)
            errors = (p * 4.55**6 + d * 3.32**6 - y * 6.70**6) @ weights
            extra = 2e-5 * 6.70**6
            a, b, c = result["conditional_low_center_high_K_A6"]
            self.assertAlmostEqual(a, errors[:, 0].min() - extra, delta=1e-10)
            self.assertAlmostEqual(c, errors[:, 0].max() + extra, delta=1e-10)
            self.assertAlmostEqual(b, errors[:, 0].mean(), delta=1e-10)
            lo, hi = result["conditional_angular_range_K_A6"]
            self.assertAlmostEqual(lo, errors[:, 1:].min() - extra, delta=1e-10)
            self.assertAlmostEqual(hi, errors[:, 1:].max() + extra, delta=1e-10)
            self.assertFalse(result["original_forecast_passed"])
            self.assertAlmostEqual(result["original_scaled_mean_error_K_A6"], -38.13096577, places=7)
            self.assertEqual(
                [m["center_within_old_scale"] for m in result["pivot_changes"]],
                [abs(x) <= 0.001 for x in movement],
            )

    def test_command_rejects_solver_and_old_ledger(self):
        old = HERE / "diagnostics" / "H2.exterior.json"
        for args in (
            ["--output", "unused"],
            ["--ledger"],
            ["--ledger", str(old), "--sha256", digest(old.read_bytes())],
        ):
            result = subprocess.run(
                [sys.executable, "-IB", "-Werror", HERE / "exterior_precision_check.py", *args],
                capture_output=True,
                check=False,
                timeout=40,
            )
            self.assertEqual(result.returncode, 2)
            self.assertEqual(result.stdout, b"")
            self.assertEqual(read_json(result.stderr)["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")


if __name__ == "__main__":
    unittest.main()
