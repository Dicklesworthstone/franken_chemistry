"""Compare measured binary stocks with constituent-only estimates on the same ternary rows."""
from pathlib import Path
from hashlib import sha256
import json
import runpy

model = runpy.run_path("transfer_predict.py")


def predict(cards, x):
    y = model["acoustic"](cards, x)
    mass = [c["molar_mass"] for c in cards]
    w = [v*m/model["dot"](x, mass) for v, m in zip(x, mass, strict=True)]
    n = [c["n"] for c in cards]
    result = model["p"]["optics"](w, [c["rho"] for c in cards], n)
    y["n"] = dict(LL=result["LL"], volume=result["volume"], mole=model["dot"](x, n))
    return y


def forecast(r):
    cards, x = r["cards"], r["x"]
    full = predict(cards, x)
    model["check"](full, predict(cards[::-1], x[::-1]))
    feed = model["p"]["predict"]([cards[0], r["feed"]], x[0])
    model["check"](feed, predict([cards[0], r["feed"]], [x[0], 1-x[0]]))
    return dict(pure=full, stock=feed)


if __name__ == "__main__":
    raw = Path("inputs/ternary.json").read_bytes()
    d = json.loads(raw)
    out = dict(colour="Estimated", admitted=False, grants=[], doi=d["doi"], source_sha256=d["sha256"],
               inputs_sha256=sha256(raw).hexdigest(), rows=[forecast(r) for r in d["rows"]])
    with Path("ternary_predictions.json").open("x") as fp:
        json.dump(out, fp, sort_keys=True, allow_nan=False, separators=(",", ":"))
