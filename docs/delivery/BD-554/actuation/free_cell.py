"""Q180–183. Force-free crystals compared with the uniaxially adjusted, clamped CN material."""
from itertools import product
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.optimize import brentq

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
fc = ev["model"]("free_crystal")
cr, st, pr, ps, check, SIZES, MODELS = (fc[k] for k in ("cr", "st", "pr", "ps", "check", "SIZES", "MODELS"))


def refusal(error):
    return dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                next="Check local curvature, extend the permitted cell family and resolve any unstable mode.")


def constrained(item, root, code, choice, size):
    """Follow the original supported branch to the first positive curvature zero in q."""
    strip = st["array"](root, code)
    initial = pr["system"](item, root, strip, "buffered", choice, size)
    seed = pr["equilibrium"](initial)[0]
    samples = {}
    weight = .5*root["case"]["v"]*ps["KTA"]/root["body"]["volume"]
    def pressure(q):
        if q not in samples:
            prior = seed if not samples else samples[min(samples, key=lambda a: abs(q-a))][1]
            sys0 = fc["place"](initial, cr["basis"](root, strip, q))
            pose, _, point, _ = pr["equilibrium"](sys0, prior)
            slope = np.sum(fc["virial"](sys0, point)*fc["AXIS"])*weight
            check(fc["torque_error"](sys0, pose, point) < 1.e-6, "inconsistent torque and lattice force")
            samples[q] = slope, pose, point["y"]
        return samples[q][0]
    start = pressure(0.)
    check(start < 0., "nonnegative starting pressure")
    for j in range(1, 10):
        if pressure(j*.005) >= 0.:
            break
    else:
        raise ValueError("no supported cell root on the search interval")
    q = brentq(pressure, (j-1)*.005, j*.005, xtol=1.e-12)
    err = pressure(q)
    pose = samples[q][1]
    c, d = [(pressure(q+h)-pressure(q-h))/(2.*h) for h in (1.e-5, .5e-5)]
    check(abs(err) < 1.e-5 and d > 0. and abs(d-c) < .01, "inconclusive q equilibrium")
    alt = pr["system"](item, root, strip, "buffered", 1-choice, size, q)
    other, _, point, _ = pr["equilibrium"](alt, pose)
    opposite = np.sum(fc["virial"](alt, point)*fc["AXIS"])*weight
    ratio = cr["nearest"](initial["x"]@pose[0].T, root["body"]["radii"], alt["cell"])
    check(max(np.linalg.norm(t[1][0]-pose[0]) for t in samples.values()) < .25,
          "possible orientation jump near root")
    return dict(q=q, curvature=d, initial=start, other=opposite, force_error=err,
                tilt=np.rad2deg(np.arccos(pose[0][0, 0])), contact=ratio, energy=samples[q][2],
                other_tilt=np.rad2deg(np.arccos(other[0][0, 0])))


def free(item, root, code, choice, size, modes):
    sys0 = pr["system"](item, root, st["array"](root, code), "buffered", choice, size, hold=0.)
    equilibrium, point, h, data = fc["uniform_search"](sys0)
    ratio = root["body"]["volume"]/data["volume"]
    cell = equilibrium["cell"]
    report = dict(**data, density=1200.*ratio, v_limit=.9375*ratio,
                  contact=cr["nearest"](sys0["x"], root["body"]["radii"], cell),
                  stiffness=fc["axial_cost"](cell, h, point, equilibrium))
    if modes:
        table = fc["perturbations"](equilibrium, point)
        report.update(waves=table, stable=all(t["minimum"] > 0. for t in table.values()))
    return report


def calculate(item, root, code, choice):
    entry = dict(code=code, model=MODELS[choice])
    for label, size in zip(("coarse", "fine"), SIZES, strict=True):
        work = {}
        if code.startswith("A"):
            try:
                work["supported"] = constrained(item, root, code, choice, size)
            except (ValueError, ArithmeticError, np.linalg.LinAlgError) as error:
                work["fixed_failure"] = refusal(error)
        try:
            work["free"] = free(item, root, code, choice, size, label == "fine")
        except (ValueError, ArithmeticError, np.linalg.LinAlgError) as error:
            work["failure"] = refusal(error)
        entry[label] = work
    return entry


def score(rows):
    loaded = [t["fine"]["supported"] for t in rows if "supported" in t["fine"]]
    good = [t for t in rows if "free" in t["fine"]]
    free = [t["fine"]["free"] for t in good]
    energies = [[round(t["fine"]["free"]["final"], 3) for t in good if t["model"] == name] for name in MODELS]
    any_fixed, any_free = bool(loaded), bool(free)
    q180 = dict(root=len(loaded) == 4, strain=any_fixed and all(t["q"] > .5*np.log1p(.01) for t in loaded),
                common=any_fixed and all(abs(t["other"]) > .5 for t in loaded),
                tilt=any_fixed and all(t["tilt"] < 3. for t in loaded),
                overlap=any(t["contact"]["ratio"] < .97 for t in loaded))
    q181 = dict(found=len(free) >= 6, volume=any(abs(t["volume"]/t["initial_volume"]-1.) > .05 for t in free),
                low=any(t["density"] < 900. for t in free), decrease=any(t["decrease"] > 2. for t in free),
                repeated=all(len(g) >= 3 and len(set(g)) < 4 for g in energies))
    q182 = dict(negative=any(not t["stable"] for t in free), positive=any(t["stable"] for t in free),
                soft=any(z["minimum"] < -1. for t in free for z in t["waves"].values()),
                dense=any(t["v_limit"] >= .7 for t in free), space=any(t["v_limit"] < .7 for t in free))
    costs = [t["stiffness"] for t in free]
    q183 = dict(tilt=any(c["tilt"] > 2. for c in costs),
                stiff=any_free and all(c["rotated"] > 1000. for c in costs),
                rotation=any(c["rotated"] < .8*c["fixed"] for c in costs),
                release=any(c["free"] < .8*c["rotated"] for c in costs),
                still=any_free and all(c["free"] > 100. for c in costs))
    return [q180, q181, q182, q183]


def study():
    item = cr["fill"]["selected"]()
    root = st["build"](item)
    rows = [calculate(item, root, code, choice) for code, choice in product(st["CODES"], (0, 1))]
    a, b, c, d = score(rows)
    return ev["report"]("free-cell", fc["INPUTS"], Q180=dict(score=a), Q181=dict(score=b, rows=rows),
                        Q182=dict(score=c), Q183=dict(score=d))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "free_cell.json"))
