"""Numerical invariants and command-line refusal checks for the off-graph liquid model."""
from copy import deepcopy
from itertools import combinations, permutations
import json
from math import isclose, sqrt
from pathlib import Path
import runpy
import subprocess
import sys
import unittest

FILE = Path(__file__).with_name("liquid_response.py")
module = runpy.run_path(str(FILE))
Liquid = module["LiquidResponse"]
RULES = ("kohler", "muggianu")


def inputs():
    cards = {"a": dict(kg_mol=.060, rho=800., c=1250., n=1.38),
             "b": dict(kg_mol=.100, rho=1000., c=1450., n=1.45),
             "c": dict(kg_mol=.070, rho=900., c=1400., n=1.42)}
    pairs = [dict(ids=[i, j], samples=[dict(x=.25, rho=920., c=1390., n=1.415),
                                      dict(x=.7, rho=880., c=1350., n=1.40)])
             for i, j in combinations(cards, 2)]
    return dict(temperature_K=298.15, pressure_kPa=101., frequency_MHz=3., components=cards, pairs=pairs)


class TestLiquid(unittest.TestCase):
    def same(self, a, b):
        self.assertEqual(set(a), set(b))
        for k in a:
            self.assertTrue(isclose(a[k], b[k], rel_tol=1e-12), (k, a[k], b[k]))

    def test_exact_vertices_and_binary_observations(self):
        data = inputs()
        model = Liquid(**data)
        for rule in RULES:
            for i, pure in data["components"].items():
                x = {j: float(j == i) for j in model.ids}
                self.same(model.estimate(x, rule), {k: pure[k] for k in ("rho", "n", "c")})
            for pair in data["pairs"]:
                i, j = pair["ids"]
                for point in pair["samples"]:
                    x = dict.fromkeys(model.ids, 0.)
                    x[i], x[j] = point["x"], 1-point["x"]
                    self.same(model.estimate(x, rule), {k: point[k] for k in ("rho", "c", "n")})

    def test_additive_reduces_to_wood_and_lorentz_lorenz(self):
        # Equal pure volumes for 4 mol A and 3 mol B.
        y = Liquid(**inputs()).estimate(dict(a=4/7, b=3/7, c=0), "additive")
        beta = .5/(800*1250**2)+.5/(1000*1450**2)
        alpha = sum((n*n-1)/(n*n+2) for n in (1.38, 1.45))/2
        self.same(y, dict(rho=900, c=1/sqrt(900*beta), n=sqrt((1+2*alpha)/(1-alpha))))

    def test_generalized_pair_weight_and_no_hidden_three_body_fit(self):
        # Identical pure molar volumes, all three binary midpoints contract by 6%.
        data = inputs()
        for k in data["components"]:
            data["components"][k] = dict(kg_mol=.1, rho=1000.)
        for pair in data["pairs"]:
            pair["samples"] = [dict(x=.5, rho=1000/.94)]
        data.pop("frequency_MHz")
        for rule in RULES:
            y = Liquid(**data).estimate(dict.fromkeys("abc", 1/3), rule)
            self.same(y, dict(rho=1000/(1-3*(4/9)*.06)))

    def test_permutation_reversal_and_no_mutation(self):
        data = inputs()
        original = deepcopy(data)
        x = dict(a=.1, b=.65, c=.25)
        for order in permutations("abc"):
            ids = dict(zip("abc", order, strict=True))
            changed = deepcopy(data)
            changed["components"] = {ids[k]: v for k, v in changed["components"].items()}
            for pair in changed["pairs"]:
                pair["ids"] = [ids[v] for v in reversed(pair["ids"])]
                pair["samples"].reverse()
                for sample in pair["samples"]:
                    sample["x"] = 1-sample["x"]
            for rule in RULES:
                self.same(Liquid(**data).estimate(x, rule),
                          Liquid(**changed).estimate({ids[k]: v for k, v in x.items()}, rule))
        self.assertEqual(data, original)

    def test_missing_pair_is_not_zero(self):
        data = inputs()
        data["pairs"].pop()
        model = Liquid(**data)
        for rule in RULES:
            with self.assertRaisesRegex(ValueError, "measure binary response"):
                model.estimate(dict(a=.5, b=.5-1e-13, c=1e-13), rule)
            model.estimate(dict(a=.5, b=.5, c=0), rule)

    def test_single_anchor_and_temperature_transfer(self):
        data = inputs()
        data.pop("frequency_MHz")
        data["components"] = {i: dict(kg_mol=.1, rho=1000.) for i in "ab"}
        data["pairs"] = [dict(ids=["a", "b"], samples=[dict(x=.5, rho=1000/.96)])]
        model = Liquid(**data, interpolation="reduced")
        target = model.at_temperature(310., {k: dict(kg_mol=.1, rho=1000/1.05) for k in "ab"})
        for x in (0., .01, .25, .5, .75, .99, 1.):
            for rule in RULES:
                for state, volume in ((model, 1.), (target, 1.05)):
                    rho = state.estimate(dict(a=x, b=1-x), rule)["rho"]
                    self.assertAlmostEqual(rho, 1000/(volume-.16*x*(1-x)))
        with self.assertRaises(ValueError):
            target.at_temperature(320., data["components"])
        with self.assertRaises(ValueError):
            model.at_temperature(310., dict(a=dict(kg_mol=.2, rho=900.)))

    def test_two_reduced_coefficients(self):
        interp = module["interpolate"]
        curve = ([0., .25, .75, 1.], [{"q": v} for v in (0., .1875, .5625, 0.)])
        for x, factor in ((0., 1.), (.1, 1.), (.25, 1.), (.5, 2.), (.75, 3.), (.9, 3.), (1., 3.)):
            self.assertAlmostEqual(interp(curve, x, "reduced")["q"], x*(1-x)*factor)

    def test_bad_inputs(self):
        for bad in (0, -1, True, float("nan"), float("inf")):
            data = inputs()
            data["pairs"][0]["samples"][0]["c"] = bad
            with self.assertRaises(ValueError):
                Liquid(**data)
        for x in (dict(a=.3, b=.3, c=.3), dict(a=1., b=-1., c=1.), dict(a=1.)):
            with self.assertRaises(ValueError):
                Liquid(**inputs()).estimate(x)
        for change in ("duplicate", "domain", "fraction", "fields"):
            data = inputs()
            if change == "duplicate":
                data["pairs"].append(data["pairs"][0])
            elif change == "domain":
                data["components"]["a"]["n"] = .95
            elif change == "fraction":
                data["pairs"][1]["samples"][0]["x"] = 1.
            else:
                data["components"]["b"].pop("c")
            with self.assertRaises(ValueError):
                Liquid(**data)

    def test_refuse_negative_volume(self):
        data = inputs()
        for pair in data["pairs"]:
            pair["samples"] = [dict(x=.5, rho=1e5, c=1400., n=1.4)]
        with self.assertRaisesRegex(ValueError, "molar volume"):
            Liquid(**data).estimate(dict.fromkeys("abc", 1/3))

    def test_cli(self):
        for payload, code in [(json.dumps(dict(x=dict(a=.2, b=.3, c=.5), **inputs())), 0),
                              ('{"x":{}, "x":{}}', 2), ('{}', 2)]:
            run = subprocess.run([sys.executable, "-IB", str(FILE), "/dev/stdin"],
                                 text=True, input=payload, capture_output=True, check=False)
            self.assertEqual(run.returncode, code, run.stderr)
            out = json.loads(run.stdout)
            self.assertFalse(out["admitted"])
            self.assertEqual(out["grants"], [])
            if code:
                self.assertEqual(out["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            else:
                self.assertEqual(out["colour"], "Estimated")
                y = out["estimates"]
                self.assertAlmostEqual(y["rho"]*y["c"], y["impedance_Rayl"])
                self.assertAlmostEqual(y["delay_10mm_us"]*y["c"], 10000)


if __name__ == "__main__":
    unittest.main()
