"""Independent analytic controls, edge behaviour, temperature changes and command-line refusals."""
from copy import deepcopy
from itertools import permutations
import json
from math import isclose, prod, sqrt
from pathlib import Path
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).parent
inputs = runpy.run_path(str(HERE/"test_liquid_response.py"))["inputs"]
ternary = runpy.run_path(str(HERE/"ternary_response.py"))
acoustic = runpy.run_path(str(HERE/"acoustic_transfer.py"))
Liquid, Ternary = ternary["LiquidResponse"], ternary["TernaryResponse"]

POINTS = [dict(a=.6, b=.2, c=.2), dict(a=.2, b=.6, c=.2), dict(a=.2, b=.2, c=.6)]
X = dict(a=.31, b=.27, c=.42)


def analytic(model, x, constant=False, rule="kohler"):
    # Independently impose three known molar departures with distinct slopes.
    y = model.estimate(x, rule)
    m = sum(model.mass[i]*x[i] for i in x)
    p = prod(x.values())
    a, b = (0., 0.) if constant else (x["a"], x["b"])
    v = m/y["rho"]
    compression = v/(y["rho"]*y["c"]**2) + 1e-14*p*(2-a+b)
    refraction = v*(y["n"]**2-1)/(y["n"]**2+2) - 1e-6*p*(1+a-b)
    volume = v+1e-5*p*(1-a+2*b)
    rho = m/volume
    return dict(rho=rho, c=sqrt(volume/(rho*compression)),
                n=sqrt((volume+2*refraction)/(volume-refraction)))


def controls(model, constant=False, rule="kohler"):
    return [dict(x=x, observed=analytic(model, x, constant, rule))
            for x in (POINTS[:1] if constant else POINTS)]


def warmed(config):
    config = deepcopy(config)
    config["temperature_K"] += 15
    for j, v in enumerate(config["components"].values()):
        v["rho"] *= .99-.003*j
        v["c"] *= .98-.01*j
    return config


class ResponseTests(unittest.TestCase):
    def same(self, observed, expected):
        for k, value in expected.items():
            self.assertTrue(isclose(observed[k], value, rel_tol=2e-12), (k, observed[k], value))

    def test_exact_controls_and_affine_response(self):
        for rule in ("kohler", "muggianu"):
            for constant in (False, True):
                ref = Liquid(**inputs())
                samples = controls(ref, constant, rule)
                for order in permutations(samples):
                    model = Ternary(ref, list(order), rule)
                    for x in POINTS + [X, dict(a=.93, b=.02, c=.05)]:
                        result = model.report(x)
                        self.same(result["estimates"], analytic(ref, x, constant, rule))
                        self.assertAlmostEqual(result["weight_l1"], sum(map(abs, result["residual_weights"])))
                        self.assertFalse(result["admitted"])
                        self.assertEqual(result["grants"], [])

    def test_unchanged_edges_and_vertices(self):
        ref = Liquid(**inputs())
        for rule in ("kohler", "muggianu"):
            model = Ternary(ref, controls(ref, rule=rule), rule)
            for names in permutations("abc"):
                for fraction in (0., .02, .25, .5, .7, 1.):
                    x = dict(zip(names, (fraction, 1-fraction, 0.), strict=True))
                    report = model.report(x)
                    self.assertEqual(report["weight_l1"], 0.)
                    self.assertEqual(report["estimates"], ref.report(x, rule)["estimates"])

    def test_relabel(self):
        ref = Liquid(**inputs())
        names = dict(a="z", b="d", c="m")
        data = inputs()
        data["components"] = {names[k]: v for k, v in data["components"].items()}
        for p in data["pairs"]:
            p["ids"] = [names[k] for k in p["ids"]]
        samples = controls(ref)
        for a in samples:
            a["x"] = {names[k]: v for k, v in a["x"].items()}
        model = Ternary(Liquid(**data), samples)
        self.same(model.report({names[k]: v for k, v in X.items()})["estimates"], analytic(ref, X))

    def test_target_pairs_and_compatibility(self):
        ref = Liquid(**inputs())
        model = Ternary(ref, controls(ref))
        data = warmed(inputs())
        target = Liquid(**data)
        report = model.report(X, target)
        self.same(report["estimates"], analytic(target, X))
        self.assertEqual(report["temperature_K"], data["temperature_K"])
        with self.assertRaises(ValueError):
            model.report(X, ref.at_temperature(data["temperature_K"], data["components"]))
        for change in (dict(pressure_kPa=100), dict(frequency_MHz=1.), dict(pairs=data["pairs"][:2]),
                       dict(interpolation="reduced")):
            with self.assertRaises(ValueError):
                model.report(X, Liquid(**(data | change)))

    def test_bad_controls(self):
        ref = Liquid(**inputs())
        samples = controls(ref)
        for x in (dict(a=.5, b=.5, c=0), dict(a=.499999, b=.5, c=.000001),
                  dict(a=.4, b=.4, c=.2), dict(a=.4, b=.39999, c=.20001),
                  dict(a=.2, b=.2, c=.3), dict(a=.3, b=.7)):
            with self.assertRaises(ValueError):
                Ternary(ref, samples[:2]+[dict(x=x, observed=samples[0]["observed"])])
        for invalid in ([], samples[:2], samples*2, [dict(x=X, observed=dict(rho=1))]):
            with self.assertRaises(ValueError):
                Ternary(ref, invalid)
        with self.assertRaises(ValueError):
            Ternary(Liquid(**(inputs() | {"pairs": []})), samples)

    def test_volume_reduced_analytic(self):
        # Equal masses, different pure volumes. Impose an exactly affine coefficient in phi.
        def rho(x, clipped):
            v = 2*x+(1-x)
            phi = 2*x/v
            bounded = min(max(phi, .4), 6/7) if clipped else phi
            return 1000/(v*(1+phi*(1-phi)*(.15-.25*bounded)))

        cards = dict(a=dict(kg_mol=.1, rho=500.), b=dict(kg_mol=.1, rho=1000.))
        for reverse in (False, True):
            pair = dict(ids=list("ba" if reverse else "ab"),
                        samples=[dict(x=1-x if reverse else x, rho=rho(x, False)) for x in (.25, .75)])
            ref = Liquid(300., 100., cards, [pair], interpolation="volume_reduced")
            hot = ref.at_temperature(310., dict(a=dict(kg_mol=.1, rho=480.), b=cards["b"]))
            for a in (0., .01, .25, .31, .5, .75, .95, 1.):
                x = dict(a=a, b=1-a)
                self.assertAlmostEqual(ref.estimate(x)["rho"], rho(a, True))
                expected = 1/(1/rho(a, True)+a*(1/480-1/500))
                self.assertAlmostEqual(hot.estimate(x)["rho"], expected)

    def test_transfer(self):
        for mode in ("reduced", "linear", "volume_reduced"):
            cfg = dict(inputs(), interpolation=mode)
            ref = Liquid(**cfg)
            target = warmed(cfg)
            with self.assertRaises(ValueError):
                acoustic["transfer"](ref, X, ref.temperature, target["components"])
            for x in [X, dict(a=0., b=0., c=1.), dict(a=.2, b=.8, c=0.)]:
                original = ref.report(x)["estimates"]
                same = acoustic["transfer"](ref, x, ref.temperature, cfg["components"])
                self.assertEqual(same["estimates"], original)
                t, cards = target["temperature_K"], target["components"]
                result = acoustic["transfer"](ref, x, t, cards)
                y = result["estimates"]
                previous = ref.at_temperature(t, cards).estimate(x)
                self.same(y, {k: previous[k] for k in ("rho", "n")})
                def speed(c):
                    weights = {i: x[i]*c[i]["kg_mol"]/c[i]["rho"] for i in x}
                    return sum(weights[i]*c[i]["c"] for i in x)/sum(weights.values())
                self.assertAlmostEqual(y["c"], original["c"]*speed(cards)/speed(cfg["components"]))
                self.assertAlmostEqual(y["impedance_Rayl"], y["rho"]*y["c"])
                self.assertAlmostEqual(y["delay_10mm_us"]*y["c"], 10000.)
                self.assertEqual(result["temperature_K"], t)

    def test_cli(self):
        for name in ("ternary_response", "acoustic_transfer"):
            good = (HERE/(name+".json")).read_text()
            for data, status in ((good, 0), ("{}", 2), ('{"x":{}, "x":{}}', 2)):
                proc = subprocess.run([sys.executable, "-IB", str(HERE/(name+".py")), "/dev/stdin"],
                                      text=True, input=data, capture_output=True, check=False)
                self.assertEqual(proc.returncode, status, proc.stderr)
                out = json.loads(proc.stdout)
                self.assertFalse(out["admitted"])
                self.assertEqual(out["grants"], [])
                if status:
                    self.assertEqual(out["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
                else:
                    self.assertEqual(out["colour"], "Estimated")


if __name__ == "__main__":
    unittest.main()
