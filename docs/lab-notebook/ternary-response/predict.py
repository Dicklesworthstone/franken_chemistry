"""Frozen experiment. Only controls, compositions, hashes and row locators enter."""
from math import fsum
from hashlib import sha256
from pathlib import Path
import json
import runpy

if not __debug__:
    raise RuntimeError("Assertions must be enabled")
kernel = runpy.run_path("ternary_response.py")
Liquid, Ternary = kernel["LiquidResponse"], kernel["TernaryResponse"]


def size_weighted(model, x):
    # Project on the same binary ratio but scale the pair term by one volume and
    # one mole share of the pair. This remains exact on each binary edge.
    q = {k: fsum(x[i]*model.q[i][k] for i in model.ids) for k in model.fields}
    volume = q["rho"]
    for (i, j), curve in model.curves.items():
        total = x[i]+x[j]
        fraction = x[i]/total
        delta = kernel["base"]["interpolate"](curve, fraction, model.interpolation)
        weight = total*(x[i]*model.q[i]["rho"]+x[j]*model.q[j]["rho"])/volume
        for k in q:
            q[k] += weight*delta[k]
    return kernel["base"]["invert"](kernel["mass"](model, x), q)


def forecast(doc):
    states = [Liquid(**config) for config in doc["models"]]
    ref = states[doc["reference"]]
    model = Ternary(ref, doc["anchors"])
    direct = []
    for a in doc["anchors"]:
        p = ref.estimate(a["x"])
        direct.append({k: a["observed"][k]-p[k] for k in p})
    rows = []
    for row in doc["rows"]:
        assert set(row) == {"model", "x", "loc"}
        state, x = states[row["model"]], row["x"]
        r = model.report(x, state)
        pair, w = r["binary_only"], r["residual_weights"]
        raw = {k: pair[k]+fsum(v*d[k] for v, d in zip(w, direct, strict=True)) for k in pair}
        rows.append(dict(pair=pair, volume=size_weighted(state, x), raw=raw,
                         ternary={k: r["estimates"][k] for k in pair}))
    return dict(source_sha256=doc["source_sha256"], rows=rows)


if __name__ == "__main__":
    inputs = Path("inputs.json").read_bytes()
    studies = {d["doi"]: forecast(d) for d in json.loads(inputs)}
    assert [len(s["rows"]) for s in studies.values()] == [52, 52, 52, 69, 222]
    with Path("forecasts.json").open("x") as fp:
        json.dump(dict(colour="Estimated", admitted=False, grants=[], studies=studies,
                       inputs_sha256=sha256(inputs).hexdigest()), fp, sort_keys=True, allow_nan=False, separators=(",", ":"))
