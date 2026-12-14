"""Run in isolated/ with only pure and binary values plus target compositions."""
from bisect import bisect_right
from hashlib import sha256
import json
from math import fsum
from pathlib import Path
import runpy

if not __debug__:
    raise RuntimeError("Assertions must be enabled")
Liquid = runpy.run_path("liquid_response.py")["LiquidResponse"]


def direct(model, pairs, x):
    """Same binary information, interpolate departures of the untransformed observables."""
    y = {k: fsum(x[i]*model.pure[i][k] for i in model.ids) for k in model.fields}
    for pair in pairs:
        i, j = pair["ids"]
        total = x[i]+x[j]
        t = x[i]/total
        nodes = [dict(x=0., **model.pure[j]), *pair["samples"], dict(x=1., **model.pure[i])]
        hi = bisect_right([p["x"] for p in nodes], t)
        a, b = nodes[hi-1], nodes[hi]
        f = (t-a["x"])/(b["x"]-a["x"])
        for k in y:
            value = (1-f)*a[k]+f*b[k]
            y[k] += total**2*(value-t*model.pure[i][k]-(1-t)*model.pure[j][k])
    return y


def predict(doc):
    models = [Liquid(**m) for m in doc["models"]]
    forecasts = []
    for row in doc["rows"]:
        assert set(row) == {"model", "x", "loc"}
        index, x = row["model"], row["x"]
        model = models[index]
        y = {k: model.estimate(x, k) for k in ("kohler", "muggianu", "additive")}
        y["direct"] = direct(model, doc["models"][index]["pairs"], x)
        v = {i: x[i]*model.mass[i]/model.pure[i]["rho"] for i in model.ids}
        phi = {i: a/fsum(v.values()) for i, a in v.items()}
        for label, weight in (("mole", x), ("volume", phi)):
            y[label] = {k: fsum(weight[i]*model.pure[i][k] for i in model.ids) for k in model.fields}
        if "c" in model.fields:
            y["nomoto"] = dict(c=fsum(phi[i]*model.pure[i]["c"]**(1/3) for i in model.ids)**3)
        forecasts.append(y)
    return dict(source_sha256=doc["source_sha256"], rows=forecasts)


if __name__ == "__main__":
    raw = Path("controls.json").read_bytes()
    studies = {d["doi"]: predict(d) for d in json.loads(raw)}
    assert [len(s["rows"]) for s in studies.values()] == [138, 144, 55, 44, 55, 185]
    with Path("forecast.json").open("x") as fp:
        json.dump(dict(colour="Estimated", admitted=False, grants=[], studies=studies,
                       input_sha256=sha256(raw).hexdigest()), fp, sort_keys=True, allow_nan=False, separators=(",", ":"))
