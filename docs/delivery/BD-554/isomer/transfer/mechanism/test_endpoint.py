"""Synthetic checks, plus the external appendix replay when both directories are supplied."""

import argparse
import sys
import unittest
from fractions import Fraction
from itertools import permutations, product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import endpoint as ep

WORK = SUPPLEMENT = None


def feasible_total(row):
    """Independent oracle. In 100 g, each w_i lies in intersecting display and total-scaled boxes."""
    molar = [
        Fraction(12011 * n + 1008 * (2 * n - 2) + 4 * 15999, 1000)
        for n in ({"A": 6, "T": 10, "N": 9, "L": 5}[k] for k in row.order)
    ]
    lower, upper = [], []
    first, last = 100 / max(molar), 100 / min(molar)
    for w, x, m in zip(row.mass, row.mole, molar, strict=True):
        a, b = ep.bounds(w)
        c, d = (v * m / 100 for v in ep.bounds(x))
        first = max(first, a / d)
        if c:
            last = min(last, b / c)
        lower.append(((a, 0), (0, c)))
        upper.append(((b, 0), (0, d)))
    # sum max(lower terms) <= 100 <= sum min(upper terms) for some common total.
    for boxes in (lower, upper):
        for chosen in product(*boxes):
            remaining = 100 - sum(pair[0] for pair in chosen)
            slope = sum(pair[1] for pair in chosen)
            if not slope:
                if (boxes is lower and remaining < 0) or (boxes is upper and remaining > 0):
                    return False
            elif boxes is lower:
                last = min(last, Fraction(remaining, slope))
            else:
                first = max(first, Fraction(remaining, slope))
    return first <= last


class Composition(unittest.TestCase):
    def test_display_resolution(self):
        self.assertEqual(ep.bounds("0"), (0, Fraction(1, 2)))
        self.assertEqual(ep.bounds("100.00"), (Fraction(19999, 200), 100))
        self.assertTrue(ep.closes([ep.bounds("49.9"), ep.bounds("50.0")]))
        self.assertFalse(ep.closes([ep.bounds("49.90"), ep.bounds("50.00")]))
        for value in ("", "-1", "1e2", "100.001", "NaN", " 1", True):
            with self.subTest(value=value), self.assertRaises(ep.audit.DomainError):
                ep.bounds(value)

    def test_tangent_and_parallel(self):
        box = [(1, 0, 1), (-1, 0, -1), (0, 1, 1), (0, -1, -1)]
        self.assertTrue(ep.intersects(box))
        self.assertFalse(ep.intersects(box + [(1, 1, Fraction(2) - Fraction(1, 10**23))]))

    def test_shared_amount_and_component_order(self):
        for key in ("AN", "ANT"):
            for order in permutations(key):
                weights = {"A": 40, "N": 60 if len(key) == 2 else 35, "T": 25}
                mass = [f"{weights[k]:.2f}" for k in order]
                moles = [weights[k] / ep.records.molar_mass(k) for k in order]
                mole = [f"{100 * v / sum(moles):.2f}" for v in moles]
                self.assertTrue(ep.compatible("".join(order), mass, mole))
                self.assertFalse(ep.compatible("".join(order), mass, mole[::-1]))

    def test_pure_and_label_refusal(self):
        self.assertTrue(ep.compatible("AL", ["100", "0"], ["100", "0"]))
        for key in ("AA", "B", "A?", "LNT"):
            with self.subTest(key=key), self.assertRaises(ep.audit.DomainError):
                ep.compatible(key, ["45", "55"], ["45", "55"])

    def test_nonclosure_does_not_rescale(self):
        row = ep.Reading("trial", "AL", ("55.0", "44.0"), ("49.0", "52.0"), (70, 70))
        self.assertEqual(row.flags(), ["mass", "mole"])
        with self.assertRaises(ep.audit.DomainError):
            row.reference()

    def test_effects_require_all_components_and_temperatures(self):
        for mass, events in (
            (("100", "0"), (70, 70)),
            (("60", "40"), (None, 70)),
            (("60", "40"), (70, 70, 72)),
            (("60", "40"), (70,)),
        ):
            row = ep.Reading("trial", "AL", mass, ("50", "50"), events)
            self.assertFalse(row.common)

    def test_mass_projection_independent_of_bad_mole_column(self):
        row = ep.Reading("trial", "TL", ("50", "50"), ("50", "50"), (77, 77))
        self.assertEqual(row.flags(), ["conversion"])
        key, ref = row.reference()
        self.assertEqual(key, "LT")
        self.assertEqual(ref, ep.audit.reference(key, 77, [50, 50]))
        self.assertNotAlmostEqual(ref["x"][0], 0.5)

    def test_wrong_or_truncated_source(self):
        broken = (
            "Алёнова Сауле Максотовна, 2018 год HOOC-(CH2)n-COOH (n=3, 4, 7, 8) "
            "<p>Приложение А</p><p>Рисунок Б2.10 changed</p>"
        )
        for fake in ("", "Приложение А", broken):
            with self.assertRaises(ep.audit.DomainError):
                ep.excerpt(fake)
        with self.assertRaises(ep.audit.DomainError):
            ep.tables([])
        with self.assertRaises(ep.audit.DomainError):
            ep.caption(["Рисунок Б2.8 unreadable"], 8)

    def test_mass_gap(self):
        a = ep.audit.reference("AN", 80, [25.0, 75.0])
        b = ep.audit.reference("AN", 80, [20.0, 80.0])
        self.assertAlmostEqual(ep.an_gap(a, b)["mass/mass"], 4.9)
        self.assertEqual(ep.an_gap(a, a)["mass/mass"], 0.0)
        self.assertEqual(ep.an_gap(a, b)["mass/mole"], ep.an_gap(b, a)["mole/mass"])


class External(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = ep.run(WORK, SUPPLEMENT)

    def test_original_remains_separate(self):
        self.assertEqual(
            self.data["original"],
            {
                "available": 10,
                "temperature_hits": 9,
                "composition_hits": 5,
                "joint_hits": 5,
                "unscored": ["ALT"],
            },
        )
        self.assertEqual(self.data["colour"], "Estimated")
        self.assertTrue(self.data["exposed"])
        self.assertFalse(self.data["independent_custody"] or self.data["admitted"] or self.data["grants"])
        self.assertEqual(self.data["unscored_heats"], ["ALT", "ALNT"])

    def test_both_mass_interpretations(self):
        self.assertEqual(set(self.data["provisional"]), {"A1.12", "B2.8"})
        for name, dx in (("A1.12", 0.02053550747), ("B2.8", 0.02122277613)):
            scenario = self.data["provisional"][name]
            self.assertEqual(scenario["if_included"]["joint_hits"], 6)
            self.assertEqual(scenario["if_included"]["available"], 11)
            self.assertAlmostEqual(scenario["ALT"]["path"]["max_dx"], dx)
            self.assertAlmostEqual(scenario["ALT"]["path"]["dT_K"], -1.1475968124)
            self.assertAlmostEqual(scenario["ALT"]["ideal"]["dT_K"], 0.7629785914)
            self.assertNotIn("heat_hit", scenario["ALT"]["path"])

    def test_ambiguities_remain_visible(self):
        self.assertEqual(
            (self.data["tables"], self.data["rows"], len(self.data["inconsistent"])), (14, 93, 14)
        )
        self.assertEqual(len(self.data["common_rows"]), 10)
        self.assertEqual(self.data["inconsistent"]["12.1"], ["mole"])
        self.assertEqual(self.data["inconsistent"]["2.4"], ["conversion"])
        self.assertEqual(self.data["inconsistent"]["12.3"], ["mass", "mole"])
        self.assertEqual(
            {k for k, v in self.data["caption_comparison"].items() if v.get("unresolved_chain")},
            {"LT", "AN"},
        )
        self.assertEqual(self.data["above_stated_range"], ["AL", "AN", "AT", "LT", "NT"])
        self.assertAlmostEqual(min(self.data["AN_mass_gap_pp"].values()), 7.356546692)
        self.assertAlmostEqual(self.data["table_minus_prior"]["AN_2015"]["max_dx"], 0.14141023)
        self.assertEqual(set(self.data["changed_screens"]), {"AT"})
        self.assertTrue(self.data["changed_screens"]["AT"]["prior"]["composition_hit"])
        self.assertFalse(self.data["changed_screens"]["AT"]["table"]["composition_hit"])

    def test_source_drift(self):
        body = (SUPPLEMENT / "alenova-page.html").read_text(encoding="utf-8")
        self.assertTrue(ep.excerpt("<!--dynamic chrome-->" + body))
        for altered in (body * 2, body.replace("А1.12 -", "А1.13 -")):
            with self.assertRaises(ep.audit.DomainError):
                ep.excerpt(altered)

    def test_total_moles_oracle(self):
        body = (SUPPLEMENT / "alenova-page.html").read_text(encoding="utf-8")
        for row in ep.tables(ep.excerpt(body)):
            with self.subTest(row=row.location):
                self.assertEqual(feasible_total(row), ep.compatible(row.order, row.mass, row.mole))
                self.assertEqual(feasible_total(row), not row.flags())


def load_tests(loader, _standard, _pattern):
    suite = loader.loadTestsFromTestCase(Composition)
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
        cli.error("pass both --work and --supplement for an external replay")
    unittest.main(argv=[sys.argv[0], *rest])
