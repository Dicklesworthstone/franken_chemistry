"""Q70–72. Axial Coulomb sign, correlated offsets and two different odd charge patterns."""
from functools import lru_cache
from itertools import combinations_with_replacement, product
from math import asinh, pi, sinh, sqrt
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.special import k0, roots_legendre

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
junction = ev["model"]("junction")
inv, check = junction["inv"], junction["check"]
NAMES = (*inv["NAMES"][:-1], "J2", "J3")
C = (1.602176634e-19)**2/(4*pi*8.8541878128e-12*3.e-10*1.380649e-23*298.15)
D_PER_EA = 4.803204713
SPACING = (5., 6., 8.)
CRITICAL = .5*asinh(1.)
OFFSETS = np.linspace(0., 20., 161)


def project(xyz, ends, q):
    """Keep the two endpoint atoms as the reference for reversal, independent of the charge model."""
    i, j = ends
    check(xyz.shape == (q.size, 3) and q.ndim == 1 and np.isfinite(xyz).all()
          and abs(q.sum()) < 1.e-7 and np.max(abs(q)) < 2., "invalid chemistry or coordinates")
    axis = xyz[j]-xyz[i]
    length = np.linalg.norm(axis)
    check(9. < length < 30., "missing molecular axis")
    return (xyz-.5*(xyz[i]+xyz[j]))@axis/length, q


def profiles():
    items = inv["read"]() | junction["read"]()
    ids, primary, cases = [], [], [[], []]
    for name in NAMES:
        item = items[name]
        old = inv["inspect"](item)
        for batch in item["batches"]:
            seed = batch["seed"]
            if seed == old["seed"]:
                primary.append(len(ids))
            xyz = np.asarray(batch["xyz_A"])
            for g, q in enumerate(item["charges_e"]):
                profile = project(xyz, item["ends"], np.asarray(q))
                cases[g].append(profile)
                expected = batch["outcomes"][batch["lowest"]]["signed_D"][g]
                check(abs(moment(profile)-expected) < 1.e-6, "different charge projection")
            ids.append(dict(name=name, seed=seed, axial_D=[moment(group[-1]) for group in cases]))
    check(len(primary) == len(NAMES), "missing primary profile")
    return ids, primary, cases


def moment(profile):
    z, q = profile
    return (z@q)*D_PER_EA


def states(first, second, d, s):
    """Exact four-state sum for the line model. All outputs in kBT at the specified offsets."""
    check(np.isfinite(d) and d > 0. and np.isfinite(s), "undefined pair displacement")
    z, q = first
    w, u = second
    e = []
    for a, b in product((1, -1), repeat=2):
        r = a*z[:, None]-b*w-s
        e.append(C*(q@(1./np.sqrt(d*d+r*r))@u))
    pp, pm, mp, mm = e
    return dict(pp=pp, pm=pm, mp=mp, mm=mm, mean=sum(e)/4,
                h1=(mp+mm-pp-pm)/4, h2=(pm+mm-pp-mp)/4, J=(pm+mp-pp-mm)/4,
                advantage=min(pm, mp)-min(pp, mm))


@lru_cache(maxsize=8)
def kernel(d, order):
    """k d = t². Suppress the logarithmic endpoint at k=0 with the odd form factors."""
    check(d in SPACING and order in (256, 512), "unsupported Fourier quadrature")
    a, w = roots_legendre(order)
    t = .5*sqrt(48.)*(a+1.)
    return t*t/d, (2*C/pi)*k0(t*t)*w*t*sqrt(48.)/d


def waves(group, k):
    return np.array([np.sin(np.outer(k, z))@q for z, q in group])


def table(group, d, s, width=0., order=256):
    """Compute all bilinear couplings on one grid, including a Gaussian offset difference if given."""
    check(0. <= width <= 10. and np.isfinite(s).all(), "invalid distribution")
    k, w = kernel(d, order)
    a = waves(group, k)
    weight = w*np.exp(-.5*(width*k)**2)
    pairs = (a[:, None, :]*a).reshape((-1, k.size))
    return (-(pairs*weight)@np.cos(np.outer(k, s))).reshape((len(group), len(group), -1))


def control(group, d, zero):
    direct = [[states(p, q, d, 0.)["J"] for q in group] for p in group]
    error = np.max(abs(direct-zero))
    eig = np.linalg.eigvalsh(-zero)
    check(error < 1.e-9 and eig[0] > -1.e-10, "registered pair audit failed")
    return dict(distance_A=d, error=error, least_eigenvalue=eig[0])


def independent(group):
    heights = (np.arange(len(group)) % 5)*3.
    direct = np.mean([[states(p, q, 6., t-s)["J"] for q, t in zip(group, heights, strict=True)]
                      for p, s in zip(group, heights, strict=True)])
    k, w = kernel(6., 512)
    mean = np.mean(waves(group, k)*np.exp(1j*np.outer(heights, k)), axis=0)
    result = -w@abs(mean)**2
    check(abs(result-direct) < 1.e-9 and result <= 0., "iid test failed")
    return dict(heights_A=heights.tolist(), J=result, direct=direct)


def best(curve, step):
    cand = curve[::step]
    i = int(np.argmax(cand))*step
    return dict(offset_A=OFFSETS[i], J=curve[i])


def survey():
    ids, primary, cases = profiles()
    grids, audits = [], []
    for g, group in enumerate(cases):
        for d in SPACING:
            small = table(group, d, OFFSETS)
            fine = table(group, d, OFFSETS, order=512)
            delta = np.max(abs(small-fine))
            check(delta < 1.e-8, "offset sensitivity unresolved")
            audits.append(dict(charges=g, grid_difference=delta, **control(group, d, fine[:, :, 0])))
            grids.append(fine)
    all_j = np.asarray(grids)
    check(all_j.shape == (6, 14, 14, 161), "missing sensitivities")
    pairs, same, unlike = [], [], []
    for i, j in combinations_with_replacement(range(len(NAMES)), 2):
        a, b = primary[i], primary[j]
        curve = all_j[1, a, b]
        choices = all_j[:, 2*i:2*i+2, 2*j:2*j+2, :].reshape((-1, len(OFFSETS)))
        floor = choices.min(axis=0)
        upper = choices.max(axis=0)
        check(np.max(floor-curve) < 1.e-10, "primary outside sensitivity set")
        u, v = cases[0][a], cases[0][b]
        point = -C*moment(u)*moment(v)/(6.**3*D_PER_EA**2)
        peak = best(curve, 2)
        direct = states(u, v, 6., peak["offset_A"])
        check(abs(direct["J"]-peak["J"]) < 1.e-9, "Fourier and direct optimum differ")
        positive = OFFSETS[::2][curve[::2] > 0.]
        row = dict(names=[NAMES[i], NAMES[j]], J0=curve[0], range0=[floor[0], upper[0]], point_J0=point,
                   first_positive_A=positive[0] if positive.size else None, primary=peak, fixed=direct,
                   short=best(curve[:65], 2), common=best(floor, 2), common_short=best(floor[:65], 2),
                   refined=best(floor, 1))
        if i == j:
            row.update(J=curve[::2].tolist(), worst=floor[::2].tolist())
            if i == 1:
                row.update(gaussian6=table([u], 6., [0.], 6., 512).item())
            same.append(row)
        else:
            unlike.append(row)
        pairs.append(row)
    check(len(unlike) == 21 and len(same) == 7, "pair roster")
    rfm = same[1]
    common = max(x["common"]["J"] for x in pairs)
    zero_test = independent(cases[0])
    score = dict(identical=np.max(np.diagonal(all_j[:, :, :, 0], axis1=1, axis2=2)) < 0.,
                 different=all(x["J0"] < 0. for x in unlike),
                 point=abs(rfm["point_J0"]) > 3.*abs(rfm["J0"]),
                 junction=abs(same[-1]["J0"]) > abs(rfm["J0"]),
                 reversal=any(x["range0"][0] < 0. < x["range0"][1] for x in unlike),
                 iid=zero_test["direct"] <= 0.)
    s = rfm["first_positive_A"]
    shifted = dict(late=s is not None and s > 5., size=rfm["primary"]["J"] > .10,
                   short=rfm["short"]["J"] < CRITICAL, robust=0. < common < CRITICAL,
                   fields=any(x["primary"]["J"] > 0. and x["fixed"]["advantage"] < 0. for x in same),
                   gaussian=abs(rfm["gaussian6"]) < .6*abs(rfm["J0"]))
    return (dict(score=score, ids=ids, primary=primary, audits=audits, independent=zero_test,
                 energy_scale_A=C, registered_primary=all_j[1, primary, :, 0][:, primary].tolist()),
            dict(score=shifted, cases=pairs, step_A=.25, threshold=CRITICAL))


def complement(x):
    check(abs(x) <= 1., "charge outside comparison")
    z = np.array([10., -10., 2., -2., 7., -7.])
    q = 10./(20.*D_PER_EA)
    return z, np.array([q, -q, x, -x, -2.*x/7., 2.*x/7.])


def sign_order(j):
    """Uniform square-lattice bonds, infinite system, one sign selected and no one-site fields."""
    check(np.isfinite(j) and abs(j) < 100., "order outside model")
    return 0. if j <= CRITICAL else (1.-sinh(2.*j)**-4)**.125


def example(d, width):
    group = [complement(x) for x in (.5, -.5, 0.)]
    check(all(abs(moment(p)-10.) < 1.e-10 for p in group), "unmatched dipole")
    matrix = table(group, d, [0.], width, 512)[:, :, 0]
    if width == 0.:
        control(group, d, matrix)
    aa, bb, ab, root = matrix[0, 0], matrix[1, 1], matrix[0, 1], matrix[2, 2]
    check(np.linalg.eigvalsh(-matrix)[0] >= -1.e-10 and abs((aa+bb+2*ab)/4-root) < 1.e-10,
          "invalid mixture kernel")
    # At zero bias, equal and opposite changes of the profile give J_AB = J_base + const x².
    coef = (ab-root)/.25
    check(coef > 0., "contrast ineffective")
    weakest = -(aa+bb)/2.
    unlike = weakest/(ab+weakest) if ab > 0. else None
    target = .5*asinh((1.-.9**8)**(-.25))
    at_target = sqrt((target-root)/coef)
    return dict(d_A=d, width_A=width, AA=aa, BB=bb, AB=ab, random_half=root,
                fraction_to_zero=unlike, selected_order=sign_order(ab), target=target,
                x_for_90=at_target, within_comparison=at_target <= 1.)


def counterexample():
    cases = [example(d, w) for d in SPACING for w in (0., 1., 2., 3., 4., 6.)]
    base, blur, far = (next(x for x in cases if x["d_A"] == d and x["width_A"] == w)
                       for d, w in ((6., 0.), (6., 2.), (8., 0.)))
    like = base["fraction_to_zero"]
    score = dict(cross=max(base["AA"], base["BB"]) < 0. < base["AB"], ordered=base["AB"] > CRITICAL,
                 far=far["AB"] < CRITICAL, mixed=all(x["AA"] <= 0. and x["BB"] <= 0. and
                 x["AB"]**2 <= x["AA"]*x["BB"]+1.e-10 for x in cases),
                 contacts=like is not None and like >= .7, width=blur["AB"] < .5*base["AB"])
    return dict(score=score, cases=cases)


def study():
    q70, q71 = survey()
    return ev["report"]("neighbors", ["ORDER_FORECAST.md", "mesogens.json", "mesogen_identities.json",
                                      "junctions.json", "junction_identities.json"],
                        Q70=q70, Q71=q71, Q72=counterexample())


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "neighbors.json"))
