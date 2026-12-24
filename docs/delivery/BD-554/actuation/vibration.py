"""Q192–195. Check collective stability, classical harmonic free-energy shifts and clamped susceptibility."""
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
lp = ev["model"]("lattice_pair")
I, B, check, scale = (lp[k] for k in ("I", "B", "check", "scale"))
KT = 298.15*1.380649e-23
EA = 1.602176634e-29
EPS = 8.8541878128e-12
SIZES = (2, 4, 6, 8)


def electric(sample, data, gamma):
    m = lp["projected_dipole"](sample, data)*EA
    volume = np.linalg.det(sample["cell"])*1.e-30
    check(min(np.linalg.eigvalsh(gamma)) > 1.e-7, "unstable uniform cell")
    def solve(n):
        alpha = m[:, n:]@np.linalg.solve(gamma[n:, n:], m[:, n:].T)/KT
        return (alpha+alpha.T)*(.5/(EPS*volume))
    free, fixed = solve(0), solve(3)
    check(np.linalg.eigvalsh(free-fixed).min() > -1.e-9 and np.linalg.eigvalsh(free).min() >= -1.e-9,
          "negative susceptibility or response increase on clamping")
    values = np.linalg.eigvalsh(free)
    small = np.linalg.eigvalsh(fixed)[-1]
    gain = values[-1]/small
    # One half alpha E² per two-molecule unit.
    benefit = .25*values[-1]*EPS*volume*1.e14/KT
    return dict(tensor=free.tolist(), spectrum=values.tolist(), max_fixed=small, gain=gain, benefit=benefit)


def grid(sample, data, gamma, n, cache):
    """One full periodic Brillouin-zone grid. Reuse the exact conjugate and nested-grid wave matrices."""
    a = np.indices((n, n, n)).reshape(3, -1).T
    fractions = np.where(a > n//2, a-n, a)
    matrices = []
    for v in fractions[1:]:
        k = tuple(v*(24//n))
        rev = tuple(-j if j != 12 else 12 for j in k)
        if k not in cache:
            h = lp["wave"](sample, data, v/n)
            cache[k] = h
            if rev == k:
                check(np.max(abs(h.imag)) < 1.e-7, "nonreal self-conjugate mode")
            else:
                cache[rev] = h.conj()
        matrices.append(cache[k])
    block = np.array(matrices)
    eigen = np.linalg.eigvalsh(block)
    g = np.linalg.eigvalsh(gamma)
    minima = np.r_[g[0], eigen[:, 0]]
    idx = np.argmin(minima)
    trial = dict(n=n, gamma=g[0], minimum=minima[idx], fraction=(fractions[idx]/n).tolist(),
                 negative=np.count_nonzero(minima < 0.))
    check(abs(minima[idx]) > 1.e-6, "unresolved wave")
    if minima[idx] < 0.:
        trial["failure"] = dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason="negative mode",
                                next="Release the identified wave before constructing a thermal covariance.")
        return trial, None
    # 12 coordinates per cell except 9 at the origin. Only *differences* between
    # cells with identical molecules, rigid measure, metric, and grids are meaningful.
    trial["log_weight"] = .25*(np.sum(np.log(eigen))+np.sum(np.log(g)))/n**3
    single = (np.sum(np.linalg.inv(block), axis=0)+B@np.linalg.inv(gamma)@B.T)/n**3
    check(np.max(abs(single.imag)) < 1.e-8, "imaginary covariance")
    return trial, single.real


def rocking(sample, covariance):
    axes = np.stack([I[0], sample["sign"]*sample["r"][:, 0]])
    after, widths, loss = [], [], []
    for j, u in enumerate(axes):
        ii = slice(6*j+3, 6*j+6)
        angular = covariance[ii, ii]/scale**2
        widths.append(np.sqrt(np.linalg.eigvalsh(angular)[-1]))
        moved = u+.5*(angular@u-np.trace(angular)*u)
        after.append(moved)
        loss.append(1.-moved@u)
    return dict(start=sample["order"], corrected=.5*np.linalg.norm(np.sum(after, axis=0)),
                widths=widths, maximum=max(widths), loss=loss)


def run(sample):
    data = lp["fixed"](sample)
    gamma = lp["projected"](sample, data)
    report = {k: sample[k] for k in ("law", "name", "label", "seed", "sign", "energy")}
    report.update(electric=electric(sample, data, gamma), explicit=lp["four_sites"](sample, data),
                  residual=data["residual"])
    cache, grids = {}, []
    for n in SIZES:
        t, cov = grid(sample, data, gamma, n, cache)
        grids.append(t)
    report.update(grids=grids, stable=all(t["negative"] == 0 for t in grids))
    if report["stable"]:
        report["rocking"] = rocking(sample, cov)
    return report


def compare(rows):
    out = []
    for a, b in zip(rows[::2], rows[1::2], strict=True):
        check((a["name"], a["law"], a["label"], b["label"]) ==
              (b["name"], b["law"], "polar", "compensating"), "mismatched thermal comparison")
        t = dict(law=a["law"], model=a["name"], energy=b["energy"]-a["energy"])
        if a["stable"] and b["stable"]:
            shifts = [y["log_weight"]-x["log_weight"] for x, y in zip(a["grids"], b["grids"], strict=True)]
            t.update(shifts=shifts, corrected=shifts[-1]+t["energy"],
                     change=abs(shifts[-1]-shifts[-2]), spreads=[a["rocking"]["maximum"], b["rocking"]["maximum"]])
        else:
            t["failure"] = lp["iv"]["refusal"]("unstable mode in at least one member")
        out.append(t)
    return out


def scores(rows, comparisons):
    a = dict(negative=any(not t["stable"] for t in rows),
             buffered=sum(t["stable"] for t in rows[:4]) >= 3,
             compensating=all(t["stable"] for t in rows[1::2]),
             low=any(t["grids"][-1]["minimum"] < .5 for t in rows),
             away=all(any(t["grids"][-1]["fraction"]) for t in rows))
    pairs = [t for t in comparisons if "shifts" in t]
    b = dict(both=sum(t["law"] == "buffered" for t in pairs) == 2,
             favor=bool(pairs) and all(t["shifts"][-1] > 0. for t in pairs),
             large=any(abs(t["shifts"][-1]) > .5 for t in pairs),
             ordering=bool(pairs) and all(t["corrected"]*t["energy"] > 0. for t in pairs),
             close=bool(pairs) and all(t["change"] < .05 for t in pairs))
    polar, anti = ([t["rocking"] for t in group if t["stable"]] for group in (rows[::2], rows[1::2]))
    c = dict(large=any(t["maximum"] > .10 for t in polar+anti),
             bounded=bool(polar+anti) and all(t["maximum"] < .35 for t in polar+anti),
             loss=bool(polar) and all(t["corrected"] > .98*t["start"] for t in polar),
             zero=bool(anti) and all(t["corrected"] < 1.e-4 for t in anti),
             greater=any(t["spreads"][0] > t["spreads"][1] for t in pairs))
    electrical = [t["electric"] for t in rows]
    d = dict(nonzero=all(t["spectrum"][-1] > 0. for t in electrical[1::2]),
             small=all(t["spectrum"][-1] < 1. for t in electrical),
             gain=any(t["gain"] > 1.1 for t in electrical),
             benefit=all(t["benefit"] < .001 for t in electrical),
             larger=any(y["spectrum"][-1] > x["spectrum"][-1]
                        for x, y in zip(electrical[::2], electrical[1::2], strict=True)))
    return a, b, c, d


def study():
    rows = [run(sample) for sample in lp["selected"]()]
    check(len(rows) == 8, "incomplete stationary set")
    pairs = compare(rows)
    a, b, c, d = scores(rows, pairs)
    return ev["report"]("vibration", lp["INPUTS"], Q192=dict(score=a, rows=rows),
                        Q193=dict(score=b, comparisons=pairs), Q194=dict(score=c), Q195=dict(score=d))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "vibration.json"))
