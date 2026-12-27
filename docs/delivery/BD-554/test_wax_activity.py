"""Public adverse-input tests and optional external wax replays. No sample data are bundled."""

import argparse
import copy
import sys
import unittest
from fractions import Fraction as F
from itertools import combinations, pairwise, product
from math import log
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import wax_activity as w

ARCHIVE, EOS = False, False


def independent_cover(test, labels, data, result):
    """Construct an equally large antichain using alternating reachability, then check every pair."""
    matching = {}
    for chain in result["chains"]:
        for a, b in pairwise(chain):
            test.assertNotIn(b, matching)
            matching[b] = a

    def incompatible(a, b):
        return data[a][0][1] < data[b][0][0] and data[a][1][0] >= data[b][1][1]

    for b, a in matching.items():
        test.assertTrue(incompatible(a, b))
    left = set(labels) - set(matching.values())
    right = set()
    while True:
        more = {b for a in left for b in labels if incompatible(a, b)} - right
        if not more:
            break
        test.assertLessEqual(more, matching.keys())
        right.update(more)
        left.update(matching[k] for k in more)
    antichain = left - right
    for a, b in combinations(antichain, 2):
        test.assertFalse(incompatible(a, b) or incompatible(b, a))
    test.assertEqual(len(antichain), result["hit_ceiling"])
    test.assertEqual(len(matching), result["miss_floor"])


def arguments():
    return {
        "pressure_Pa": w.P,
        "T_K": w.T,
        "warm": {
            "pair": ["C36", "1MN"],
            "pressure_Pa": w.P,
            "temperature_K": [314, 315],
            "last_solid": "C36",
            "x_first": [0.015, 0.02],
        },
        "cold": {
            "pair": ["C36", "CS2"],
            "pressure_Pa": w.P,
            "temperature_K": [300, 301],
            "x_first": [0.07, 0.08],
        },
    }


def ideal(name, x):
    def gibbs(y):
        return w.R * w.T * (w.xlog(y) + w.xlog(1 - y))

    return {
        "mu_J_mol": w.R * w.T * log(x),
        "finite_difference": [w.partial(gibbs, x, h) for h in w.STEPS],
        "stable_screen": True,
    }, w.mixing_samples(gibbs, x)


class Synthetic(unittest.TestCase):
    def test_upward_roots_and_refusals(self):
        def cubic(x):
            return (x - 0.003) * (x - 1.9) * (x - 5.0)

        for grid in (32, 128, 256):
            self.assertEqual(w.roots(cubic, 10, grid), [0.003, 5.0])
        for fn in (lambda x: -1, lambda x: x, lambda x: float("nan"), lambda x: x - 11):
            with self.assertRaises(w.DomainError):
                w.roots(fn, 10, 128)
        for grid in (0, 31, True, 128.0, 513):
            with self.assertRaises(w.DomainError):
                w.roots(cubic, 10, grid)

    def test_regular_solution_derivative(self):
        for x, k in product((0.001, 0.07, 0.33, 0.5, 0.96), (-4, 0, 1.8)):

            def gibbs(y, interaction=k):
                return w.xlog(y) + w.xlog(1 - y) + interaction * y * (1 - y)

            for step in w.STEPS:
                self.assertAlmostEqual(w.partial(gibbs, x, step), log(x) + k * (1 - x) ** 2, places=7)
        self.assertEqual(w.xlog(0), 0)

    def test_ideal_against_supporting_lines(self):
        result = w.contrast(arguments(), ideal)
        self.assertEqual(result["ordering"], "excluded")
        self.assertAlmostEqual(result["delta_excess_J_mol"], 0)
        self.assertAlmostEqual(result["delta_mu_J_mol"], w.R * w.T * log(2 / 7))
        self.assertLess(result["discrepancy_J_mol"], 0.001)

    def test_disagreement_and_stability_have_no_sign_grant(self):
        for failure in ("derivative", "stability", "offset"):

            def bad(name, x, cause=failure):
                data, samples = ideal(name, x)
                if name == "CS2":
                    if cause == "derivative":
                        data["finite_difference"][0] += 10
                    elif cause == "stability":
                        data["stable_screen"] = False
                    else:
                        for row in samples["samples"]:
                            row["mixing_G_J_mol"] = [z - 10 for z in row["mixing_G_J_mol"]]
                return data, samples

            result = w.contrast(arguments(), bad)
            self.assertEqual(result["ordering"], "unresolved")
            self.assertEqual(result["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            self.assertTrue(result["fix"])
            self.assertFalse(result["admitted"] or result["grants"])

    def test_solver_uses_only_its_fixed_bath_and_probe(self):
        for change in ("temperature", "pressure", "orientation", "composition"):
            args = arguments()
            if change == "temperature":
                args["T_K"] += 0.25
            elif change == "pressure":
                for state in (args, args["cold"], args["warm"]):
                    state["pressure_Pa"] += 1
            elif change == "orientation":
                args["warm"]["pair"][1], args["cold"]["pair"][1] = "CS2", "1MN"

            def shifted(name, x):
                data, samples = ideal(name, x)
                if change == "composition" and name == "1MN":
                    samples = ideal(name, x * 1.000001)[1]
                return data, samples

            with self.subTest(change=change), self.assertRaises(w.DomainError):
                w.contrast(args, shifted)

    def test_common_errors_cannot_cancel_before_each_liquid_is_checked(self):
        for change in ("difference", "fugacity", "analytic", "samples"):

            def shifted(name, x):
                data, samples = ideal(name, x)
                if change == "difference":
                    data["finite_difference"][-1] += 10
                elif change == "fugacity":
                    data.update(feos={}, feos_mu_J_mol=data["mu_J_mol"] + 10, pure_wax_reference_J_mol=-10)
                elif change == "analytic":
                    data["mu_J_mol"] += 10
                    data["finite_difference"] = [v + 10 for v in data["finite_difference"]]
                else:
                    for row in samples["samples"]:
                        row["mixing_G_J_mol"] = [v - 10 for v in row["mixing_G_J_mol"]]
                return data, samples

            with self.subTest(change=change):
                result = w.contrast(arguments(), shifted)
                self.assertEqual(result["ordering"], "unresolved")
                self.assertEqual(result["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
                self.assertFalse(result["admitted"] or result["grants"])

    def test_incomplete_or_nonfinite_cross_checks_refuse(self):
        for change in ("missing", "nonfinite", "one_engine"):

            def incomplete(name, x):
                data, samples = ideal(name, x)
                if change == "missing":
                    data["finite_difference"] = []
                elif change == "nonfinite":
                    data["finite_difference"][-1] = float("nan")
                elif name == "CS2":
                    data.update(feos={}, feos_mu_J_mol=data["mu_J_mol"], pure_wax_reference_J_mol=-10)
                return data, samples

            with self.subTest(change=change), self.assertRaises(w.DomainError):
                w.contrast(arguments(), incomplete)

    def test_common_state_is_required(self):
        for key, value in (("last_solid", "1MN"), ("pressure_Pa", 1e5), ("temperature_K", [309, 320])):
            args = arguments()
            args["warm"][key] = value
            with self.assertRaises(w.DomainError):
                w.contrast(args, ideal)

    def test_exact_cs2_mapping(self):
        p = {
            "subgroups": {"CS2": ["28", 1.1, 1.1], "CH3": ["1", 1, 1], "CH2": ["1", 0.7, 0.8]},
            "interaction_K": {"1": {"28": 9}, "28": {"1": 4}},
        }
        self.assertEqual(w.group_pair("CS2", p)[0].a, [[0, 9], [4, 0]])
        for corrupt in ("wrong", "missing", "added", "zero"):
            q = copy.deepcopy(p)
            if corrupt == "wrong":
                q["subgroups"]["CS2"][0] = "58"
            elif corrupt == "missing":
                q["interaction_K"]["28"] = {}
            elif corrupt == "added":
                q["subgroups"]["OTHER"] = ["28", 1, 1]
            else:
                q["subgroups"]["CS2"][2] = 0
            with self.assertRaises(w.DomainError):
                w.group_pair("CS2", q)
        with self.assertRaises(w.DomainError):
            w.group_pair("disulfide", p)

    def test_input_pin_and_duplicate(self):
        for raw in ('{"key": 1, "key": 2}', '{"test": 2}', "[]", "[NaN]", "{", b"\xff", "[" * 4097):
            with self.assertRaises(w.DomainError):
                w.load_coefficients(raw)

    def test_strict_order_and_relaxed_time(self):
        rows = [(str(i), "s", (i, i + 1), (10 - i, 10 - i)) for i in range(7)]
        outcome = w.order(rows)
        self.assertEqual(outcome["hit_ceiling"], 2)
        independent_cover(self, set("0123456"), {r[0]: r[2:] for r in rows}, outcome)
        self.assertEqual(
            w.order([("a", "X", (0, 1), (2, 3)), ("b", "X", (2, 3), (1, 2))])["hit_ceiling"], 1
        )
        for bad in ([], rows + rows, [("x", "s", (2, 1), (0, 1))]):
            with self.assertRaises(w.DomainError):
                w.order(bad)

    def test_single_group_reduces_to_ideal(self):
        pure = (F(2), F(4), [F(4)])
        model = ([pure, pure], [[0]])
        self.assertEqual(w.curvature(model), 4)
        for x in map(F, ("0.001", "0.3", "0.9")):
            a, b = (w.shape_activity(model, x, upper) for upper in (False, True))
            self.assertLessEqual(a, b)
            self.assertAlmostEqual(float(a), log(x))
        with self.assertRaises(w.DomainError):
            w.shape_activity(([pure, pure], [[1]]), F(1, 2), False)


class Source(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.doc = w.wax.document()
        cls.data = w.run(False, True)

    def test_locked_witness_and_input_damage(self):
        req = self.data["requirement"]
        self.assertEqual(req["probe_x"], {"1MN": 0.0019530146606418226, "CS2": 0.018357721102606504})
        self.assertAlmostEqual(req["excess_mu_warm_minus_cold_J_mol_strict_lower"], 5779.962972528823)
        for damage in ("phase", "name"):
            doc = copy.deepcopy(self.doc)
            if damage == "name":
                doc["Compound"][12]["sStandardInChIKey"] = doc["Compound"][11]["sStandardInChIKey"]
            else:
                group = next(g for g in doc["PureOrMixtureData"] if g["nPureOrMixtureDataNumber"] == 13)
                next(p for p in group["PhaseID"] if p["ePhase"] == "Crystal")["RegNum"]["nOrgNum"] = 10
            with self.assertRaises(w.DomainError):
                w.probes(doc)

    def test_original_group_result(self):
        self.assertFalse(self.data["admitted"] or self.data["grants"] or self.data["measured_phase"])
        arm = self.data["models"]["unifac"]
        self.assertEqual(arm["ordering"], "consistent")
        self.assertAlmostEqual(arm["delta_mu_J_mol"], 5744.466006, places=3)
        self.assertLess(arm["discrepancy_J_mol"], 0.001)

    def test_count_and_unavailable(self):
        p = self.data["panel"]
        self.assertEqual(p["unscored"], ["14/1"])
        for label, floor in (("nominal", 17), ("stress", 15), ("stress_3K", 1)):
            self.assertEqual(p[label]["all"]["miss_floor"], floor)
            self.assertEqual(p[label]["all"]["n"] + len(p["unscored"]), p["rows"])
            self.assertEqual(p[label]["pair"]["hit_ceiling"], 15)
        direct = p["single_group"]
        self.assertEqual(direct["stress"]["miss_floor"], 8)
        self.assertAlmostEqual(direct["extra_half_width_K_lower"], 3.3)
        self.assertGreater(direct["log_gap_5pct_lower"], 0.1049)
        self.assertLess(direct["relative_x_reversal"][1], 0.1)

    def test_pair_crossing_from_molar_gibbs(self):
        # Differentiate the size and surface entropy directly at fixed moles of solvent.
        def value(name, group, rank, relative):
            params = w.parameters_for(name)["subgroups"]
            weights = sorted(
                z for (_, _, z), g, _ in w.wax.rows(self.doc) if g["nPureOrMixtureDataNumber"] == group
            )
            z = weights[rank - 1]
            ratio = z / (1 - z) * w.wax.composition(w.MASS[name])[0] / w.wax.composition("C36H74")[0]
            x = ratio / (1 + ratio) * (1 + relative)
            r, q = [
                [sum(n * params[k][j] for k, n in w.COUNTS[key].items()) for key in ("C36", name)]
                for j in (1, 2)
            ]

            def extensive(n):
                moles = (n, 1 - x)
                v = sum(a * b for a, b in zip(moles, r, strict=True))
                s = sum(a * b for a, b in zip(moles, q, strict=True))
                return sum(
                    a * (log(a * b / v) + 5 * c * log((a * c / s) / (a * b / v)))
                    for a, b, c in zip(moles, r, q, strict=True)
                )

            h = x * 0.0001
            return (
                extensive(x - 2 * h) - 8 * extensive(x - h) + 8 * extensive(x + h) - extensive(x + 2 * h)
            ) / (12 * h)

        d = self.data["panel"]["single_group"]

        def gap(e):
            return value("decalin", 11, 6, -e) - value("hep", 12, 7, e)

        self.assertAlmostEqual(gap(0.05), d["log_gap_5pct_lower"], places=8)
        lo, hi = d["relative_x_reversal"]
        self.assertGreater(gap(lo), 0)
        self.assertLess(gap(hi), 0)

    def test_independent_interiors_and_antichain(self):
        inputs = {}
        for name in sorted(w.COUNTS.keys() - {"C36"}):
            params = w.parameters_for(name)
            group, _ = w.group_pair(name, params)
            pure = w.activity._group_totals([w.COUNTS["C36"], w.COUNTS[name]], params["subgroups"])
            inputs[name] = group, (pure, [list(map(F, row)) for row in group.a])
        observed, ranks = {}, {}
        for (wax, solvent, weight), g, point in sorted(w.wax.rows(self.doc), key=lambda z: z[0]):
            if wax != 14 or solvent == 15:
                continue
            key = g["nPureOrMixtureDataNumber"]
            ranks[key] = ranks.get(key, 0) + 1
            name = w.KEYS[solvent][0]
            group, model = inputs[name]
            mw, ms = (w.wax.composition(w.MASS[k])[0] for k in ("C36", name))
            x = F(str((weight / mw) / (weight / mw + (1 - weight) / ms)))
            ts = tuple(map(F, w.wax.physics.band(g, point)))
            xs = (x * F(19, 20), x * F(21, 20))
            lower, upper = w.box(model, ts, xs)
            observed[f"{key}/{ranks[key]}"] = (ts, (lower, upper))
            for t, z in product((*ts, sum(ts) / 2), (*xs, x)):
                y = float(z)
                v = group.log_gamma([y, 1 - y], float(t))[0] + log(y)
                self.assertLessEqual(lower, v + 1e-11)
                self.assertGreaterEqual(upper, v - 1e-11)
                if model[1] == [[0]]:
                    self.assertAlmostEqual(float(w.shape_activity(model, z, False)), v, places=10)
        self.assertEqual(len(observed), 46)
        independent_cover(self, set(observed), observed, self.data["panel"]["stress"]["all"])


class Equations(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = w.run(True)

    def test_two_engines_and_pressure(self):
        self.assertEqual(len(self.data["models"]), 9)
        for name, arm in self.data["models"].items():
            if name == "unifac":
                continue
            self.assertLess(arm["discrepancy_J_mol"], 0.01)
            for data in arm["liquids"].values():
                self.assertLess(data["pressure_error_Pa"], 0.001)
                self.assertLess(data["feos"]["pressure_error_Pa"], 0.01)
                self.assertLess(abs(data["mu_J_mol"] - data["feos_mu_J_mol"]), 0.01)
                self.assertGreater(data["density_mol_m3"], 1000)

    def test_all_primary_and_stress_signs(self):
        arms = self.data["models"]
        self.assertAlmostEqual(arms["C36/1MN/cold=0/warm=0"]["delta_mu_J_mol"], -4088.94543, places=2)
        for name, arm in arms.items():
            if "cold=0.01" in name:
                self.assertEqual(arm["cause"], "unresolved liquid stability")
                self.assertEqual(arm["ordering"], "unresolved")
                cold = arm["liquids"]["CS2"]
                self.assertLess(cold["minimum_tangent_gap_J_mol"], -25)
                self.assertLess(cold["feos"]["factor"], 0)
                self.assertLess(cold["min_hessian_eigenvalue"], 0)
            elif name in ("unifac", "C36/1MN/cold=-0.01/warm=0.01"):
                self.assertEqual(arm["ordering"], "consistent")
            else:
                self.assertEqual(arm["ordering"], "excluded")
        self.assertFalse(self.data["admitted"] or self.data["grants"])


def load_tests(loader, _standard, _pattern):
    tests = loader.loadTestsFromTestCase(Synthetic)
    if ARCHIVE:
        tests.addTests(loader.loadTestsFromTestCase(Source))
    if EOS:
        tests.addTests(loader.loadTestsFromTestCase(Equations))
    return tests


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--archive", action="store_true")
    cli.add_argument("--eos", action="store_true")
    args, rest = cli.parse_known_args()
    ARCHIVE, EOS = args.archive or args.eos, args.eos
    unittest.main(argv=[sys.argv[0], *rest])
