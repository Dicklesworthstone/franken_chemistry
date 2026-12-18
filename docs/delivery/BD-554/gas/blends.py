"""Exploratory extension after unmasking. Two composition gradients through one center."""
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import forecast as f
from inputs import check
import score


def mass_table(cards):
    return {k: (m["lo"]+m["hi"])/2000 for k, m in cards["masses"].items()}


def fractions(center, co2, he):
    return dict(CO2=center["CO2"]+co2, He=center["He"]+he, Ar=center["Ar"]-co2-he)


def recipes():
    cards, _, saved = score.load()
    m = mass_table(cards)
    x = saved["design"]["x"]
    result = {"center": x}

    def prop(a, b, name):
        return f.state(fractions(x, a, b), 300., m, p=1e5)[name]

    slopes = {}
    for axis, name in (("speed", "pr"), ("density", "rho")):
        h = 1e-5
        slope = -(prop(h, 0, name)-prop(-h, 0, name))/(prop(0, h, name)-prop(0, -h, name))
        slopes[axis] = slope
        for step in (-1, 1):
            result[axis+str(step)] = fractions(x, .08*step, .08*step*slope)
    return dict(colour="Estimated", grants=[], admitted=False, slopes=slopes,
                recipes={key: dict(x=values, grams_per_mol={i: m[i]*1000*y for i, y in values.items()})
                         for key, values in result.items()})


def differences(speeds):
    ref = speeds["center"]
    offsets = {k: [100*(v[i]/ref[i]-1) for i in (0, 1)] for k, v in speeds.items()}
    screens = {}
    for axis, kept, varied, span in (("speed", 0, 1, 3.), ("density", 1, 0, 1.5)):
        a, b = offsets[axis+"-1"], offsets[axis+"1"]
        screens[axis] = (max(abs(a[kept]), abs(b[kept])) <= .10 and abs(a[varied]-b[varied]) >= span)
    return dict(speeds_and_densities=speeds, shifts_pct=offsets, screens=screens)


def predictions(blends):
    mass = mass_table(score.load()[0])
    result = {}
    for key, row in blends["recipes"].items():
        state = f.state(row["x"], 300., mass, p=1e5)
        result[key] = [state["pr"], state["rho"]]
    return differences(result)


if __name__ == "__main__":
    blends = recipes()
    check(all(min(r["x"].values()) > 0 for r in blends["recipes"].values()), "Infeasible endpoint")
    print(json.dumps(dict(**blends, estimate=predictions(blends)), sort_keys=True, allow_nan=False, indent=2))
