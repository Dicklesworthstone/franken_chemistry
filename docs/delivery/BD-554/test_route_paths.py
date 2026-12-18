"""Nonseparable potential, gauge, missing anchor and correlated path constraints."""

import sys
import unittest
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_paths as p
import route_twins as twins


class TestPaths(unittest.TestCase):
    def test_both_orientations(self):
        for reverse in (False, True):
            data = p.example(reverse)
            result = p.freeze(data)
            self.assertEqual(result["loop"]["interval"], ["0", "0"])
            self.assertEqual(result["g"]["C"], ["12/125"] * 2)
            for k, coords in data["vertices"].items():
                r, z = map(F, coords)
                self.assertEqual(result["g"][k], [str((1 - z) * r * z)] * 2)
            self.assertEqual(result["tracks"]["AB"]["center"], "1/20" if reverse else "1/100")
            self.assertIsNone(result["score"])
            self.assertFalse(result["grants"])

    def test_gauge_and_shared_calibration(self):
        d = p.example()
        # F gains 2 + 3 r. Both r legs share the same calibration nuisance.
        d["anchor"]["g"] = {"value": "3.195", "effects": {"reference": "0.09"}}
        for k in ("AB", "CD"):
            for row in d["tracks"][k]["readings"]:
                row["value"] = str(F(row["value"]) + 3)
                row["effects"] = {"meter": "1/2"}
        f = p.freeze(d)
        self.assertEqual(f["loop"]["interval"], ["0", "0"])
        self.assertEqual(list(map(F, f["g"]["C"])), [F("3.016"), F("3.256")])
        d["tracks"]["AB"]["readings"][0]["value"] = "3.11"
        with self.assertRaisesRegex(p.DomainError, "inconsistent field"):
            p.freeze(d)
        d["tracks"]["AB"]["integral_error"] = "0.0005"
        # The entire error allowance on AB is needed to close the loop.
        self.assertEqual(p.freeze(d)["g"], f["g"])

    def test_missing_anchor_or_bad_track(self):
        with self.assertRaisesRegex(p.DomainError, "missing independent"):
            p.freeze(dict(p.example(), anchor=None))
        for key, value in (
            ("phase", "crystal"),
            ("event", "off-ratio"),
            ("integral_error", None),
            ("direction", "C"),
        ):
            d = p.example()
            d["tracks"]["AB"][key] = value
            with self.assertRaises(p.DomainError):
                p.freeze(d)
        d = p.example()
        d["vertices"]["B"][1] = "1"
        with self.assertRaises(p.DomainError):
            p.freeze(d)
        for key, value in (("unit", "kJ/mol"), ("standard", "dilute"), ("outcome", "0.096")):
            with self.assertRaises(p.DomainError):
                p.freeze(dict(p.example(), **{key: value}))

    def test_transverse_ambiguity(self):
        for z in (0.1, 0.15, 0.2):
            on = ((1 - z) * 0.5, (1 - z) * 0.5, z)
            off = ((1 - z) * 0.55, (1 - z) * 0.45, z)
            self.assertEqual(twins.shifts(on, p.F("281.15"), transverse=9000)[2], (0, 0, 0))
            mu = twins.shifts(off, 281.15, transverse=9000)[2]
            self.assertGreater(abs(mu[0] - mu[1]), 10)


if __name__ == "__main__":
    unittest.main()
