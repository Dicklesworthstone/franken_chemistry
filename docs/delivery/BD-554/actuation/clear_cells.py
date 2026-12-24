"""Q85. Geometric measure under a uniform azimuthal grid and uniform continuous axial slide."""
from math import pi
from pathlib import Path
import runpy
import sys

import numpy as np

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
ew = ev["model"]("ewald")
check, cell, D, P = (ew[k] for k in ("check", "cell", "D", "P"))
wd = cell["wd"]


def gaps(centers, radii, period):
    """Complement of forbidden intervals on a circle. Endpoints have zero measure."""
    check(period > 0. and centers.shape == radii.shape and np.isfinite(centers).all()
          and np.all(radii >= 0.), "invalid contact interval")
    if not len(centers):
        return [(0., period)]
    if max(radii) >= period/2.:
        return []
    start = (centers-radii) % period
    stop = start+2.*radii
    wrap = stop > period
    # Begin after the longest forbidden part wrapped onto the origin.
    first = max(stop[wrap])-period if np.any(wrap) else 0.
    idx = np.argsort(start)
    low = np.maximum.accumulate(np.r_[first, stop[idx]])
    high = np.r_[start[idx], period]
    ok = low < high
    return list(zip(low[ok], high[ok], strict=True))


def allowed(geom, opposite, n, scale):
    check(n in (8, 16, 32, 64) and .85 <= scale <= 1.10, "unsupported circle grid")
    x, y, r = geom
    box = cell["angular_boxes"](geom, opposite, D)
    same = wd["bounds"](geom, D)
    angles = (np.arange(4*n)+.5)*pi/(2.*n)
    ix, jx = np.triu_indices(len(x))
    dx = abs(x[ix]-x[jx])
    transverse = y[ix]-y[jx]
    sums = scale*(r[ix]+r[jx])
    if np.min((P-dx)**2+abs(transverse)**2-sums*sums) < 0.:
        return [], 0
    dx = np.minimum(dx, P-dx)

    def fits(a):
        rho = wd["transverse"](transverse*wd["phase"](a), D, False)
        return np.min(rho*rho+dx*dx-sums*sums) >= 0.

    first = [a for a in angles[:n] if fits(a)]
    second = [b for b in angles if fits(-b if opposite else b)]
    all_x = (x[:, None]+x if opposite else x[:, None]-x)
    limits = (scale*(r[:, None]+r))**2
    other = [(b, (y.conj() if opposite else y)*wd["phase"](b)) for b in second]
    result = []
    tested = 0
    for a in first:
        p = y[:, None]*wd["phase"](a)
        for b, z in other:
            rho = wd["transverse"](p-z, D, True)
            keep = limits > rho*rho
            intervals = gaps(all_x[keep], np.sqrt(limits[keep]-rho[keep]**2), P)
            result.extend((a, b, left, right) for left, right in intervals)
            if tested < 3 or tested % 307 == 0:
                for f in (.01, .231, .809):
                    predicted = any(lo <= f*P <= hi for lo, hi in intervals)
                    center = (a, b, f, P)
                    observed = box(center, (0.,)*4)[0] >= scale
                    check(observed == predicted, "circle differs from contact in an image")
                    if not opposite:
                        check(observed == (same((a, b, f*P), (0.,)*3)[0] >= scale), "contact implementations differ")
            tested += 1
    return result, tested


def measure(intervals, n):
    return sum(b-a for _, _, a, b in intervals)/(P*4*n*n)


def grid(geom, opposite):
    data = []
    for scale, n in [(1., 16), (1., 32), (1., 64), (.9, 64), (1.05, 64)]:
        intervals, tested = allowed(geom, opposite, n, scale)
        val = measure(intervals, n)
        check(0. <= val <= 1., "invalid placement fraction")
        data.append(dict(n=n, scale=scale, fraction=val, arcs=len(intervals), possible_pairs=tested))
    a, b, c, d, f = [x["fraction"] for x in data]
    check(d >= c >= f and c > 0., "zero primary measure or nonmonotone steric comparison")
    return dict(table=data, fine=c, grid_change=abs(b/c-1.), loose=d, tight=f)


def study():
    cases = [dict(seed=old["seed"], opposite=h, **grid(g, h))
             for g, _, old in cell["source"]() for h in (False, True)]
    a, b, c, d = cases
    score = dict(small=0. < a["fine"] < .01, geometry=c["fine"] >= 2.*a["fine"],
                 opposite=b["fine"] >= 2.*a["fine"] and d["fine"] >= 2.*c["fine"],
                 sensitive=a["loose"] > 3.*a["fine"], robust=min(b["tight"], d["tight"]) > 0.,
                 resolution=max(y["grid_change"] for y in cases) > .05)
    return ev["report"]("clear-cells", ["ENSEMBLE_FORECAST.md", "cell.json", "width.json", "mesogens.json",
                                       "mesogen_identities.json", "inventory.json", "coupled.json"],
                        Q85=dict(score=score, cases=cases))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "clear_cells.json"))
