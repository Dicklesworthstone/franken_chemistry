"""Exact, public counterexamples. No pressure-study inputs required."""

import json
import subprocess
import sys
import unittest
from fractions import Fraction as F
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_pressure as p
from test_route_uncertainty import heats


def axes():
    xs = list(map(F, [".2", ".5", ".8"]))
    ts = [F(280), F(290), F(300), F(310)]
    ps = [100000, 1100000]
    mass = dict.fromkeys(xs, F(".1"))
    centers = {(x, t, q): F(800 + i) for x, t, (i, q) in product(xs, ts, enumerate(ps))}
    return centers, mass


class TestPressure(unittest.TestCase):
    def test_sign_units_paired_cancellation(self):
        centers, mass = axes()
        single, other, first, second = p.designs(centers, mass)
        self.assertEqual(single[0], "290.0")
        event = F(".5"), F(290), 100000
        # +2T/h² × mass × half of the 1 MPa interval.
        self.assertEqual(single[2][event], 290000)
        self.assertEqual(other[2][event], -150000)
        for row, cancel in ((first, 300), (second, 290)):
            self.assertEqual(row[0], "paired")
            self.assertFalse(any(t == cancel for x, t, q in row[2]))
            self.assertEqual(len(row[3]), 12)
            self.assertEqual(sum(map(abs, row[3].values())), 4)
            for k in centers:
                expected = sum(
                    part[2].get(k, 0) * F(w) for part, w in zip((single, other), row[1][-2:], strict=True)
                )
                self.assertEqual(row[2].get(k, 0), expected)

    def test_reciprocal_and_strict_rounding(self):
        d = F(800)
        self.assertFalse(p.inside(d + p.BIN, d))
        self.assertTrue(p.inside(d + p.BIN - F("1/1000000"), d))
        terms = [(F(1), d), (-F(1), d + F(".1"))]
        self.assertEqual(p.classify(terms, F(0), F(0)), "separated")
        self.assertEqual(p.classify(terms, F(".05"), F(0)), "overlap")

        def response(s):
            return sum(c / (rho + s) for c, rho in terms)

        self.assertNotEqual(response(p.SHIFT), response(0))

    def test_one_reference_cannot_choose_two_values(self):
        # A and B are possible separately if Cp_ref is free within ±1 J/mol/K.
        ledger = p.history.ledger
        demands = []
        for q in (-1, 1):
            data = heats()
            for r in data["rows"]:
                r["offset"] = {}
                r["individual"] = "0"
                if r["unit"] == "g":
                    r["value"] = "1"
            data["rows"][0].update(value=str(q))
            data["rows"][2].update(value="0", event="reference", individual="1")
            readings = ledger.read_events("heat_difference", data["rows"])
            contrast = {
                key: readings["A_heat"].get(key, 0) - readings["B_heat"].get(key, 0)
                for key in readings["A_heat"].keys() | readings["B_heat"].keys()
            }
            lo, hi = ledger.bounds(contrast)
            self.assertTrue(lo <= 0 <= hi)
            demands.append(-contrast[()] / contrast[("reading.reference",)])
            data["rows"][0]["event"] = "reference"
            with self.assertRaises(p.DomainError):
                ledger.evaluate(data)
        self.assertEqual(demands, [F(-1), F(1)])
        self.assertFalse(set(demands[:1]) & set(demands[1:]))

    def test_cli_without_private_archive(self):
        run = subprocess.run(
            [sys.executable, "-IB", "-Werror", p.__file__],
            cwd=Path(p.__file__).parent,
            capture_output=True,
            timeout=20,
            check=False,
        )
        self.assertEqual(run.returncode, 2, run.stderr)
        self.assertIn("ThermoML", json.loads(run.stdout)["fix"])

    def test_joint_cp_profile(self):
        # Cp in J/mol/K. The reference center can move ±1. Both other columns are precise.
        grid = {
            (x, p_): (F(100 + (q if x == F(".5") else 0)), F(1) if p_ == 1 and x == F(".5") else F(".01"))
            for x in (F(".1"), F(".5"), F(".9"))
            for p_, q in [(1, 0), (2, -1), (3, 1)]
        }
        for end in (2, 3):
            pair = {k: v for k, v in grid.items() if k[1] in (1, end)}
            self.assertLessEqual(p.old.bounds(pair)["necessary"], 1)
            # A direct witness takes the common profile from column end.
            for (x, _), (y, u) in pair.items():
                self.assertLessEqual(abs(pair[x, end][0] - y), u)
        self.assertEqual(p.old.bounds(grid)["status"], "excluded")

    def test_smoothed_midpoint_cannot_exclude_null(self):
        centers, mass = axes()
        centers[F(".5"), F(290), 100000] += F(".1")
        row = next(p.designs(centers, mass))
        naive = sum(c / centers[k] for k, c in row[2].items())
        self.assertLess(naive, 0)
        witness = p.reconstruct(centers, mass)
        self.assertTrue(all(p.inside(witness[k], d) for k, d in centers.items()))
        for _, _, terms, _ in p.designs(centers, mass):
            self.assertEqual(sum(c / witness[k] for k, c in terms.items()), 0)
        centers[F(".5"), F(290), 100000] += 1
        with self.assertRaises(p.DomainError):
            p.reconstruct(centers, mass)


if __name__ == "__main__":
    unittest.main()
