"""Q161–163. Constrained elastic sliding on the Q157 molecular surface corrugation."""
import argparse
from concurrent.futures import ProcessPoolExecutor
import json
import os
from pathlib import Path
import runpy
import sys
from time import monotonic

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
su = ev["model"]("surface")
check, load = su["check"], su["load"]
INPUTS = [*su["INPUTS"], "surface.json", "ELASTIC_FORECAST.md"]


def strip_data(exact=True):
    root = su["st"]["build"](su["st"]["fill"]["selected"]())
    geom = load("strips.json")["Q156"]["geometry"]
    for row in load("surface_scan.json")["rows"][2:]:
        name = row["left"][0]
        c, w, _ = su["coefficients"](row)
        m = int(row["left"][1:])
        system = su["scan"]["tables"](root, row["left"], row["right"])
        cuts = (155., 240.) if name == "A" else (620., 695.)
        survivor = su["scan"]["harmonic"](system, w[m-1], cuts)
        check(np.max(abs(survivor[1])) > 0. and np.max(abs(survivor[1]-survivor[0]))
              < 1.e-8*np.max(abs(survivor[1])), "unresolved first survivor")
        first = survivor[1, :2]+survivor[1, 2]
        # The archived periods are rounded independently. Restore the integer ratio in the chain coordinates.
        b = row["repeat"]*(m-1)/m if exact else row["other"]
        check(abs(b-row["other"]) < 2.e-9, "different axial registry")
        for i, law in enumerate(su["ACTIVE"]):
            coeff = c[:, i+3]*1000.  # mJ/m²
            coeff[m-1] = first[i]*1000.
            for depth in (1., 3., 10., geom["a"]):
                yield dict(label=name, law=law, m=m, y=geom["axial"], depth=depth, b=b, period=row["repeat"],
                           w=w, coeff=coeff, first=abs(first[i]), k=geom["axial"]*depth/b**2)


def system(case):
    m, k = case["m"], case["k"]
    check(abs(case["b"]*m/case["period"]-m+1.) < 1.e-8 and k > 0., "chain does not close")
    diff = np.roll(np.eye(m), -1, axis=0)-np.eye(m)
    spring = k*diff.T@diff
    basis = np.linalg.qr(np.ones((m, 1)), mode="complete")[0][:, 1:]
    values = np.linalg.eigvalsh(basis.T@spring@basis)
    elastic = 4.*k*np.sin(np.pi/m)**2
    check(abs(values[0]-elastic) < 1.e-9 and np.max(abs(basis.sum(axis=0))) < 1.e-10,
          "incorrect projected spring")
    w, c = case["w"], case["coeff"]
    select = abs(c)*(1.+w*w) > 1.e-16
    check(np.sum(abs(c[~select])*(1.+w[~select]**2)) < 1.e-13, "unresolved omitted modes")
    coeff = c[select]
    waves = w[select]
    amp = np.column_stack([coeff, 1.j*waves*coeff, -waves**2*coeff])
    return dict(wave=waves, amp=amp, spring=spring, basis=basis, x=np.arange(m)*case["b"],
                diff=diff, period=case["period"], elastic=elastic, bound=elastic-np.sum(w*w*abs(c)))


def evaluate(model, u, position):
    z = np.exp(1.j*np.outer(model["x"]+u+position, model["wave"]))
    potential, grad, stiff = (z@model["amp"]).real.T
    k = model["spring"]
    force = k@u
    return sum(potential)+.5*u@force, grad+force, k+np.diag(stiff)


def relax(model, u, slip):
    q = model["basis"]
    y = u-u.mean()
    for step in range(220):
        val, grad, full = evaluate(model, y, slip)
        g = grad-grad.mean()
        peak = max(abs(g))
        h = q.T@full@q
        lam, v = np.linalg.eigh(h)
        if peak < 2.e-9 and lam[0] > 1.e-9:
            return y, np.array([val/len(y), 10.*np.mean(grad), peak, lam[0], step])
        if lam[0] < 0. and peak < 1.e-8:
            direction = .03*(q@v[:, 0])
            if direction@g > 0.:
                direction *= -1.
        else:
            divisor = lam if lam[0] > 1.e-10 else np.maximum(abs(lam), .0005)
            direction = -q@(v@((v.T@(q.T@g))/divisor))
        direction *= .5/max(.5, max(abs(direction)))
        slope = grad@direction
        for _ in range(24):
            candidate = y+direction
            if evaluate(model, candidate, slip)[0] <= val+1.e-4*slope+1.e-13*max(abs(val), 1.):
                y = candidate-candidate.mean()
                break
            direction *= .5
            slope *= .5
        else:
            raise ValueError("no stable descent on elastic chain")
    raise ValueError("unresolved constrained minimum")


def linear(case, model):
    n = case["m"]
    steps = np.arange(97)*case["period"]/(97*n)
    pos = model["x"][:, None]+steps
    drive = np.real(np.exp(1.j*pos[:, :, None]*model["wave"])@model["amp"][:, 1])
    check(np.max(abs(drive.mean(axis=0))) < 1.e-10, "nonzero mean at rigid cancellation")
    q, k = model["basis"], model["spring"]
    u = -q@np.linalg.solve(q.T@k@q, q.T@drive)
    check(np.max(abs(k@u+drive)) < 1.e-8, "bare harmonic inversion failed")
    return dict(min_elastic=model["elastic"], margin=model["bound"], displacement=np.max(abs(u)),
                traction=10.*np.max(abs(drive)))


def sweep(case, model, mult):
    m = case["m"]
    count = mult*m
    grid = np.arange(count+1)*case["period"]/count
    positions = np.concatenate((grid, grid[-2::-1]))
    previous = np.zeros(m)
    energy, levels, maximum, releases, strains, changes = [], [], [], [], [], []
    for i, s in enumerate(positions):
        before = evaluate(model, previous, s)[0]/m
        solved, record = relax(model, previous, s)
        check(abs(solved.mean()) < 1.e-10 and before >= record[0]-1.e-10, "mean motion or release changed")
        energy.append(record[0])
        levels.append(record)
        maximum.append(np.max(abs(solved)))
        strains.append(np.max(abs(model["diff"]@solved))/case["b"])
        if i:
            changes.append(np.max(abs(solved-previous)))
            releases.append(before-record[0])
        previous = solved
    result = np.array(levels)
    work = np.trapezoid(result[:, 1]*.1, positions)
    delta = energy[-1]-energy[0]
    # Endpoint changes and loop areas are retained separately, including any negative estimate.
    selection = np.arange(0, len(positions), max(1, mult//2))
    return dict(mult=mult, peak=np.max(abs(result[:, 1])), worst_force=np.max(result[:, 2]),
                min_curvature=min(result[:, 3]), steps=max(result[:, 4]), max_shift=max(maximum),
                max_strain=max(strains), jump=max(changes), release=sum(releases), work=work, delta=delta,
                corrected=work-delta, trace=np.column_stack([positions, result[:, :2], strains])[selection].tolist())


def run(case):
    model = system(case)
    data = {k: v for k, v in case.items() if k not in ("coeff", "w")}
    result = dict(**data, linear=linear(case, model))
    for key, steps in (("primary", 8), ("fine", 16)):
        try:
            result[key] = sweep(case, model, steps)
        except (ValueError, ArithmeticError, np.linalg.LinAlgError) as error:
            result[key] = dict(failure=str(error), code="FCHEM-RUNG-OUT-OF-DOMAIN",
                               next="Resolve the chain instability on both displacement grids.")
    return result


def acquire(dest, jobs, exact):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "use a new SSD path")
    start = monotonic()
    cases = list(strip_data(exact))
    with dest.open("x", encoding="utf8") as out, ProcessPoolExecutor(max_workers=jobs) as pool:
        def emit(t):
            print(json.dumps(ev["replay"]["canonical"](t), allow_nan=False, separators=(",", ":")), file=out, flush=True)
        emit(ev["report"]("elastic-scan", INPUTS, numpy=np.__version__, **({"exact": True} if exact else {})))
        for r in pool.map(run, cases):
            emit(r)
            print(r["label"], r["law"], r["depth"], [r[k].get("failure", "ok") for k in ("primary", "fine")],
                  round(monotonic()-start, 1), "s", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("-j", type=int, default=1, choices=(1, 2, 3, 4))
    parser.add_argument("--rounded", action="store_true", help="reproduce the original finite-precision control")
    args = parser.parse_args()
    try:
        acquire(args.output, args.j, not args.rounded)
    except (KeyError, ValueError, RuntimeError, OSError, ArithmeticError, TypeError, MemoryError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              next="Check displacement derivatives and boundary work.", grants=[], admitted=False)),
              file=sys.stderr)
        sys.exit(2)
