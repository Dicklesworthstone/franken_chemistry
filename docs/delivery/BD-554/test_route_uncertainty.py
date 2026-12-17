"""Independent exact corners and nonlinear counterexamples for the measurement ledger."""

import json
import subprocess
import sys
import unittest
from decimal import Decimal, localcontext
from fractions import Fraction
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_uncertainty as ledger
from thermal_estimates import DomainError


def drift():
    doc = Path(__file__).with_name("ROUTE_UNCERTAINTY.md").read_text()
    return json.loads(doc.split("```json")[1].split("```")[0])


def heats():
    rows = []
    for arm, heat in (("A", "110"), ("B", "100")):
        for kind, value, unit in (("heat", heat, "J"), ("mass", "10", "g")):
            role = arm + "_" + kind
            rows.append({"role": role, "event": role, "specimen": arm, "value": value, "unit": unit,
                         "individual": "1" if unit == "J" else "0", "censored": False,
                         "offset": {"zero": "5"} if unit == "J" else {}, "gain": {}})
    return {"operation": "heat_difference", "support": "simultaneous_box", "rows": rows}


class TestLedger(unittest.TestCase):
    def test_common_and_individual_offsets(self):
        p = heats()
        self.assertEqual(ledger.evaluate(p)["interval"], ["4/5", "6/5"])
        p["rows"][2]["offset"] = {"another_zero": "5"}
        result = ledger.evaluate(p)
        self.assertEqual(result["interval"], ["-1/5", "11/5"])
        self.assertEqual(result["sign"], "unresolved")
        self.assertEqual(result["unit"], "J/g")

    def test_shared_mass_uncertainty_contains_every_corner(self):
        p = heats()
        for row in p["rows"][1::2]:
            row["gain"] = {"balance": "0.05"}
            row["individual"] = "0.1"
        lo, hi = map(Fraction, ledger.evaluate(p)["interval"])
        for z, a, b, gain, ma, mb in product((-1, 1), repeat=6):
            qa = Fraction(10 * (110 + 5*z + a), 100 + 5*gain + ma)
            qb = Fraction(10 * (100 + 5*z + b), 100 + 5*gain + mb)
            self.assertLessEqual(lo, qa - qb)
            self.assertGreaterEqual(hi, qa - qb)

    def test_interior_extremum_and_decimal_enclosure(self):
        result = ledger.evaluate(drift())
        self.assertEqual(result["residual_terms"], {"cal.drift*cal.drift": "-1/100"})
        lo, hi = map(Decimal, result["interval"])
        self.assertEqual(hi, 0)
        self.assertEqual(result["sign"], "unresolved")
        with localcontext() as ctx:
            ctx.prec = 70
            for i in range(-100, 101):
                value = (1 - (Decimal(i) / 1000)**2).ln()
                self.assertLessEqual(lo, value)
                self.assertGreaterEqual(hi, value)

    def test_gain_cancellation_and_individual_errors(self):
        p = drift()
        for row in p["rows"]:
            row["gain"] = {"scale": "0.1"}
        p["rows"][0]["value"] = "2"
        result = ledger.evaluate(p)
        self.assertEqual(result["residual_terms"], {})
        self.assertEqual(result["sign"], "positive")
        with localcontext() as ctx:
            ctx.prec = 70
            lo, hi = map(Decimal, result["interval"])
            self.assertLessEqual(lo, Decimal(2).ln())
            self.assertGreaterEqual(hi, Decimal(2).ln())
            self.assertLess(hi - lo, Decimal("1e-32"))
            for row in p["rows"]:
                row["individual"] = "0.2"
            result = ledger.evaluate(p)
            self.assertEqual(result["sign"], "unresolved")
            lo, hi = map(Decimal, result["interval"])
            for s, a, b, c, d in product((-1, 1), repeat=5):
                scale = 10 + s
                ratio = Decimal((2*scale + 2*a) * (scale + 2*d)) / ((scale + 2*b) * (scale + 2*c))
                self.assertLessEqual(lo, ratio.ln())
                self.assertGreaterEqual(hi, ratio.ln())

    def test_incompatible_measurements(self):
        for change in ({"event": "mc"}, {"censored": True}, {"value": "0"}, {"unit": "J"},
                       {"offset": {"drift": "1/10"}}, {"individual": "1"}, {"gain": {"s": "1"}},
                       {"individual": "-1"}, {"individual": "NaN"}, {"gain": {"bad": "1/0"}}):
            p = drift()
            p["rows"][1].update(change)
            with self.subTest(change=change), self.assertRaises(DomainError):
                ledger.evaluate(p)
        for change in ({"value": "-1"}, {"specimen": "B"}, {"offset": {"zero": "1"}}):
            p = heats()
            p["rows"][1].update(change)
            with self.subTest(change=change), self.assertRaises(DomainError):
                ledger.evaluate(p)
        with self.assertRaises(DomainError):
            ledger.evaluate({**heats(), "support": "marginal_95"})

    def test_cli_permutation_and_refusal(self):
        def run(payload):
            return subprocess.run([sys.executable, "-IB", "-Werror", ledger.__file__], input=payload,
                                  capture_output=True, timeout=15, check=False)

        p = drift()
        ok = run(json.dumps(p).encode())
        self.assertEqual(ok.returncode, 0, ok.stderr)
        p["rows"].reverse()
        self.assertEqual(ok.stdout, run(json.dumps(p).encode()).stdout)
        p["rows"][0]["censored"] = True
        for bad in (json.dumps(p).encode(), b'{"rows":[],"rows":[]}', b"{}", b"[" * 5000):
            response = run(bad)
            self.assertEqual(response.returncode, 2, response.stderr)
            result = json.loads(response.stdout)
            self.assertEqual(result["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            self.assertFalse(result["admitted"])
            self.assertEqual(result["grants"], [])


if __name__ == "__main__":
    unittest.main()
