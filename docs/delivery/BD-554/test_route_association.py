"""Independent analytical swap with an indistinguishable polarity alternative."""

import sys
import unittest
from fractions import Fraction as F
from math import log
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_association as a


def value(x, **effects):
    return {"value": str(x), "effects": {k: str(v) for k, v in effects.items()}}


def release(orientation=None):
    out = {"origin": "synthetic", "orientation": orientation, "independent_spectrum": True}
    for i, (name, ratio) in enumerate((("primary", 1.5), ("transfer", 1.25)), 1):
        cells = {}
        for k in ("DA", "DH", "BA", "BH"):
            base = (40 if k[0] == "D" else 100) + (30 if k[1] == "A" else -20)
            shift = round(-8.31446261815324 * 293.15 * log(ratio), 6) if k == "DA" else 0
            cells[k] = {
                "solute": "donor" if k[0] == "D" else "blocked",
                "solvent": "alcohol" if k[1] == "A" else "matched hydrocarbon",
                "phase": "liquid",
                "excess": value(base + shift - 10, shared=100, **{k: 1}),
                "solid_correction": value(10),
            }
        out[name] = {
            "cells": cells,
            "steric": value(0),
            "polarity": value(0),
            "family": "synthetic-" + str(i),
            "K": "293.15",
            "P_Pa": "101000",
            "x_solute": "0.1",
            "standard": "mole_fraction_excess",
        }
    return out


class TestSwap(unittest.TestCase):
    def setUp(self):
        self.f = a.freeze()
        self.pin = self.f["commitment"]

    def test_cancellation_and_sites(self):
        data = release()["primary"]
        data["cells"]["DA"]["excess"] = value(60, shared=100, DA=1)
        line = a.measured(data, self.f)
        self.assertEqual(a.affine.band(line), (-4, 4))
        self.assertEqual(line["shared"], 0)
        self.assertEqual(a.site(F(0), (F(1, 2),) * 2, (1, 0)), (0, 0))
        self.assertEqual(self.f["predictions"]["primary"]["occupied"], "1/3")
        self.assertEqual(self.f["predictions"]["transfer"]["occupied"], "1/5")

    def test_confounder_and_directional_release(self):
        for spectrum in (None, value(0), value(".2", uncertain=".2")):
            result = a.compare(self.pin, release(spectrum))
            self.assertTrue(result["transfer_and_energy_agree"])
            self.assertTrue(result["stop"])
        data = release(value("1/3", error=".01"))
        r = a.compare(self.pin, data)
        self.assertIsNone(r["stop"])
        self.assertFalse(r["mechanism_identified"])
        data["primary"]["polarity"] = value(-988)
        self.assertTrue(a.compare(self.pin, data)["stop"])
        data["primary"]["polarity"] = value(0)
        data["transfer"] = None
        self.assertTrue(a.compare(self.pin, data)["stop"])

    def test_mismatched_support(self):
        for key, val in (("x_solute", "0.01"), ("family", "synthetic-1"), ("K", "281.15")):
            data = release()
            data["transfer"][key] = val
            with self.assertRaises(a.DomainError):
                a.compare(self.pin, data)
        with self.assertRaises(a.DomainError):
            a.compare("wrong", release())
        data = release()
        data["primary"]["cells"]["BA"]["solid_correction"] = None
        with self.assertRaises(a.DomainError):
            a.compare(self.pin, data)


if __name__ == "__main__":
    unittest.main()
