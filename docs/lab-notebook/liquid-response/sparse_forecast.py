"""Hold one absolute molar departure coefficient constant across composition and temperature."""
from hashlib import sha256
from pathlib import Path
import json
import runpy

if not __debug__:
    raise RuntimeError("Assertions must be enabled")
Liquid = runpy.run_path("liquid_response.py")["LiquidResponse"]


def predict(system):
    i, j = system["ids"]
    t0 = system["reference"]
    controls = system["components"]
    anchor = system["anchor"]
    models = {mode: Liquid(t0, 101., controls[str(t0)], [dict(ids=[i, j], samples=[anchor])],
                           interpolation=mode) for mode in ("linear", "reduced")}
    forecasts = []
    for target in system["targets"]:
        assert set(target) == {"t", "x", "loc"}
        t, x = target["t"], target["x"]
        pure = controls[str(t)]
        state = {mode: model.at_temperature(t, pure) for mode, model in models.items()}
        fractions = {i: x, j: 1-x}
        y = {mode: model.estimate(fractions) for mode, model in state.items()}
        y["additive"] = state["linear"].estimate(fractions, "additive")
        a, b = pure[i], pure[j]
        v = x*a["kg_mol"]/a["rho"]
        phi = v/(v+(1-x)*b["kg_mol"]/b["rho"])
        y["nomoto"] = dict(c=(phi*a["c"]**(1/3)+(1-phi)*b["c"]**(1/3))**3)
        for name, w in (("volume", phi), ("mole", x)):
            y[name] = {k: w*a[k]+(1-w)*b[k] for k in ("rho", "n", "c")}
        # Same-point control in raw property coordinates.
        z = anchor["x"]
        p, q = controls[str(t0)][i], controls[str(t0)][j]
        y["direct"] = {k: val + x*(1-x)/(z*(1-z))*(anchor[k]-z*p[k]-(1-z)*q[k])
                       for k, val in y["mole"].items()}
        forecasts.append(y)
    return forecasts


if __name__ == "__main__":
    raw = Path("controls.json").read_bytes()
    studies = {d["doi"]: dict(source_sha256=d["source_sha256"], systems=[predict(s) for s in d["systems"]])
               for d in json.loads(raw)}
    assert sum(len(v) for d in studies.values() for v in d["systems"]) == 702
    with Path("forecast.json").open("x") as fp:
        json.dump(dict(colour="Estimated", admitted=False, grants=[], studies=studies,
                       input_sha256=sha256(raw).hexdigest()), fp, sort_keys=True, allow_nan=False, separators=(",", ":"))
