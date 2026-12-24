"""Q125–126. Independent Cartesian force balances at a common voltage, including a passive parallel cost."""
import argparse
from concurrent.futures import ProcessPoolExecutor
from functools import lru_cache
import json
import os
from pathlib import Path
import runpy
import sys
from time import monotonic

import numpy as np

D = Path(__file__).resolve().parent
verify = runpy.run_path(str(D/"verify_excursion.py"))
solver, scan = verify["raw"], verify["scan"]
ev = solver["ev"]
cage, face = (ev["model"](s) for s in ("cage", "face_scan"))
K, CHECK, CONTROL, ex = (cage[k] for k in ("K", "check", "CONTROL", "ex"))
KT = cage["fa"]["g"]["KT"]
H = ex["H"]
Z = ex["Z"]


@lru_cache(maxsize=1)
def sample():
    jd, arms, cases = cage["population"]()
    graph = json.loads((D/"tripod_identities.json").read_bytes())["molecules"][1]
    CHECK(graph["name"] == "A3" and graph["id"] == jd["id"], "different molecular assignment")
    return scan["structures"]["graph"](graph), jd, arms, cases


@lru_cache(maxsize=48)
def geometry(i):
    mol, jd, arms, rows = sample()
    r, b = rows[i]
    ff, xyz, residual, owner = face["field_free"](mol, {"geometry": r["xyz"]}, jd)
    idx = np.asarray(arms).ravel()
    c = np.kron(np.eye(len(xyz))[idx], np.eye(3))
    energy = ff.CalcEnergy(tuple(xyz.ravel().tolist()))
    CHECK(abs(energy-r["energy"]) < 1.e-6, "molecular energy changed")
    return dict(ff=ff, owner=owner, energy=energy, ends=jd["ends"], h=K*c.T@c, c=c,
                x0=xyz.ravel(), r=xyz-xyz[idx].mean(axis=0), indices=idx, b=b)


def assemble(i, charge, n):
    a = geometry(i)
    q = np.array(sample()[1]["charges_e"][charge])
    for ax, test in zip(*cage["directions"](a["b"], n), strict=True):
        t = -np.outer(a["r"][a["indices"]]@test, ax).ravel()
        drive = np.column_stack((K*a["c"].T@t, solver["conv"]*np.outer(q, test).ravel()))
        yield dict(**a, t=t, drive=drive, axis=ax, test=test)


def initial(a, strain):
    # Start each local search by turning about the centroid of the six grips.
    x, y = a["axis"], a["test"]
    angle = np.arctan(strain)
    w = np.outer(y, x)-np.outer(x, y)
    rotation = np.sin(angle)*w+(1.-np.cos(angle))*(w@w)
    return a["x0"]+(a["r"]@rotation.T).ravel()


def widths(a, state):
    h = state["h"]
    least = np.linalg.eigvalsh(h)[0]
    CHECK(least > 0., "nonpositive local Hessian")
    width = a["c"]@np.linalg.solve(h, a["c"].T)
    worst = max(np.linalg.eigvalsh(width[i:i+3, i:i+3])[-1] for i in range(0, 18, 3))
    largest = np.linalg.eigvalsh(state["tilt"])[-1]
    return np.array([least, np.sqrt(KT*largest), np.sqrt(KT*worst)])


def local(args):
    i, charge, n, u, previous, audit = args
    stats, parts, corrections, positions, steps, controls = [], [], [], [], [], []
    for j, a in enumerate(assemble(i, charge, n)):
        x = initial(a, u[0]) if previous is None else previous[j]
        r = solver["molecule"](a, x, u, 1.e-4, K)
        parts.append(r["parts"])
        corrections.append(r["correction"])
        positions.append(x)
        steps.append(r["solution"])
        if not audit:
            stats.append([r["force"]])
            continue
        low, tilt, grip = widths(a, r)
        direct, force, derivative = verify["direct"](a, x, *u, K)
        error = max(abs(direct-r["parts"][:3]))
        spacing = 0.
        if i in CONTROL:
            other = solver["molecule"](a, x, u, 2.e-4, K)
            spacing = max(max(abs(widths(a, other)[1:]-[tilt, grip])), max(abs(r["parts"]-other["parts"])))
            if j in (0, n//4) and n == 16:
                controls.append(dict(start=i, j=j, xyz=x.reshape(-1, 3).tolist(), parts=r["parts"].tolist()))
        stats.append([r["force"], low, tilt, grip, error, force, derivative, spacing, r["asym"]])
    return np.array(parts), np.array(corrections), np.array(positions), np.array(steps), np.array(stats), controls


def run_state(pool, samples, spec, charge, n, mount, ref, verbose):
    fixed = mount is not None
    start = -cage["PRESSURE"]/ref["M"]
    field = -Z*start*ref["e"]*.001
    u = np.array([mount+cage["SHEAR"] if fixed else start, field+(ref["field"] if fixed else 0.)])
    prev = [None]*len(samples)
    audit = False
    for it in range(18):
        calls = [(i, charge, n, u, item, audit) for i, item in zip(samples, prev, strict=True)]
        tasks = pool.map(local, calls) if pool else map(local, calls)
        records = list(tasks)
        groups, offsets, xyz, directions, stats = [np.stack([r[j] for r in records]) for j in range(5)]
        blocks = groups.mean(axis=1)
        _, _, grad, h = cage["mixture"](spec, u, blocks)
        pressure = cage["PRESSURE"]+(cage["fa"]["PRESSURE"] if fixed else 0.)
        goal = np.array([grad[0]+pressure, u[0]-mount-cage["SHEAR"] if fixed else grad[1]-u[1]/Z])
        worst = np.max(stats[..., 0])
        if verbose:
            print("solve", n, it, u, "worst", worst, max(abs(goal)), flush=True)
        if worst < 2.e-8 and max(abs(goal)) < 2.e-10:
            if not audit:
                audit, prev = True, xyz
                continue
            maxima = np.max(stats, axis=1)
            maxima[:, 1] = np.min(stats[..., 1], axis=1)
            CHECK(np.max(maxima[:, 4:7]) < 2.e-6 and np.max(maxima[:, 7]) < .002, "gradient or spacing disagreement")
            result = cage["equilibrium"](spec, u, blocks, mount)
            return dict(control=u.tolist(), components=blocks.tolist(), quality=maxima.tolist(), state=result,
                        iterations=it, witnesses=[t for r in records for t in r[5]])
        CHECK(not audit, "audit iteration failed to repeat")
        correction = offsets.mean(axis=(0, 1))*spec["fraction"]*spec["arm"]["density"]*4184.e-6
        jac = h.copy()
        if fixed:
            jac[1], correction[1] = [1., 0.], 0.
        else:
            jac[1, 1] -= 1./Z
        du = np.linalg.solve(jac, -goal-correction)
        dy = directions@np.r_[1., du]
        factor = .15/max(.15, np.max(abs(dy)))
        prev = xyz+factor*dy
        u = u+factor*du
        CHECK(np.max(abs(u)) < 30. and abs(u[0]) < .15, "solver outside the prescribed neighborhood")
    raise ValueError("unresolved finite population inverse")


def acquire(dest, which, jobs, verbose):
    CHECK(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "use a fresh SSD output path")
    control = which == "control"
    ns = (16, 32) if control else (16,) if which == "primary" else (32,)
    samples = CONTROL if control else tuple(range(48))
    density = sample()[3][0][1]["density"]
    source = cage["load"]("grip.json")["Q121"]["groups"]["A3"]["rows"][4]["extra"]
    start = monotonic()
    pool = ProcessPoolExecutor(max_workers=jobs) if jobs > 1 else None
    try:
        with dest.open("x", encoding="utf8") as out:
            def write(entry):
                print(json.dumps(ev["replay"]["canonical"](entry), allow_nan=False, separators=(",", ":")),
                      file=out, flush=True)
            write(ev["report"]("cage-scan", cage["INPUTS"], sample=which, indices=list(samples), rdkit=scan["rdkit"].__version__,
                               numpy=np.__version__, k=K, extra=cage["ADD"]))
            for n in ns:
                for i, name in enumerate(cage["MODELS"]):
                    spec = cage["conditions"](i, density)
                    mount = None
                    for state in ("mounted", "loaded"):
                        result = run_state(pool, samples, spec, i, n, mount, source[name], verbose)
                        write(dict(n=n, model=name, name=state, **result))
                        print(which, n, name, state, result["iterations"], "iterations", round(monotonic()-start, 2),
                              "seconds elapsed", flush=True)
                        mount = result["state"]["strain"]
    finally:
        if pool:
            pool.shutdown()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("study", choices=("control", "primary", "refined"))
    parser.add_argument("output", type=Path)
    parser.add_argument("-j", type=int, default=1, choices=(1, 2, 3, 4))
    parser.add_argument("--verbose", action="store_true")
    args = parser.parse_args()
    try:
        acquire(args.output, args.study, args.j, args.verbose)
    except (ValueError, ArithmeticError, RuntimeError, OSError, KeyError, MemoryError, TypeError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              grants=[], admitted=False, next="Recheck the stationary states and finite load.")),
              file=sys.stderr)
        sys.exit(2)
