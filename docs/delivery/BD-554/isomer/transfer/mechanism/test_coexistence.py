"""Synthetic derivative and dual checks. With both paths, recheck all published alternatives."""

import argparse
import sys
import unittest
from itertools import combinations
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import coexistence as co

WORK = SUPPLEMENT = None


def extensive(key, amounts, temp, solids, anchors, heat=False):
    """Independent extensive scalar formulation, one column per term. Cp = fusion / Tm."""
    n = sum(amounts)
    x = dict(zip(key, amounts / n, strict=True))
    terms = np.zeros(21, dtype=complex)
    for k, z in x.items():
        p = solids[k]
        cp = p.pure.fusion_J_mol / p.pure.tm_K / 1000
        if heat:
            value = cp * temp
        else:
            value = temp * (cp * np.log(p.pure.tm_K / temp) + co.R * np.log(z))
        for u, h in p.steps:
            if temp.real < u:
                value += h / 1000 * (1 if heat else 1 - temp / u)
        terms[0] += z * value
    for i, (a, b) in enumerate(combinations("ALNT", 2)):
        if a not in x or b not in x:
            continue
        tb, even, odd = anchors[a + b]
        area, diff = x[a] * x[b], x[a] - x[b]
        if not heat:
            terms[0] += co.R * temp * area * (even + odd * diff)
        terms[1 + i] = area * (1 if heat else 1 - temp / tb)
        terms[7 + i] = terms[1 + i] * diff
    for i, face in enumerate(combinations("ALNT", 3)):
        if set(face) <= set(key):
            factor = np.prod([x[k] for k in face])
            terms[13 + i] = 0 if heat else factor * temp / 350
            terms[17 + i] = factor * (1 if heat else 1 - temp / 350)
    return n * terms


def derivative_check(key, x, t, solids, anchors):
    x = np.array(x)
    h = 1e-22
    mu, heat = co.fields(key, x, t, solids, anchors)
    for flag, expected in [(False, mu), (True, heat)]:
        got = [
            extensive(key, x + 1j * h * unit, t, solids, anchors, flag).imag / h for unit in np.eye(len(x))
        ]
        np.testing.assert_allclose(got, expected, atol=1e-10, rtol=0)
    g = extensive(key, x, t + 1j * h, solids, anchors)
    np.testing.assert_allclose(g.real - t * g.imag / h, x @ heat, atol=1e-10, rtol=0)


class Synthetic(unittest.TestCase):
    def test_extensive_derivatives(self):
        solids = {k: co.phase.Phase(co.phase.Solid(145.0, 400.0, 32000.0, 80.0)) for k in "ALNT"}
        anchors = {k: (370.0, 2.0, -1.0) for k in co.PAIRS}
        for key in (*co.PAIRS, *co.TRIPLES, "ALNT"):
            amounts = np.arange(1.0, len(key) + 1)
            derivative_check(key, amounts / sum(amounts), 345.0, solids, anchors)

    def test_grids(self):
        for n, count in [(3, 63), (4, 198)]:
            grid = co.competitors(n)
            self.assertEqual(len(set(grid)), count)
            for y in grid:
                self.assertAlmostEqual(sum(y), 1)
                self.assertIn(sum(v > 0 for v in y), (2, 3))

    def test_exact_dual(self):
        # x+y = 5 and x <= 2 imply y >= 3. Neither constraint bounds -y below.
        e, d = np.array([[1, 1]]), np.array([5])
        a, b = np.array([[1, 0]]), np.array([2])
        self.assertEqual(co.exact_lower(e, d, a, b, np.array([0, 1]), [0]), 3)
        for cost, rows in [([0, -1], [0]), ([0, 1], []), ([0, 1], [0, 0])]:
            with self.assertRaises(co.endpoint.audit.DomainError):
                co.exact_lower(e, d, a, b, np.array(cost), rows)

    def test_incompatible_signs_have_no_heat_radius(self):
        eq = np.zeros((1, 21))
        eq[0, 1] = 1
        signs = np.zeros((2, 21))
        signs[:, 0] = -3
        signs[:, 2] = [1, -1]
        result = co.screen(eq, np.zeros((2, 21)), signs)
        self.assertAlmostEqual(result["minimum_relaxation_kJ_mol"], 3)
        self.assertIsNone(result["minimum_heat_radii"])

    def test_refuse_invalid_order_and_empty_component(self):
        for key, x in [("TA", [0.4, 0.6]), ("NA", [0.4, 0.6]), ("AN", [0.4, 0.5]), ("A", [1.0])]:
            with self.assertRaises(co.endpoint.audit.DomainError):
                co.fields(key, x, 350, {}, {})
        with self.assertRaises(co.endpoint.audit.DomainError):
            co.system({}, {}, {"ANT": {"x": [0, 0.4, 0.6], "C": 60}})


class External(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = co.run(WORK, SUPPLEMENT)
        cls.trials = cls.data["trials"]

    def test_historical_objectives(self):
        self.assertEqual(len(self.trials), 12)
        # Original inverse audit, rounded for regression. No raw observations.
        expected = [
            4.008371265,
            2.718266094,
            2.812734390,
            1.721306993,
            6.333526457,
            4.366541681,
            5.162827915,
            3.288043023,
            4.346715924,
            2.060507838,
            2.971821420,
            1.035479820,
        ]
        for tag, radius in zip(sorted(self.trials), expected, strict=True):
            ref = self.trials[tag]["baseline"]
            self.assertEqual((ref["supports"], ref["partial_heats"], ref["rank_with_heats"]), (387, 25, 15))
            self.assertAlmostEqual(ref["joint"]["minimum_heat_radii"], radius, places=7)

    def test_recovered_scenarios(self):
        self.assertFalse(self.data["admitted"] or self.data["grants"] or self.data["independent_custody"])
        self.assertTrue(self.data["exposed"])
        minima = {False: [], True: []}
        for case in self.trials.values():
            self.assertEqual(len(case), 5)
            for name, row in case.items():
                if name == "baseline":
                    continue
                self.assertEqual((row["supports"], row["partial_heats"]), (450, 28))
                self.assertEqual(
                    (row["rank_mu"], row["rank_with_heats"], row["free_heat_directions"]), (16, 18, 2)
                )
                self.assertAlmostEqual(row["support_only"]["minimum_heat_radii"], 0.0)
                radius = row["joint"]["minimum_heat_radii"]
                self.assertGreater(radius, 1)
                self.assertLessEqual(row["signs_only"]["lower_millionths"] / 1e6, radius + 1e-8)
                self.assertAlmostEqual(radius, row["signs_only"]["minimum_heat_radii"], places=7)
                self.assertIn("ANT/heat_high", row["signs_only"]["certificate_rows"])
                direct = [v["floor_mJ_g"] for v in row["ANT_lower"].values()]
                self.assertEqual(len(direct), 2)
                minima["minus" in name].append(max(direct))
        self.assertEqual(
            {k: (len(v), min(v)) for k, v in minima.items()}, {False: (24, 284998), True: (24, 283394)}
        )

    def test_complex_step_all_coordinates(self):
        solids, choices, higher, readings = co.sources(WORK, SUPPLEMENT)
        for pairs in choices.values():
            anchors = {
                k: (d["C"] + 273.15, *co.excess.interaction(k, solids, d["C"] + 273.15, d["x"]))
                for k, d in pairs.items()
            }
            for key, d in (pairs | higher).items():
                derivative_check(key, d["x"], d["C"] + 273.15, solids, anchors)
            for d in readings.values():
                derivative_check("ALT", d["x"], d["C"] + 273.15, solids, anchors)
            d = higher["LNT"]
            derivative_check("LNT", d["x"], d["C"] - 0.04 + 273.15, solids, anchors)


def load_tests(loader, _standard, _pattern):
    suite = loader.loadTestsFromTestCase(Synthetic)
    if WORK:
        suite.addTests(loader.loadTestsFromTestCase(External))
    return suite


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--work", type=Path)
    cli.add_argument("--supplement", type=Path)
    args, rest = cli.parse_known_args()
    WORK, SUPPLEMENT = args.work, args.supplement
    if bool(WORK) != bool(SUPPLEMENT):
        cli.error("pass both paths for an external replay")
    unittest.main(argv=[sys.argv[0], *rest])
