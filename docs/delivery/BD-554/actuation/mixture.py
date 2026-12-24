"""Q111–113. Series and parallel laminates with normal charge continuity and fixed chemistry."""
from itertools import product
from pathlib import Path
import runpy
import sys

import numpy as np

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
ex = ev["model"]("excursion")
g, cap, check, load = (ex[k] for k in ("g", "cap", "check", "load"))
su = g["su"]
LEVELS = (0., .50, 1.)
MODELS = g["MODELS"]
GRID = np.arange(1001)*.001
Z, H, SHEAR = (ex[k] for k in ("Z", "H", "SHEAR"))
PRESSURE = ex["loading"](0., 1., 1.)[0]-ex["P"]*1.e-6


def response(src, f, i):
    sup = g["observe"](src["systems"][-1], ex["SPRING"]*np.eye(9))
    h, y, work, _, _ = sup
    j = 11+2*i
    unit = src["density"]*g["charge"]
    second = np.array([src["density"]*4184.*su["mean"](work[:2, :2]), unit*su["mean"](y[j:j+2, :2]),
                       3.*g["EPS"]+unit*g["field"]*1.e-6*su["mean"](h[j:j+2, j:j+2]), unit*src["axis"][i]])
    first = g["roles"]["pendant"](src["parent"][i])
    m, e, eps, p = (1.-f)*first+f*second*np.array([1., -1., 1., -1.])
    total = (1.-f)*first[3]+f*second[3]
    check(m > 0. and eps > 0. and total > 0., "nonpositive modulus, permittivity or moment")
    return np.array([[m*1.e-6, -e], [e, eps*1.e6]]), p, total


def population():
    ref = g["read"]()[0]
    q = load("caps.json")
    f = q["Q107"]["fixed"]
    preferred, other = [], []
    for group, name in zip((q["Q105"]["exposed"], q["Q106"]["groups"][0]),
                           ("isomer_scan", "cap_scan"), strict=True):
        fam = load(name+".json")["families"][0]
        for trial, display in zip(fam["rows"], group["rows"], strict=True):
            identity = (trial["seed"], trial["trial"]["index"])
            entry = display["cases"][-1]
            check(identity == (display["seed"], display["index"]) and entry["k"] == 500.,
                  "different structure or contact")
            src = cap["make"](trial, fam["record"], ref)
            ok = entry["core_rad"] <= .3 and entry["contact_A"] <= 1.
            row = dict(identity=identity, eligible=ok)
            for i, model in enumerate(MODELS):
                matrix, p, total = response(src, f, i)
                port = ex["rails"](0., np.zeros(2), np.array([[1., 1.], [-1., -1.]])*matrix)
                check(abs(port["e"]-entry[model]["e"]) < 1.e-5 and
                      abs(1.e3*port["e"]/port["M"]-entry[model]["d"]) < .001
                      and abs(abs(p)/total-entry[model]["mismatch"]) < 1.e-8, "different linear model")
                row[model] = (matrix, p, total)
            (preferred if identity in ex["SAMPLES"] else other).append(row)
    check(tuple(r["identity"] for r in preferred) == ex["SAMPLES"] and all(r["eligible"] for r in preferred)
          and len(other) == 94, "changed design population")
    return preferred, other


def data(rows, key):
    return tuple(np.array(v) for v in zip(*(r[key] for r in rows), strict=True))


def laminate(matrices, weights, stack):
    """Return maps from average strain and active field to stress and normal displacement."""
    check(weights.ndim == 2 and weights.shape[1] == len(matrices) and np.min(weights) >= 0.
          and np.max(abs(weights.sum(axis=1)-1.)) < 1.e-9, "incompatible laminate weights")
    coefficients = np.linalg.inv(matrices) if stack else matrices
    response = np.einsum("bn,nij->bij", weights, coefficients)
    if stack:
        response = np.linalg.inv(response)
    check(np.max(abs(response[:, 0, 1]+response[:, 1, 0])) < 1.e-10
          and np.min(response.diagonal(axis1=1, axis2=2)) > 0., "nonreciprocal effective law")
    return response


def direct(matrix, weights, extra):
    """Individual gamma_i, E_i and a common D with equal stress and prescribed net strain."""
    n = len(matrix)
    system = np.zeros((2*n+1, 2*n+1))
    rhs = np.zeros(2*n+1)
    for i, (a, w) in enumerate(zip(matrix, weights, strict=True)):
        system[2*i:2*i+2, 2*i:2*i+2] = a
        system[2*i+1, -1] = -1.
        system[-1, 2*i] = w
        rhs[2*i] = -PRESSURE-extra*SHEAR
    rhs[-1] = SHEAR
    sol = np.linalg.solve(system, rhs)
    check(np.max(abs(system@sol-rhs)) < 1.e-8, "layer solve residual")
    return sol[:-1].reshape(n, 2), sol[-1]


def field(matrix, weights, stack, extra):
    check(extra in LEVELS and np.all(matrix[:, 0, 0] > 0.) and np.all(matrix[:, 1, 1] > 0.),
          "unknown passive cost or unstable constituent")
    response = laminate(matrix, weights, stack)
    m, e, eps = response[:, 0, 0], response[:, 1, 0], response[:, 1, 1]
    check(min(abs(e)) > 1.e-8, "vanishing slope or unresolved reversal")
    active = (m*SHEAR+PRESSURE+extra*SHEAR)/e
    displacement = eps*active+e*SHEAR
    terminal = (active+Z*displacement)*H*1.e6
    if stack:
        average = np.column_stack((np.full_like(active, -PRESSURE-extra*SHEAR), displacement))
        local = np.einsum("nij,bj->bni", np.linalg.inv(matrix), average)
        stress = np.einsum("nij,bnj->bni", matrix, local)
        intent = np.column_stack([np.full_like(active, SHEAR), active])
        check(np.max(abs(stress-average[:, None, :])) < 1.e-7 and
              np.max(abs(np.einsum("bn,bni->bi", weights, local)-intent)) < 1.e-7,
              "broken stress or charge boundary")
        for j in (0, len(weights)//2, len(weights)-1):
            point, charge = direct(matrix, weights[j], extra)
            check(max(abs(point-local[j]).ravel()) < 1.e-6 and abs(charge-displacement[j]) < 1.e-10,
                  "independent inverse-layer calculation disagrees")
        maxima = np.max(np.where(weights[:, :, None] > 0., abs(local), 0.), axis=1)
        gamma, peak = maxima.T
    else:
        gamma, peak = np.full_like(active, SHEAR), abs(active)
    budget = (e*(50./(H*1.e6)-Z*e*SHEAR)/(1.+Z*eps)-PRESSURE)/SHEAR-m
    return dict(voltage=terminal, max_field=peak, max_shear=gamma, margin=budget,
                e=e*1.e3/(1.+Z*eps), M=m+Z*e*e/(1.+Z*eps), charge=displacement)


def rows_at(answers, i):
    return {m: {k: v[i] for k, v in r.items()} for m, r in answers.items()}


def series(chosen, rest, stacked, extra=0.):
    weights = np.column_stack([GRID/len(chosen)]*len(chosen)+[(1.-GRID)/len(rest)]*len(rest))
    answers, passes, both = {}, {}, np.ones_like(GRID, bool)
    acceptable, balance = both.copy(), both.copy()
    def first(mask):
        return GRID[np.flatnonzero(mask)[0]] if mask.any() else None
    for model in MODELS:
        a, p, tot = data(chosen+rest, model)
        q = field(a, weights, stacked, extra)
        q["imbalance"] = abs(weights@p)/(weights@tot)
        answers[model] = q
        ok = (q["voltage"] > 0.) & (q["voltage"] <= 50.)
        passes[model] = first(ok)
        both &= ok
        acceptable &= (q["max_shear"] <= .05) & (q["max_field"] <= 10.)
        balance &= q["imbalance"] <= .05
    j = int(np.flatnonzero(both)[0]) if both.any() else None
    indices = [0, 250, 500, 750, 900, 950, 970, 980, 990, 995, 999, 1000]
    points = [dict(r=GRID[i], **rows_at(answers, i)) for i in indices]
    return dict(extra=extra, first=passes, joint=first(both), local=first(both & acceptable),
                rest=first(both & balance), complete=first(both & balance & acceptable),
                at98=first(both & balance & (GRID >= .98)), rows=points,
                at_joint=None if j is None else rows_at(answers, j))


def study():
    chosen, all_rest = population()
    rest = [r for r in all_rest if r["eligible"]]
    side, stack = [[series(chosen, rest, order, val) for val in LEVELS] for order in (False, True)]
    full, full_stack = (series(chosen, all_rest, order) for order in (False, True))
    a, b = side[0], stack[0]
    check(all(v["joint"] is not None for v in (a, b, full)), "no reference voltage pass")
    def endpoint(r, m):
        return r["rows"][-1][m]["margin"]
    single = []
    for row in chosen:
        example = {}
        for name in MODELS:
            coeff = data([row], name)[0]
            example[name] = field(coeff, np.ones((1, 1)), False, 0.)["margin"][0]
        single.append(example)
    s1 = dict(start=all(a["rows"][0][m]["voltage"] > 50. for m in MODELS),
              individual=min(a["first"].values()) >= .9, joint=a["joint"] > .97,
              alternate=a["first"]["alternate"] > a["first"]["mmff"], rest=a["at98"] is not None,
              more=abs(full["joint"]-a["joint"]) >= .005-1.e-10)
    s2 = dict(share=b["joint"] < a["joint"], reduced=b["joint"] <= .8, nonzero=b["joint"] > 0.,
              strain=any(t["max_shear"] > .05 for t in b["at_joint"].values()),
              field=any(t["max_field"] >= 1.20*t["voltage"]/(H*1.e6) for t in b["at_joint"].values()),
              local=b["local"] is None or b["local"] > .9)
    s3 = dict(primary=min(w["mmff"] for w in single) > 3., alternate=max(w["alternate"] for w in single) < 1.2,
              joint=max(min(endpoint(r, m) for m in MODELS) for r in (a,b)) < 1.,
              difference=all(abs(endpoint(a,m)-endpoint(b,m)) < .1 for m in MODELS),
              extra=side[1]["joint"] is not None and side[1]["joint"] > .98,
              negative=side[2]["joint"] is None and stack[2]["joint"] is None)
    return ev["report"]("mixture", ["MIXTURE_FORECAST.md", "excursion.json", *ex["INPUTS"]],
                        Q111=dict(score=s1, eligible=[r["identity"] for r in rest], regular=a, all=full),
                        Q112=dict(score=s2, regular=b, all=full_stack),
                        Q113=dict(score=s3, pure=single, side=side[1:], stack=stack[1:]))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "mixture.json"))
