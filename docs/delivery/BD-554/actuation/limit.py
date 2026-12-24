"""Q97–98. A sharp mean rotation bound across passive harmonic contact laws."""
from itertools import product
from pathlib import Path
import runpy
import sys

import numpy as np

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
g = ev["model"]("guide")
check, KT, K0, load = (g[k] for k in ("check", "KT", "K0", "load"))
CEILINGS = (100., 300., 500.)
FRACTIONS = tuple(.05*i for i in range(21))
I = np.eye(2)


def positive(a):
    lam, q = np.linalg.eigh(.5*(a+a.T))
    check(lam[0] > 1.e-10, "nonpositive curvature or exhausted thermal budget")
    return (q*np.sqrt(lam))@q.T


def bound(system, ceiling):
    check(ceiling in CEILINGS, "unknown ceiling")
    h, y, work, _, _ = g["observe"](system, ceiling*K0*np.eye(9))
    b, theta, c = work[:2, :2], y[9:11, :2], h[9:11, 9:11]
    u = .30**2/KT*I-c
    root_b, root_u = positive(b), positive(u)
    left, s, right = np.linalg.svd(root_b@root_u)
    increase = root_u@(right.T@left.T)@root_b
    ceiling_gain = .5*(s.sum()-theta.trace())
    check(abs(.5*np.trace(increase-theta)-ceiling_gain) < 1.e-9
          and np.max(abs(increase@np.linalg.solve(b, increase.T)-u)) < 1.e-8, "trace inequality mismatch")
    return dict(b=b, theta=theta, c=c, u=u, delta=increase, gain=ceiling_gain)


def scalar(c):
    """PSD interval in one parameter. The slope of the matrix pencil is its own inverse."""
    zero = np.zeros((2, 2))
    p = np.block([[zero, I], [I, zero]])
    base = np.block([[c["b"], c["theta"].T], [c["theta"], c["u"]]])
    values = np.linalg.eigvals(-p@base)
    roots = sorted(max(0., v.real) for v in values if abs(v.imag) < 1.e-7 and v.real >= -1.e-8)
    pts = [0., *roots]
    def gap(x):
        return np.linalg.eigvalsh(base+x*p)[0]
    admissible = [x for x in pts if gap(x) >= -1.e-9]
    if not admissible:
        check(all(gap((a+b)*.5) < 0 for a, b in zip(pts[:-1], pts[1:], strict=True)), "lost scalar interval")
        return []
    left, right = min(admissible), max(admissible)
    check(gap((left+right)*.5) >= -1.e-9 and gap(right+.0001) < 0.
          and right <= c["gain"]+1.e-7, "scalar interval inconsistent")
    return [left, right]


def margin(system, ceiling, c, spring):
    check(np.linalg.eigvalsh(spring)[-1] <= K0*ceiling+1.e-7, "spring exceeds ceiling")
    h, y, work, _, _ = g["observe"](system, spring)
    diff = y[9:11, :2]-c["theta"]
    gram = np.block([[c["b"]-work[:2, :2], diff.T], [diff, h[9:11, 9:11]-c["c"]]])
    least = np.linalg.eigvalsh(gram)[0]
    check(least >= -1.e-7, "weakening a spring raised the minimum energy")
    return least


def springs(src, other, ceiling):
    rng = np.random.default_rng(src["seed"]+int(ceiling))
    for _ in range(100):
        q = np.linalg.qr(rng.standard_normal((9, 9)))[0]
        stiff = 10.**rng.uniform(-3., 0., 9)
        yield (q*(stiff*K0*ceiling))@q.T
    if ceiling == 500.:
        for x, t in product(g["AXIAL"], g["TRANS"]):
            yield g["local"](src["rot"][:, 0], x, t)
        for a in g["GAINS"]:
            yield g["plane"](src["target"], a, 0., 500.)
        borrowed = g["aims"](src["rot"], g["align"](src["pos"], other["pos"]))
        for lo, hi, plane, a in product((.1, 1., 10.), (100., 500.), (src["target"], borrowed), g["GAINS"]):
            yield g["plane"](plane, a, lo, hi)


def upper(sources):
    seen = load("guide.json")["Q95"]["rows"]
    rows = []
    for src, other in zip(sources, reversed(sources), strict=True):
        sv = np.linalg.svd(src["pos"][:, 1:], compute_uv=False)
        seq = []
        for cap in CEILINGS:
            system = src["systems"][-1]
            c = bound(system, cap)
            stats = [margin(system, cap, c, k) for k in springs(src, other, cap)]
            interval = scalar(c)
            seq.append(dict(cap=cap, samples=len(stats), minimum=min(stats), scalar=interval,
                            maximum=c["gain"], theta=c["theta"].tolist(), delta=c["delta"].tolist(),
                            B=c["b"].tolist(), U=c["u"].tolist()))
            if cap == 500.:
                for r in seen:
                    if r["seed"] == src["seed"]:
                        predicts = bool(interval and interval[0]-1.e-8 <= r["a"] <= interval[1]+1.e-8)
                        check(predicts == (r["core_rad"] <= .3), "scalar thermal pass mismatch")
        rows.append(dict(seed=src["seed"], lengths_A=sv.tolist(), condition=sv[0]/sv[1], limits=seq))
    second = rows[1]["limits"]
    def largest(c):
        return c["scalar"][-1] if c["scalar"] else 0.
    score = dict(projected=rows[0]["condition"] < 10. < rows[1]["condition"],
                 monotone=all(c["minimum"] >= -1.e-7 for row in rows for c in row["limits"]),
                 scalar=all(largest(c) < .05 for c in second),
                 mean=all(r["limits"][-1]["maximum"] > .5 for r in rows),
                 ratio=second[-1]["maximum"] > 5.*largest(second[-1]),
                 interval=all(len([r for r in seen if r["seed"] == src["seed"]]) == 20 for src in sources))
    return dict(score=score, rows=rows)


def spring_matrix(t, gain, cap, low=0.):
    w = t[:, :2]-(t[:, :2]-t[:, 2:])@gain
    q, r = np.linalg.qr(w)
    check(min(abs(r.diagonal())) > 1.e-9 and 0. <= low < cap, "degenerate rotation target")
    return K0*(cap*np.eye(9)+(low-cap)*(q@q.T))


def approach(src, cap, s, c, i):
    gain = s*c["delta"]-c["theta"]
    k = spring_matrix(src["target"], gain, cap)
    h, y, work, _, _ = g["observe"](src["systems"][i], k)
    expected = c["c"]+s*s*c["u"]
    check(np.max(abs(y[9:11, :2]+gain)) < 1.e-6 and np.max(abs(h[9:11, 9:11]-expected)) < 1.e-6,
          "wrong rigid rotation or conditional thermal compliance")
    r = g["measure"](src, k, i, 1.e-6)
    check(all(abs(r[m]["ratio"]+.5*np.trace(gain)) < 1.e-5 for m in g["MODELS"])
          and np.max(abs(work))*4184.*src["density"] < 1., "charge transport or zero work failed")
    return dict(s=s, **r)


def attainment(sources):
    groups = []
    for cap in CEILINGS:
        rows = []
        for src in sources:
            first, second = (bound(system, cap) for system in src["systems"])
            check(abs(first["gain"]-second["gain"]) < .001, "unresolved mean bound")
            for s in FRACTIONS:
                r = approach(src, cap, s, second, -1)
                prev = approach(src, cap, s, first, 0)
                check(abs(prev["contact_A"]-r["contact_A"]) < .002
                      and all(prev[m]["tight"] == r[m]["tight"] for m in g["MODELS"]),
                      "unresolved contact sensitivity")
                rows.append(dict(seed=src["seed"], **r))
        common = {m: [s for s in FRACTIONS if all(r[m]["tight"] for r in rows if r["s"] == s)]
                  for m in g["MODELS"]}
        groups.append(dict(cap=cap, common=common, rows=rows))
    hi = groups[-1]
    score = dict(achieved=all(abs(r["core_rad"]-.3) < 1.e-6 for group in groups
                              for r in group["rows"] if r["s"] == 1.),
                 displacement=all(r["contact_A"] > 1. for r in hi["rows"] if r["s"] == 1.),
                 primary=any(s < 1. for s in hi["common"]["mmff"]),
                 alternate=not hi["common"]["alternate"],
                 low=any(s < 1. for s in groups[0]["common"]["mmff"]),
                 high=any(r["mmff"]["tight"] and abs(r["mmff"]["e"]) > 20. for r in hi["rows"]))
    return dict(score=score, groups=groups)


def study():
    sources = g["read"]()
    return ev["report"]("limit", ["LIMIT_FORECAST.md", "guide.json", "balance_roles.json", "support_scan.json",
                                  "pins.json", "junctions.json", "junction_identities.json"],
                        Q97=upper(sources), Q98=attainment(sources))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "limit.json"))
