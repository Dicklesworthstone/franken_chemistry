"""Estimate a third liquid for equally spaced transit times at similar acoustic impedance."""
from hashlib import sha256
from math import fsum
from pathlib import Path
import json
import runpy

calc = runpy.run_path("transfer_predict.py")
raw = Path("transfer_predictions.json").read_bytes()
pred = json.loads(raw)
inputs = Path("inputs/transfer.json").read_bytes()
assert sha256(inputs).hexdigest() == pred["inputs_sha256"]
doc = json.loads(inputs)[0]
study = pred["studies"][doc["doi"]]
fast, slow = [doc["rows"][i] for i in study["design"]["best"]["fast_slow"]]
cards = fast["cards"] + slow["cards"]
assert len(set(c["identity"] for c in cards)) == 4
mass = [c["molar_mass"] for c in cards]


def feed(row):
    x = row["x"]
    w = [a*c["molar_mass"] for a, c in zip([x, 1-x], row["cards"], strict=True)]
    return [v/fsum(w) for v in w]


def blend(w_fast):
    weights = [v*w_fast for v in feed(fast)] + [v*(1-w_fast) for v in feed(slow)]
    moles = [v/m for v, m in zip(weights, mass, strict=True)]
    state = calc["acoustic"](cards, [v/fsum(moles) for v in moles])
    return dict(fast_mass=w_fast, composition_mass=dict(zip([c["name"] for c in cards], weights, strict=True)),
                density=state["rho"]["additive"], speed=state["c"],
                Z={k: v*state["rho"]["additive"] for k, v in state["c"].items()},
                delay_us={k: 1e4/v for k, v in state["c"].items()})


if __name__ == "__main__":
    a, b = blend(1.), blend(0.)
    for row, state in zip(study["design"]["best"]["fast_slow"], (a, b), strict=True):
        calc["check"]({"rho": {"additive": state["density"]}, "c": state["speed"]}, study["rows"][row])
    models = ("volume", "Nomoto")

    def error(candidate):
        return max(abs(candidate["delay_us"][k]-(a["delay_us"][k]+b["delay_us"][k])/2) for k in models)

    mid = min((blend(i/10000) for i in range(1, 10000)), key=error)
    summary = {}
    for k in a["speed"]:
        z = [s["Z"][k] for s in (a, mid, b)]
        t = [s["delay_us"][k] for s in (a, mid, b)]
        summary[k] = dict(span=2*(max(z)-min(z))/(max(z)+min(z)),
                          offset_us=t[1]-(t[0]+t[2])/2, total_us=t[2]-t[0])
    out = dict(colour="Estimated", admitted=False, grants=[], forecast_sha256=sha256(raw).hexdigest(),
               middle=mid, fast=a, slow=b, summary=summary)
    print(mid["fast_mass"], mid["composition_mass"], summary)
    with Path("bridge.json").open("x") as fp:
        json.dump(out, fp, allow_nan=False, sort_keys=True, indent=2)
