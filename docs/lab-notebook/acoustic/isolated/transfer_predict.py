"""Same mixing laws. Independent studies and a second formulation task."""
from hashlib import sha256
from itertools import combinations
from math import isclose, sqrt
from pathlib import Path
import json
import runpy

p = runpy.run_path("predict.py")
dot = p["dot"]


def acoustic(cards, first):
    # No optical inputs available on the lactate series. Compute the same laws directly
    # in molar volumes, independently of the mass-fraction implementation.
    x = first if isinstance(first, list) else [first, 1-first]
    assert len(x) == len(cards)
    p["mix"]["simplex"](x)
    m, rho, c = ([a[k] for a in cards] for k in ("molar_mass", "rho", "c"))
    v = [a/b for a, b in zip(m, rho, strict=True)]
    phi = [a*b/dot(x, v) for a, b in zip(x, v, strict=True)]
    w = [a*b/dot(x, m) for a, b in zip(x, m, strict=True)]
    density = p["optics"](w, rho, None)["additive"]
    assert isclose(density, dot(x, m)/dot(x, v), rel_tol=1e-12)
    beta = [1/(r*u**2) for r, u in zip(rho, c, strict=True)]
    return dict(rho=dict(additive=density, mass=dot(w, rho), mole=dot(x, rho)),
                c=dict(volume=dot(phi, c), mole=dot(x, c), Wood=1/sqrt(density*dot(phi, beta)),
                       Nomoto=dot(phi, [s**(1/3) for s in c])**3))


def check(a, b):
    for k, methods in a.items():
        for name, value in methods.items():
            assert isclose(value, b[k][name], rel_tol=1e-12)


def forecast(row):
    x, cards = row["x"], row["cards"]
    y = acoustic(cards, x)
    check(y, acoustic(cards[::-1], 1-x))
    for i, card in enumerate(cards):
        for k, models in acoustic(cards, 1-i).items():
            assert all(isclose(v, card[k], rel_tol=1e-12) for v in models.values())
    if "n" in cards[0]:
        full = p["checked"](row)
        check(y, full)
        return full
    return y


def pick(rows, estimates, optical):
    pool = []
    models = ("Wood", "Nomoto") if optical else ("Nomoto", "volume")
    for i, j in combinations(range(len(rows)), 2):
        if rows[i]["pair"] == rows[j]["pair"]:
            continue
        if any(c["name"] == "methanol" for s in (i, j) for c in rows[s]["cards"]):
            continue
        a, b = estimates[i], estimates[j]
        if optical:
            mismatch = max(abs(a["n"][k]-b["n"][k]) for k in ("LL", "volume"))
        else:
            za, zb = ([s["rho"]["additive"]*s["c"][k] for k in models] for s in (a, b))
            mismatch = max(2*abs(u-v)/(u+v) for u, v in zip(za, zb, strict=True))
        gaps = [a["c"][k]-b["c"][k] for k in models]
        sign = 1 if sum(gaps) >= 0 else -1
        if mismatch <= (.001 if optical else .01):
            pool.append(dict(fast_slow=[i, j][::sign], worst_mismatch=mismatch,
                             least_speed=min(sign*g for g in gaps)))
    return dict(candidates=len(pool), best=max(pool, key=lambda t: (t["least_speed"], -t["worst_mismatch"])))


if __name__ == "__main__":
    raw = Path("inputs/transfer.json").read_bytes()
    docs = json.loads(raw)
    results = {}
    for doc in docs:
        rows = doc["rows"]
        estimates = [forecast(row) for row in rows]
        selection = pick(rows, estimates, "n" in estimates[0])
        results[doc["doi"]] = dict(sha256=doc["sha256"], rows=estimates, design=selection)
        print(doc["doi"], selection, [[(c["name"], round(x, 5)) for c, x in zip(
              rows[i]["cards"], (rows[i]["x"], 1-rows[i]["x"]), strict=True)] for i in selection["best"]["fast_slow"]])
    with Path("transfer_predictions.json").open("x") as fp:
        json.dump(dict(colour="Estimated", admitted=False, grants=[], studies=results,
                       inputs_sha256=sha256(raw).hexdigest()), fp, allow_nan=False, sort_keys=True, separators=(",", ":"))
