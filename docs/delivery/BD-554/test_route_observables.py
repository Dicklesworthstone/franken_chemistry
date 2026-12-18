"""Independent extensive perturbations, support changes and rank loss."""

import sys
import unittest
from fractions import Fraction as F
from math import prod
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_observables as o


def extensive(n, t, name):
    total = sum(n)
    x = [v / total for v in n]
    factor = t / o.STAR
    k = {
        "entropy": 9000 * factor,
        "heat": 10000 * (1 - factor),
        "transverse": -9000 * factor * (x[0] - x[1]) ** 2,
    }[name]
    return total * k * prod(x)


def chemical(n, t, name, i):
    def g(e):
        values = list(n)
        values[i] += e
        return extensive(values, t, name)

    h = 1e-5
    if not n[i]:
        return (-3 * g(0) + 4 * g(h) - g(2 * h)) / (2 * h)
    return (g(-2 * h) - 8 * g(-h) + 8 * g(h) - g(2 * h)) / (12 * h)


class TestObservables(unittest.TestCase):
    def test_derivatives(self):
        table = o.catalog()["differences"]
        t = o.STAR
        for j, k in enumerate(o.TERMS):
            n = o.MOLES
            for scale in (1, 10):
                m = [v * scale for v in n]

                def mu(i, m=m, k=k):
                    return chemical(m, t, k, i)

                self.assertAlmostEqual(float(F(table["off_axis"][j])), mu(0) - mu(1), delta=2e-6)
                self.assertAlmostEqual(float(F(table["phase"][j])), -mu(1), delta=2e-6)
                self.assertAlmostEqual(
                    float(F(table["temperature"][j])), chemical(m, 293.15, k, 2) - mu(2), delta=2e-6
                )
            self.assertAlmostEqual(float(F(table["trace"][j])), chemical([1, 1, 0], t, k, 2), delta=2e-6)
            h = extensive(n, t, k) - t * (extensive(n, t + 0.1, k) - extensive(n, t - 0.1, k)) / 0.2
            self.assertAlmostEqual(float(F(table["heat"][j])), h / 100, places=9)

    def test_nulls_and_rank(self):
        r = o.catalog()
        d = r["differences"]
        self.assertEqual(r["rank"], 3)
        self.assertEqual(o.rank([d["binary"], d["line"], d["trace"], d["line"]]), 1)
        self.assertFalse(any(map(F, d["binary"])))
        self.assertNotEqual(F(d["trace"][0]), 0)
        self.assertEqual(F(d["line"][2]), 0)
        self.assertEqual(F(d["phase"][1]), 0)
        self.assertNotEqual(F(d["heat"][1]), 0)
        self.assertNotEqual(F(d["off_axis"][2]), 0)

    def test_shared_reference_resolves_pair_only_together(self):
        rows = o.catalog()["rows"]
        q, z = rows["heat"], rows["zero"]
        for ids in ([q], [z], [q, q]):
            self.assertIsNotNone(o.joint(ids, "base", "heat"))
        self.assertIsNone(o.joint([q, z], "base", "heat"))
        other = dict(z, shared={"another": "1"})
        self.assertIsNotNone(o.joint([q, other], "base", "heat"))

    def test_hidden_and_resolved(self):
        data = o.catalog()
        pin = data.pop("commitment")
        self.assertTrue(o.custody.matches(pin, o.custody.digest(data)))
        self.assertEqual({p["decision"] for p in data["opposite"]}, {"phase", "heat", "early"})
        pair = next(r for r in data["individual_tests"] if (r["left"], r["right"]) == ("base", "heat"))
        self.assertEqual(pair["observations"]["heat"]["class"], "overlap")
        self.assertEqual(pair["observations"]["zero"]["class"], "null")
        self.assertEqual(pair["observations"]["phase"]["class"], "null")
        self.assertTrue(all(r["support"] for r in data["rows"].values()))


if __name__ == "__main__":
    unittest.main()
