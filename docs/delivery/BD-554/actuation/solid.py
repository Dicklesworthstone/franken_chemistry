"""Q127–129. Six correlated displacement constraints in an ideal isotropic elastic medium."""
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
ca = ev["model"]("cage")
tr, fa, grip, load, check, MODELS, F, K = (ca[t] for t in ("tr", "fa", "grip", "load", "check", "MODELS", "F", "K"))
g = fa["g"]
NM = 4184./(6.02214076e23*1.e-20)  # N/m per kcal/(mol Å²)
RADII = (.5, 1., 1.5, 2.5, 4.)
MODULI = (.1, .25, .5, 1., 2., 5., 10., 20., 50., 100., 200., 500., 1000.)
ENDS = np.r_[0:9, 17:26]
I = np.eye(18)
REL = I-np.kron(np.ones((6, 6))/6., np.eye(3))
TRANSFORM = np.eye(26)
TRANSFORM[:9, 17:] = .5*np.eye(9)
TRANSFORM[17:, :9] = np.eye(9)
TRANSFORM[17:, 17:] = -.5*np.eye(9)
PREVIOUS = .25*tr["K"]*np.kron(np.ones((2, 2)), np.eye(9))


def shells(r, radius):
    """Dimensionless shell-averaged Kelvin response in an infinite incompressible solid."""
    check(r.shape == (6, 3) and radius > 0. and np.isfinite(r).all(), "wrong shell parameters")
    d = r[:, None, :]-r[None, :, :]
    norm = np.linalg.norm(d, axis=2)
    diag = np.eye(6)
    check(np.min(norm+diag) > 1.e-8, "coincident force distributions")
    u = d/(norm+diag)[:, :, None]
    x = norm/radius
    q = 1./(x+diag)
    a = np.where(x <= 2., 1.-9.*x/32., .75*q+.5*q**3)
    b = np.where(x <= 2., 3.*x/32., .75*q-1.5*q**3)
    w = a[:, :, None, None]*np.eye(3)+b[:, :, None, None]*u[:, :, :, None]*u[:, :, None, :]
    w = w.transpose(0, 2, 1, 3).reshape(18, 18)
    check(np.max(abs(w-w.T)) < 1.e-12 and np.linalg.eigvalsh(w)[0] > 1.e-5,
          "unresolved shell compliance")
    return w


def spring(radius):
    # One unit of G in MPa and one unit of radius in Å.
    return 6.*np.pi*1.e-4*radius/NM


def grips(body):
    return np.vstack([body["positions"]+s*body["bonds"] for s in (.5, -.5)])


def replace(h, old, new):
    """Replace the support, using the 18-dimensional subspace of grip displacements."""
    check(h.shape == (26, 26) and old.shape == new.shape == (18, 18)
          and np.max(abs(new-new.T)) < 1.e-9 and np.linalg.eigvalsh(new)[0] > -1.e-10,
          "nonpassive support")
    delta = new-old
    root = np.linalg.cholesky(h[np.ix_(ENDS, ENDS)])
    check(np.linalg.eigvalsh(I+root.T@delta@root)[0] > 1.e-7, "unsupported rigid mode")
    a = I+h[np.ix_(ENDS, ENDS)]@delta
    t = np.linalg.solve(a, h[ENDS])
    updated = h-h[:, ENDS]@delta@t
    check(np.max(abs(updated[ENDS]-t)) < 1.e-7 and np.max(abs(updated-updated.T)) < 1.e-7
          and np.linalg.eigvalsh(updated)[0] > -1.e-7, "unstable compliance change")
    return .5*(updated+updated.T)


def widths(c, tilt):
    def maximum(w):
        blocks = w.reshape(6, 3, 6, 3)[np.arange(6), :, np.arange(6)]
        return np.max(np.linalg.eigvalsh(blocks))
    return np.sqrt(g["KT"]*np.array([np.linalg.eigvalsh(tilt)[-1], maximum(c), maximum(REL@c@REL)]))


def rigid(b, r, k):
    """Constrain every degree of freedom except the six motions of a rigid body."""
    frame = np.column_stack([np.broadcast_to(e, r.shape).ravel() for e in np.eye(3)]+
                            [np.cross(e, r).ravel() for e in np.eye(3)])
    cov = np.linalg.inv(frame.T@k@frame)
    project = np.eye(3)-np.outer(b["core"], b["core"])
    return widths(frame@cov@frame.T, project@cov[3:, 3:]@project)


def response(b, r, h, k, rule):
    """Use actual atom coordinates and the quadrature of Q125 at zero field."""
    axis, test = rule
    target = ((test@r.T)[:, :, None]*axis[:, None, :]).reshape(len(test), 18)
    load = target@k
    relaxed = load@h[ENDS]
    energy = np.mean(np.sum(load*(target-relaxed[:, ENDS]), axis=1))
    check(energy > 0., "negative work")
    den = b["density"]
    scale = den*g["charge"]
    out = []
    for i, dip in enumerate(b["dipole"]):
        q = slice(11+3*i, 14+3*i)
        slope = np.sum(test*relaxed[:, q])/len(test)
        eps = 3.*g["EPS"]+scale*g["field"]*1.e-6*np.sum((test@h[q, q])*test)/len(test)
        mu = axis@dip
        # All sampled projections have the same sign. Also check the whole 2° circle.
        check((b["n"]@dip) > np.linalg.norm(dip)*np.sin(np.deg2rad(2.)), "projection can reverse")
        out.append([energy*den*4184., scale*slope, eps, scale*np.mean(mu), scale*np.mean(abs(mu))])
    width = widths(h[np.ix_(ENDS, ENDS)], h[9:11, 9:11])
    return width, np.array(out)


def prepare(row, b):
    r = grips(b)
    rules = ca["directions"](b, 16)
    matrices = []
    for raw in row["grids"]:
        original = tr["recover"](raw)
        old = TRANSFORM@original@TRANSFORM.T
        base = replace(old, PREVIOUS, K*I)
        w, trial = response(b, r, base, K*I, rules)
        proper, values = grip["solve"](b, original, 50, 1., (2.,))
        check(np.max(abs(w[:2]-proper[[0, 2]])) < 1.e-7
              and np.all(abs(trial-values[0]) < [.05, 1.e-8, 1.e-16, 1.e-9, 1.e-9])
              and np.max(abs(replace(base, K*I, PREVIOUS)-old)) < 1.e-7, "independent grip mismatch")
        matrices.append(base)
    shell = {a: np.linalg.inv(shells(r, a)) for a in RADII}
    return b, r, rules, matrices, shell


def count(width):
    return [int(np.sum((width[:, 0] <= .30) & (width[:, j] <= 1.))) for j in (1, 2)]


def cell(pop, first, radius, modulus):
    k0 = K if radius is None else spring(radius)*modulus
    widths_all, values, lower = [], [], []
    for b, r, rules, matrices, shell in pop:
        k = k0*(I if radius is None else shell[radius])
        bottom = rigid(b, r, k)
        lower.append(bottom)
        widths_both, response_both = [], []
        for h in matrices:
            after = replace(h, K*I, k)
            check(np.max(abs(replace(after, k, K*I)-h)) < 1.e-6, "failed restoration")
            w, z = response(b, r, after, k, rules)
            check(np.min(w-bottom) >= -1.e-5, "rigid lower bound exceeded")
            widths_both.append(w)
            response_both.append(z)
        widths_all.append(widths_both)
        values.append(response_both)
    w0, w1 = np.array(widths_all).transpose(1, 0, 2)
    x0, x1 = np.array(values).transpose(1, 0, 2, 3)
    def passes(w):
        return w <= np.array([.3, 1., 1.])
    check(np.array_equal(passes(w0), passes(w1)), "spacing changes eligibility")
    delta = np.r_[np.max(abs(w0-w1)), np.max(abs(x0-x1), axis=(0, 1))[:3]]
    check(np.all(delta < [.002, 1.e4, .00002, 1.e-12]), "unresolved spacing difference")
    mean = x1.mean(axis=0)
    results = {}
    for key, charge in (("waived", 0.), ("paid", modulus)):
        two = [grip["budget"](first, t.mean(axis=0), F, charge) for t in (x0, x1)]
        check(all(two[0][m]["ok"] == two[1][m]["ok"] for m in MODELS), "inconsistent voltage test")
        v = two[1]
        results[key] = dict(passes=v["passes"], joint=v["passes"] and count(w1)[0] == len(pop),
                            voltage=[v[m]["voltage"] for m in MODELS], field=[v[m]["field"] for m in MODELS],
                            slope=[v[m]["e"] for m in MODELS], rest=[v[m]["imbalance"] for m in MODELS])
    return dict(a=radius, G=modulus, M=mean[0, 0]*1.e-6, core=max(w1[:, 0]), absolute=max(w1[:, 1]),
                relative=max(w1[:, 2]), rigid_min=np.min(lower, axis=0).tolist(), eligible=count(w1)[0],
                centered=count(w1)[1], delta=delta.tolist(), **results)


def study():
    pop = [prepare(*entry) for entry in ca["population"]()[2]]
    first = fa["host"]()
    reference = cell(pop, first, None, 0.)
    source = load("grip.json")["Q121"]["groups"]["A3"]["rows"][4]
    check(abs(reference["absolute"]-source["worst_grip"]) < 1.e-7 and
          max(abs(v-source["two"][m]["voltage"]) for m, v in zip(MODELS, reference["waived"]["voltage"],
                                                                  strict=True)) < 1.e-5, "changed A3 response")
    grid = [cell(pop, first, a, m) for a in RADII for m in MODULI]
    fixed = [cell(pop, first, a, K/spring(a)) for a in RADII]
    valid = [v for v in grid if v["eligible"] == len(pop)]
    low = [v for v in grid if v["G"] <= 1.]
    levels = {a: next((v for v in valid if v["a"] == a), None) for a in RADII}
    for a in RADII:
        steps = [v for v in grid if v["a"] == a]
        check(all(u["core"] > v["core"] and u["absolute"] > v["absolute"] and u["M"] <= v["M"]+.0001
                  for u, v in zip(steps, steps[1:])), "lost monotonicity")
    minimum = [v["G"] if v else None for v in levels.values()]
    q = dict(soft=all(t["eligible"] == 0 for t in low), relative=all(t["centered"] == 0 for t in low),
             modest=any(t["G"] <= 200. for t in valid),
             radius=None not in (minimum[0], minimum[-1]) and minimum[0] >= 2.*minimum[-1],
             rigid=all(t["rigid_min"][1] > 1. for t in low))
    cost = dict(paid=not any(t["paid"]["joint"] for t in grid), waived=any(t["waived"]["joint"] for t in grid),
                low=any(t["paid"]["passes"] for t in low),
                price=bool(valid) and all(min(np.subtract(t["paid"]["voltage"], t["waived"]["voltage"])) >= 200.
                                          for t in valid),
                extra=any(a >= 1. and v and v["M"] > 1.5 for a, v in levels.items()))
    match = dict(drift=all(t["absolute"] > reference["absolute"] for t in fixed),
                 core=fixed[-1]["core"] < reference["core"], loss=any(t["eligible"] <= 24 for t in fixed),
                 modulus=fixed[-1]["M"] >= 2.*reference["M"],
                 slope=all(max(abs(np.divide(t["waived"]["slope"], reference["waived"]["slope"])-1.)) <= .1
                           for t in fixed))
    return ev["report"]("solid", [*ca["INPUTS"], "SOLID_FORECAST.md"],
                        Q127=dict(score=q, first_G=minimum, grid=grid), Q128=dict(score=cost),
                        Q129=dict(score=match, independent=reference, coupled=fixed))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "solid.json"))
