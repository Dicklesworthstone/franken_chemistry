"""How far can individually perturbed mixtures depart from the designed cancellation?"""
from itertools import product
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from blends import mass_table
from compare import DIGEST, heos
from forecast import state
from inputs import verified
from score import load


def stress():
    saved = json.loads(verified(Path("blends.json"), DIGEST))
    mass = mass_table(load()[0])

    def pr(x):
        z = state(x, 300., mass, p=1e5)
        return z["pr"], z["rho"]

    def endpoints(x, tol, fn):
        values = []
        for a, b in product((-tol, 0, tol), repeat=2):
            values.append(fn(dict(He=x["He"]+a, CO2=x["CO2"]+b, Ar=x["Ar"]-a-b)))
        return values

    output = []
    for eos, fn in (("PR", pr), ("HEOS", heos)):
        for tol in (.0001, .0005, .001):
            results = {key: endpoints(recipe["x"], tol, fn) for key, recipe in saved["recipes"].items()}
            for axis, i in (("speed", 0), ("density", 1)):
                drift = max(abs(100*(sample[i]/center[i]-1)) for sign in ("-1", "1")
                            for sample, center in product(results[axis+sign], results["center"]))
                gap = min(100*(a[1-i]-b[1-i])/c[1-i] for a, b, c in
                          product(results[axis+"-1"], results[axis+"1"], results["center"]))
                output.append(dict(model=eos, hold=axis, perturbation_mole_fraction=tol,
                                   largest_drift_pct=drift, smallest_span_pct=gap))
    return dict(colour="Estimated", grants=[], admitted=False, scenarios=output)


if __name__ == "__main__":
    print(json.dumps(stress(), sort_keys=True, allow_nan=False, indent=2))
