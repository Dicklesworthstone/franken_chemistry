"""Q174–175. Let each supported uniform mode relax before evaluating the cost of the constrained strain."""
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
wv = ev["model"]("waves")
pr, cr, st, check, ps, SIZES, MODELS = (wv[k] for k in ("pr", "cr", "st", "check", "ps", "SIZES", "MODELS"))
INPUTS = [*wv["INPUTS"], "waves.json"]
SLIP = (0., 1.e13)


def point_at(sys0, pose):
    pose, _, result, count = pr["equilibrium"](sys0, pose)
    return dict(y=result["y"], g=result["g"], h=pr["uniform"](sys0, result), pose=pose, steps=count)


def jet(factory, pose, q, h=.0004):
    """Two five-point derivative stencils. Compare the implicit response to direct relaxation."""
    base = point_at(factory(q), pose)
    centre = base["pose"]
    raw = {0: (base["y"], base["g"], base["y"])}
    for k in (-4, -2, -1, 1, 2, 4):
        sys0 = factory(q+.5*h*k)
        trial = pr["evaluate"](sys0, centre)
        moved = point_at(sys0, centre)
        raw[k] = trial["y"], trial["g"], moved["y"]
    def derivatives(idx, step):
        return ps["five"]([raw[i*step][idx] for i in range(-2, 3)], h*step/2.)
    evidence = []
    for factor in (2, 1):
        fixed = derivatives(0, factor)
        slope = derivatives(1, factor)[1]
        soft = slope@np.linalg.solve(base["h"], slope)
        free = derivatives(2, factor)
        evidence.append([fixed[1], fixed[2], soft, free[1], free[2]])
    fine = np.array(evidence[1])
    error = np.max(abs(fine-evidence[0]))
    stationary = max(abs(fine[0]-fine[3]), abs(fine[1]-fine[2]-fine[4]))
    check(fine[2] >= 0. and stationary < .01 and error < .01, "unresolved relaxed strain derivative")
    return dict(fixed=fine[1], lost=fine[2], slope=fine[0], curvature=fine[1]-fine[2],
                spacing=error, schur=stationary, lowest=np.linalg.eigvalsh(base["h"])[0],
                vector=centre[0][:, 0].tolist(), potential=base["y"])


def mechanical(qjet, first, weight, g, case):
    slope = weight*(qjet["slope"]-first["slope"])
    curvature = weight*qjet["curvature"]
    dq = g/(1.+g*g)
    d2q = (1.-g*g)/(1.+g*g)**2
    adjustment = slope*dq
    tangent = curvature*dq*dq+slope*d2q
    terms = [st["pv"]["mechanics"](g, case, k) for k in SLIP]
    return dict(gamma=g, weighted_T=weight*qjet["slope"], weighted_C=curvature,
                fixed_C=qjet["fixed"]*weight, lost_C=weight*qjet["lost"], stress_kPa=1000.*adjustment,
                tangent_MPa=tangent, balanced=[z[2]+tangent for z in terms],
                unbalanced=[z[2]+tangent+weight*first["slope"]*d2q for z in terms],
                mechanical=[z[1]+adjustment for z in terms])


def diagnostic(unit, case, row):
    """At the negative branch of this |γ| evaluate the available stress at 0 and 50 V."""
    reg = st["reg"]
    g = -row["gamma"]
    (p, slope, _), (cap, delta, _), info = reg["material"](unit, g, case["phi"])
    tests = []
    for rail in (0., 50.):
        field = (rail/reg["H"]-reg["Z"]*p)/(1.+reg["Z"]*cap)
        d = p+cap*field
        lateral = reg["lateral"](info, field)
        check(abs(rail-reg["H"]*(field+reg["Z"]*d)) < 1.e-7, "electrode balance mismatch")
        tests.append(dict(volts=rail, active=field, peak=np.max(np.hypot(lateral, field)),
                          passive_V=reg["H"]*reg["Z"]*d,
                          compression_kPa=[1000.*(s+slope*field+.5*delta*field**2) for s in row["mechanical"]]))
    return tests


def calculate(item, root, row):
    code, law, model = [row[k] for k in ("code", "law", "model")]
    strip = st["array"](root, code)
    levels = []
    weight = .5*root["case"]["v"]*ps["KTA"]/root["body"]["volume"]
    i = MODELS.index(model)
    angle = np.arctan2(*root["rotation"][:, 0][::-1])
    unit = st["reg"]["roll"](item["tensor"], angle)[i]
    for size, label in zip(SIZES, ("smaller", "fine"), strict=True):
        pose = np.array(row[label]["turn"]), np.array(row[label]["translation"])
        def factory(q, settings=size):
            return pr["system"](item, root, strip, law, i, settings, q)
        values = []
        for g in ((0., .08, .10) if law == "buffered" else (0.,)):
            stats = jet(factory, pose, .5*np.log1p(g*g))
            if not g:
                check(abs(stats["potential"]-row[label]["energy"]) < 1.e-7, "different relaxed branch")
                start = stats
            t = mechanical(stats, start, weight, g, root["case"])
            values.append(dict(**t, diagnostics=diagnostic(unit, root["case"], t), derivative=stats))
        levels.append(values)
    return dict(code=code, law=law, model=model, stable_2=row["fine"]["stable"], coarse=levels[0], fine=levels[1])


def questions(rows, name):
    simple = [t[name][0] for t in rows if t["law"] == "lj"]
    shifted = [t[name] for t in rows if t["law"] == "buffered"]
    initial, medium, far = zip(*shifted, strict=True)
    check(len(simple) == len(medium) == 4, "incomplete relaxed cases")
    a = dict(sign=len(set(np.sign(x["weighted_T"]) for x in initial)) == 1,
             large=any(abs(x["weighted_T"]) > 10. for x in initial),
             failed=all(v < 0. or v > 2. for x in initial for v in x["unbalanced"]),
             softened=all(x["lost_C"] >= 0. for x in initial) and max(x["lost_C"] for x in initial) > 50.,
             cost=all(x["weighted_C"] > y["weighted_C"] for x, y in zip(initial, simple, strict=True)))
    diff = [abs(x["fine"][1]["stress_kPa"]-x["coarse"][1]["stress_kPa"]) for x in rows if x["law"] == "buffered"]
    b = dict(stress=max(abs(x["stress_kPa"]) for x in medium) > 50.,
             tangent=max(abs(x["tangent_MPa"]) for x in medium) > 1.,
             negative=min(min(x["balanced"]) for x in far) < 0., cutoff=max(diff) < 5.,
             difference=max(abs(medium[i]["stress_kPa"]-medium[i+2]["stress_kPa"]) for i in range(2)) > 25.)
    return a, b


def study():
    item = cr["fill"]["selected"]()
    root = st["build"](item)
    rows = [calculate(item, root, t) for t in cr["load"]("neighborhood.json")["Q168"]["rows"]
            if t["code"].startswith("A")]
    a, b = questions(rows, "fine")
    earlier = questions(rows, "coarse")
    return ev["report"]("strain-path", INPUTS, Q174=dict(score=a, rows=rows, cutoff_scores=earlier),
                        Q175=dict(score=b))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "strain_path.json"))
