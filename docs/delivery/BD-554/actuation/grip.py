"""Q121–123. Weaken a split bond without changing the assigned molecular population."""
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
tr = ev["model"]("tripods")
fa, check, K, MODELS, load = (tr[k] for k in ("fa", "check", "K", "MODELS", "load"))
STRENGTH = (10, 20, 30, 40, 50, 60, 75, 100, 150, 200, 300, 500)
ALPHA = (0., .01, .03, .1, .25, .5, .75, 1.)
F = dict(C3=.4, A3=.4, A2=.4, A1=.4, AA=.45, Near=.52)


def shift(h, k):
    """Change the midpoint spring kI. Check by restoring the previous spring and comparing every port."""
    check(0. < k <= K and h.shape == (26, 26) and np.isfinite(h).all(), "unsupported grip")
    def new(a, delta):
        matrix = np.eye(9)+delta*a[:9, :9]
        check(np.linalg.eigvalsh(matrix)[0] > 1.e-4, "unresolved loss of rigidity")
        return a-delta*a[:, :9]@np.linalg.solve(matrix, a[:9])
    weak = new(h, k-K)
    check(np.max(abs(new(weak, K-k)-h)) < 1.e-7 and np.linalg.eigvalsh(weak-h)[0] > -1.e-7,
          "stiffness change is active or irreversible")
    return .5*(weak+weak.T)


def solve(b, h, strength, alpha, degrees):
    k = K*(strength/500.)
    m = shift(h, k)
    width = tr["width"](tr["grip"](m, alpha, k)[0])
    rows = [tr["coefficients"](b, m, b["n"], a, alpha=alpha, k=k)[1] for a in degrees]
    return width, np.array(rows)


def budget(a, b, f, extra=0.):
    rows = {}
    for i, model in enumerate(MODELS):
        r = fa["result"](a[i], b[i], f, extra)
        active = (1.-f)*a[i]+f*b[i, :4]*np.array([1., -1., 1., -1.])
        m, e, eps = active[:3]
        field = (fa["PRESSURE"]+(m*1.e-6+extra)*fa["SHEAR"])/e
        charge = e*fa["SHEAR"]+eps*1.e6*field
        voltage = fa["H"]*1.e6*(field+fa["Z"]*charge)
        check(e > 0. and abs(field-r["field"]) < 1.e-7 and abs(voltage-r["voltage"]) < 1.e-6,
              "charge and stress do not close")
        head = min(10., (50./(fa["H"]*1.e6)-fa["Z"]*e*fa["SHEAR"])/(1.+fa["Z"]*eps*1.e6))
        spare = (head-field)*e/fa["SHEAR"]
        ok = 0. < voltage <= 50. and abs(field) <= 10. and r["imbalance"] <= .05 and abs(fa["SHEAR"]) <= .05
        rows[model] = dict(**r, spare=spare, ok=ok)
    return dict(**rows, passes=all(rows[m]["ok"] for m in MODELS), spare=min(rows[m]["spare"] for m in MODELS))


def bodies(grp):
    return [(tr["geometry"](grp, t), tuple(tr["recover"](r) for r in t["grids"]))
            for t in grp["rows"] if "failure" not in t]


def evaluate(first, f, population, strength, alpha, *, compare=True):
    widths, records = [], []
    angles = (0., 2.) if compare else (0.,)
    delta = np.zeros(4)
    for b, grids in population:
        (rough, a), (fine, z) = [solve(b, h, strength, alpha, angles) for h in grids]
        error = abs(a-z)
        delta = np.maximum(delta, np.r_[max(abs(rough-fine)), np.max(error[:, :, :3], axis=(0, 1))])
        flags = []
        for width, c in ((rough, a), (fine, z)):
            flags.append([fa["four"](fa["result"](first[i], c[0, i], f), width[0], width[-1]) for i in range(2)])
        check(flags[0] == flags[1] and (rough[0] <= .30 and rough[-1] <= 1.) == (fine[0] <= .30 and fine[-1] <= 1.),
              "motion screen is sensitive to numerical spacing")
        widths.append(fine)
        records.append(z)
    check(np.all(delta < [.002, 1.e4, .00002, 1.e-12]), "unresolved response")
    coeff = np.array(records)
    rms, _, grip = np.array(widths).T
    motion = 0
    for w, x in zip(widths, coeff, strict=True):
        motion += all(fa["four"](fa["result"](first[i], x[0, i], f), w[0], w[2]) for i in range(2))
    m = coeff.mean(axis=0)
    count = int(np.sum((rms <= .30) & (grip <= 1.)))
    def test(index, extra=0.):
        r = budget(first, m[index], f, extra)
        return dict(**r, complete=count == len(population) and r["passes"])
    return dict(s=strength, alpha=alpha, resolved=len(population), eligible=count, motion=motion,
                median_M_MPa=float(np.median(coeff[:, 0, 0, 0]))*1.e-6, worst_core=max(rms), worst_grip=max(grip),
                max_error=delta.tolist(), exact=test(0), **(dict(two=test(1), extra=test(1, .5)) if compare else {}))


def study():
    first, groups, twist = fa["host"](), {}, {}
    prior = load("tripods.json")["Q117"]["groups"]
    for name, group in tr["families"]():
        population = bodies(group)
        rows = [evaluate(first, F[name], population, s, 1.) for s in STRENGTH]
        check(abs(rows[-1]["median_M_MPa"]-prior[name]["split"]["M"]) < .0001
              and all(a["eligible"] <= b["eligible"] and a["median_M_MPa"] <= b["median_M_MPa"]+.00001
                      for a, b in zip(rows, rows[1:])), "different reference or lost monotonicity")
        groups[name] = dict(attempts=len(group["rows"]), resolved=len(population), fraction=F[name], rows=rows)
        if name in ("A3", "AA"):
            examples = []
            for s in (50, 100, 500):
                table = [evaluate(first, F[name], population, s, alpha, compare=False) for alpha in ALPHA]
                valid = [r["alpha"] for r in table if r["exact"]["complete"]]
                check(all(b["worst_core"] <= a["worst_core"]+1.e-8 and
                          a["median_M_MPa"] <= b["median_M_MPa"]+.00001 for a, b in zip(table, table[1:])),
                      "nonmonotone torque control")
                examples.append(dict(s=s, largest=max(valid) if valid else None, rows=table))
            twist[name] = examples
    def series(k):
        return groups[k]["rows"]
    def at(k, s):
        return series(k)[STRENGTH.index(s)]
    a = at("A3", 50)
    one = dict(thermal=a["eligible"] >= 40, loose=at("A3", 20)["eligible"] == 0,
               cost=a["median_M_MPa"] < 1.2, movement=a["motion"] >= 36, ethyl=at("A1", 50)["motion"] < 12,
               compact=all(r["eligible"] < 12 for r in series("C3")))
    passed = lambda k: any(r["exact"]["complete"] for r in series(k))
    two = dict(any_strength=passed("A3"), tilted=a["two"]["complete"], stiffness=not a["extra"]["complete"],
               vinyl=passed("A2"), other=not (passed("A1") or passed("Near")),
               budget=any(r["two"]["complete"] and r["two"]["spare"] > .2 for r in series("A3")))
    top = twist["A3"][-1]["largest"]
    max_ester = twist["AA"][-1]["largest"]
    angular = twist["A3"][0]["rows"]
    ratio = angular[-1]["exact"]["mmff"]["e"]/angular[0]["exact"]["mmff"]["e"]
    trade = any(v["exact"]["complete"] and w["alpha"] > v["alpha"] and w["worst_core"] < v["worst_core"]
                and max(w["exact"][m]["voltage"] for m in MODELS) > 50. for t in twist["A3"]
                for v in t["rows"] for w in t["rows"])
    three = dict(weak=a["median_M_MPa"] < .15*at("A3", 500)["median_M_MPa"],
                 limit=top is not None and .10 <= top <= .50, tight=max_ester is not None and max_ester < .25,
                 slope=abs(ratio-1.) < .05, ester=any(v["largest"] is not None for v in twist["AA"]),
                 trade=trade)
    return ev["report"]("grip", [*tr["INPUTS"], "tripod_scan.json", "tripods.json", "GRIP_FORECAST.md",
                                 "support_scan.json", "junctions.json", "junction_identities.json", "pins.json",
                                 "coupled.json", "inventory.json", "balance_roles.json"],
                        Q121=dict(score=one, groups=groups), Q122=dict(score=two),
                        Q123=dict(score=three, groups=twist))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "grip.json"))
