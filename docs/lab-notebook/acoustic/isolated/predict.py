"""Off-graph, parameter-free binary mixing estimates from pure-component controls."""
from itertools import combinations
from math import fsum, isclose, sqrt
from pathlib import Path
import hashlib
import json
import runpy

if not __debug__:
    raise RuntimeError("Run with assertions enabled")
mix = runpy.run_path("src/mixing.py")
dot = mix["dot"]
optics = runpy.run_path("transfer.py")["optics"]


def predict(cards, first):
    x = [first, 1-first]
    mix["simplex"](x)
    rho, n, c, mass = ([a[k] for a in cards] for k in ("rho", "n", "c", "molar_mass"))
    assert len(cards) == 2 and min(*rho, *c, *mass) > 0 and min(n) > 1
    w = [v*m/dot(x, mass) for v, m in zip(x, mass, strict=True)]
    density = optics(w, rho, None)["additive"]
    indices = optics(w, rho, n)
    phi = [f*density/d for f, d in zip(w, rho, strict=True)]
    mix["simplex"](phi)
    beta = [1/(d*u*u) for d, u in zip(rho, c, strict=True)]
    assert isclose(dot(phi, rho), density, rel_tol=1e-12)
    return {
        "rho": dict(additive=density, mole=dot(x, rho), mass=dot(w, rho)),
        "n": dict(LL=indices["LL"], volume=indices["volume"], mole=dot(x, n)),
        "c": dict(Wood=1/sqrt(density*dot(phi, beta)),
                  Nomoto=dot(phi, [u**(1/3) for u in c])**3,
                  volume=dot(phi, c), mole=dot(x, c)),
    }


def checked(row):
    assert set(row) == {"T", "x", "p", "pair", "cards", "locators"}
    assert all(set(a) == {"name", "molar_mass", "identity", "n", "c", "rho"} for a in row["cards"])
    cards, x = row["cards"], row["x"]
    forward = predict(cards, x)
    reverse = predict(cards[::-1], 1-x)
    for k in forward:
        for method, y in forward[k].items():
            assert isclose(y, reverse[k][method], rel_tol=1e-12)
    for i, card in enumerate(cards):
        for k, models in predict(cards, 1-i).items():
            assert all(isclose(y, card[k], rel_tol=1e-12) for y in models.values())
    return forward


def search(data, forecasts):
    # Group exact compositions into trajectories. Compare only distinct binaries.
    groups = {}
    for doc in data:
        for index, row in enumerate(doc["rows"]):
            if any(c["name"] == "methanol" for c in row["cards"]):
                continue
            key = (doc["doi"], tuple(row["pair"]), row["x"])
            series = groups.setdefault(key, {})
            assert row["T"] not in series
            series[row["T"]] = [doc["doi"], index]
    pool = []
    for (a, left), (b, right) in combinations(groups.items(), 2):
        if a[:2] == b[:2] or left.keys() != right.keys():
            continue
        states = [[left[t], right[t]] for t in sorted(left)]
        gaps, contrasts = [], []
        for (d, i), (e, j) in states:
            p, q = forecasts[d][i], forecasts[e][j]
            gaps.extend(abs(p["n"][m]-q["n"][m]) for m in ("LL", "volume"))
            contrasts.extend(p["c"][m]-q["c"][m] for m in ("Wood", "Nomoto"))
        orientation = 1 if fsum(contrasts) >= 0 else -1
        if orientation < 0:
            states = [pair[::-1] for pair in states]
        pool.append(dict(fast_slow=states, worst_index=max(gaps),
                         least_speed=min(orientation*v for v in contrasts)))
    return pool


if __name__ == "__main__":
    raw = Path("inputs/pure.json").read_bytes()
    data = json.loads(raw)
    forecasts = {d["doi"]: [checked(row) for row in d["rows"]] for d in data}
    assert list(map(len, forecasts.values())) == [38, 38, 38, 38, 37, 148]
    pool = search(data, forecasts)
    selected = {}
    for count in (1, 4):
        eligible = [p for p in pool if len(p["fast_slow"]) == count and p["worst_index"] <= .001]
        selected[str(count)] = dict(candidates=len(eligible), best=max(
            eligible, key=lambda p: (p["least_speed"], -p["worst_index"])))
    output = dict(colour="Estimated", admitted=False, grants=[], inputs_sha256=hashlib.sha256(raw).hexdigest(),
                  sources={d["doi"]: d["sha256"] for d in data}, rows=forecasts, design=selected)
    print(selected)
    with Path("predictions.json").open("x") as f:
        json.dump(output, f, sort_keys=True, allow_nan=False, separators=(",", ":"))
