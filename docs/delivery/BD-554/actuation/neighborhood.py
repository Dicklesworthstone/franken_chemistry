"""Q168–171. Local orientation and collective stability of the four supported CN interiors."""
from itertools import product
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
pr = ev["model"]("periodic_rigid")
cr, st, ps, KT, check, ZONES, SIZES = (pr[k] for k in ("cr", "st", "ps", "KT", "check", "ZONES", "SIZES"))
MODELS = ("mmff", "alternate")
LAWS = ("lj", "buffered")


def mechanical(x, cell, sys):
    """Independent dispersion energy in a two-site supercell for a wave stiffness check."""
    lo, hi = sys["size"][:2]
    c, d = x
    def energy(p, q, shift):
        r = np.linalg.norm(p[:, None, :]-q[None, :, :]+shift, axis=2)
        i, j = np.nonzero(r < hi)
        values = pr["radial"](r[i, j], sys["s"][i, j], sys["e"][i, j], sys["law"] == "buffered")
        return values[0]@pr["switches"](r[i, j], lo, hi)[0]
    reach = hi+2.*np.max(np.linalg.norm(x-x.mean(axis=(0, 1)), axis=2))
    y = energy(c, d, np.zeros(3))
    for shift in ps["images"](cell, reach):
        y += sum(energy(p, q, shift) for p in x for q in x)
    return y/2.


def supercell(sys, pose, idx, delta):
    """An independent alternating perturbation with two sites per primitive doubled cell."""
    power = np.rint(2.*ZONES[idx]).astype(int)
    pivot = np.flatnonzero(power)[0]
    basis = np.eye(3, dtype=int)
    basis[:, pivot] -= power
    basis[pivot, pivot] = 2
    cell = basis@sys["cell"]
    check(abs(np.linalg.det(basis)-2.) < 1.e-9 and (basis@power % 2 == 0).all(), "bad alternating period")
    xyz, support = [], 0.
    for site, sign in enumerate((1., -1.)):
        turn, translation = pr["apply_turn"](pose, sign*delta)
        x = sys["x"]@turn.T+translation
        w = (x-sys["x"])[sys["idx"]].ravel()
        support += .25*(w@sys["K"]@w)
        xyz.append(x+site*sys["cell"][pivot])
    x = np.asarray(xyz)
    electrical = pr["ew"]["periodic"](x, np.array([sys["q"]]*2), cell, .30, 6.3)
    return support+mechanical(x, cell, sys)+electrical["conducting"]


def verify_mode(sys, pose, point, index):
    h = pr["wave"](sys, point, pr["parts"](sys, point), ZONES[index])
    values, vectors = np.linalg.eigh(h.real)
    vector, step = vectors[:, 0], .001
    trace = [supercell(sys, pose, index, k*vector*step) for k in range(-2, 3)]
    ref = ps["five"](trace, step)
    delta = abs(ref[2]-values[0])
    check(abs(ref[0]-point["y"]) < 1.e-7 and abs(ref[1]) < 1.e-7 and delta < 1.e-4,
          "direct doubled-cell curvature differs")
    return dict(index=index, eigenvalue=values[0], doubled=ref.tolist(), error=delta)


def statistics(sys, point, contact, packed, matrices):
    i, j = contact["pair"]
    a, b = point["jac"][[i, j]]
    v, image = np.array(contact["vector"]), np.array(contact["image"])
    n = v/np.linalg.norm(v)
    inverse = np.linalg.inv(matrices)
    c = inverse.mean(axis=0)
    weights = np.cos(2.*np.pi*(ZONES@image))
    mixed = np.einsum("k,kij->ij", weights, inverse)/len(weights)
    independent = np.linalg.inv(packed["support"])
    single = a@c@a.T+b@c@b.T
    shared = a@mixed@b.T
    cov = single-shared-shared.T
    support = a@independent@a.T+b@independent@b.T
    check(np.min(np.linalg.eigvalsh(cov)) > 0., "undetermined relative motion")
    pressure = cr["sphere"](v, contact["radius"], cov, 96)
    check(abs(pressure-cr["sphere"](v, contact["radius"], cov, 48)) < 1.e-6, "unresolved sphere overlap")
    width, unshared, bare = [np.sqrt(n@u@n) for u in (cov, single, support)]
    return dict(width_A=width, independent_A=bare, unshared_A=unshared, sphere=pressure,
                rotation_rad=np.sqrt(np.linalg.eigvalsh(c[3:, 3:])[-1])/pr["SCALE"])


def trial(sys, root):
    pose, first, point, iterations = pr["equilibrium"](sys)
    turn, move = pose
    packed = pr["parts"](sys, point)
    matrices = np.stack([pr["wave"](sys, point, packed, z) for z in ZONES])
    check(np.max(abs(matrices.imag)) < 1.e-7, "complex alternating mode")
    matrices = matrices.real
    eig = np.linalg.eigvalsh(matrices)[:, 0]
    check(eig[0] > 0. and min(abs(eig)) > 1.e-5, "unresolved wave sign")
    contact = cr["nearest"](point["x"], root["body"]["radii"], sys["cell"])
    torque = -first["g"][3:]*pr["SCALE"]
    local = dict(energy_initial=first["y"], torque_vector=torque.tolist(), torque=np.linalg.norm(torque),
                 energy=point["y"], support=point["hold"], release=first["y"]-point["y"],
                 turn=turn.tolist(), translation=move.tolist(), residual=np.linalg.norm(point["g"]),
                 steps=iterations, tilt=np.rad2deg(np.arccos(np.clip(turn[0, 0], -1., 1.))),
                 loss=1.-turn[0, 0], contact=contact, lowest=eig.tolist(), stable=min(eig) > 0.)
    if local["stable"]:
        local["thermal"] = statistics(sys, point, contact, packed, matrices)
    else:
        local["failure"] = dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason="negative alternating curvature",
                                next="Allow a larger cell and re-establish a local minimum before estimating widths.")
    return local, pose, point


def matching(a, b):
    return all(bool(x > 0.) == bool(y > 0.) for x, y in zip(a["lowest"], b["lowest"], strict=True))


def calculate(item, root, code, law, charge):
    levels = []
    for size in SIZES:
        sys0 = pr["system"](item, root, st["array"](root, code), law, charge, size)
        data, pose, point = trial(sys0, root)
        levels.append(data)
    a, b = levels
    delta = dict(eigen=max(abs(np.array(a["lowest"])-b["lowest"])), tilt=abs(a["tilt"]-b["tilt"]),
                 energy=abs(a["energy"]-b["energy"]), same_signs=matching(a, b))
    result = dict(code=code, law=law, model=MODELS[charge], smaller=a, fine=b, change=delta)
    if code == "A43" and charge == 0:
        result["direct"] = verify_mode(sys0, pose, point, int(np.argmin(b["lowest"][1:]))+1)
    return result


def angle(x, y):
    u, v = (np.asarray(t["torque_vector"]) for t in (x, y))
    return np.rad2deg(np.arccos(np.clip((u@v)/(x["torque"]*y["torque"]), -1., 1.)))


def questions(data):
    terms = [t["buffered"] for t in data]
    cases = [s[v] for s in data for v in LAWS]
    pairs = [(t["lj"], t["buffered"]) for t in data]
    stable = [t for t in cases if t["stable"]]
    good = [t["thermal"] for t in stable]
    q168 = dict(torque=min(t["torque"] for t in cases) > 1.,
                energy=sum(abs(a["energy_initial"]-b["energy_initial"]) > 3. for a, b in pairs) >= 6,
                reversed=max(angle(a, b) for a, b in pairs) > 45., binding=max(x["energy_initial"] for x in cases) < 0.,
                denser=all(data[2+k][law]["energy_initial"] < data[k][law]["energy_initial"]
                           for k in (0, 1) for law in LAWS))
    q169 = dict(minima=len(cases) == 16 and all(t["lowest"][0] > 0. for t in cases),
                tilt=sum(x["tilt"] > 2. for x in cases) >= 8,
                overlap=sum(x["contact"]["ratio"] < 1. for x in cases) >= 10,
                release=sum(x["release"] > 1. for x in cases) >= 4, projection=all(x["loss"] <= .05 for x in cases))
    q170 = dict(broken=len(stable) < 16, both=any(t["stable"] for t in terms) and any(a["stable"] for a, _ in pairs),
                away=sum(min(t["lowest"][1:]) < t["lowest"][0] for t in cases) >= 12,
                different=any(a["stable"] != b["stable"] for a, b in pairs),
                soft=any(min(t["lowest"]) < .5*t["lowest"][0] for t in stable))
    q171 = dict(count=len(stable) >= 4, tighter=bool(good) and all(t["width_A"] < t["independent_A"] for t in good),
                correlated=any(abs(t["width_A"]/t["unshared_A"]-1.) > .10 for t in good),
                conflict=any(t["sphere"] > .4 for t in good),
                far=bool(stable) and not any(t["thermal"]["width_A"] < .5*t["contact"]["gap_A"] for t in stable))
    return [q168, q169, q170, q171]


def study():
    item = cr["fill"]["selected"]()
    root = st["build"](item)
    rows, by_size = [], [[], []]
    for code, q in product(st["CODES"], range(2)):
        trials = [calculate(item, root, code, law, q) for law in LAWS]
        for level, group in zip(("smaller", "fine"), by_size, strict=True):
            group.append({t["law"]: t[level] for t in trials})
        rows.extend(trials)
    a, b = (questions(t) for t in by_size)
    changes = [f"Q{i}.{k}" for i, (u, v) in enumerate(zip(a, b, strict=True), 168) for k in u if u[k] != v[k]]
    return ev["report"]("neighborhood", pr["INPUTS"],
                        Q168=dict(score=b[0], rows=rows, radial_error=pr["buffered_pairs"](root)[2].tolist(),
                                  zones=ZONES.tolist(), coarse_scores=a, changed=changes),
                        Q169=dict(score=b[1]), Q170=dict(score=b[2]), Q171=dict(score=b[3]))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "neighborhood.json"))
