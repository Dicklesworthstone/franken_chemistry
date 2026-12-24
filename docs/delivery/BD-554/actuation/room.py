"""Q141–144. Are the strips large enough to hold their assigned molecules with sliding faces?"""
from itertools import product
from math import gcd
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.spatial.distance import cdist

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
lat = ev["model"]("lattice")
ca, check, load = (lat[k] for k in ("ca", "check", "load"))
RADII = ev["model"]("width")["RADII"]
INPUTS = [*lat["INPUTS"], "ROOM_FORECAST.md", "pivot.json"]
STRETCH = np.sqrt(1.+.10**2)
N = 720
SHIFTS = sorted({(x*12//d, y*12//d) for d in (2, 3, 4) for x, y in product(range(d), repeat=2)})
OFFSETS = sorted({x for a in SHIFTS for x in a})
COEFF = np.array([(i, j) for i, j in product(range(-3, 4), repeat=2) if i > 0 or (i == 0 and j > 0)])


def structures():
    record, arms, cases = ca["population"]()
    radii = np.array([RADII[z] for z in record["atoms"]])
    for raw, b in cases:
        xyz = np.array(raw["xyz"])
        x = b["n"]
        y = ca["fa"]["around"](x, 16)[0]
        frame = np.column_stack((x, y, np.cross(x, y)))
        points = (xyz-xyz[np.ravel(arms)].mean(axis=0))@frame
        extent = np.max(points[:, 0]+radii)-np.min(points[:, 0]-radii)
        check(abs(np.linalg.det(frame)-1.) < 1.e-10 and len(points) == len(radii), "frame mismatch")
        yield dict(seed=raw["seed"], index=raw["index"], xyz=points, radii=radii, length=extent,
                   period=(extent+1.e-5)*STRETCH, volume=1.e30/(b["density"]*lat["NA"]))


def circles(body, offset, strain):
    """Forbidden translations in y,z, taking all possible compressed axial positions for each image."""
    r, a = body["radii"], body["xyz"]
    threshold = r[:, None]+r[None, :]
    delta = a[:, None]-a[None, :]
    dx = delta[:, :, 0]
    check(offset in OFFSETS and body["period"]/STRETCH > body["length"], "axial repeat too short")
    centers, squares = [], []
    for n in (-1, 0, 1):
        at = body["period"]*(offset/12.+n)
        lo, hi = sorted((at, at/STRETCH if strain else at))
        x = np.maximum(np.maximum(lo-dx, dx-hi), 0.)
        valid = x < threshold
        centers.append(delta[valid, 1:])
        squares.append((threshold[valid]**2-x[valid]**2))
    c = np.vstack(centers)
    rr = np.concatenate(squares)
    check(len(c) and np.min(rr) > 0., "empty exclusion array")
    return c, rr


def directions():
    angles = np.arange(N)*(2.*np.pi/N)
    return np.column_stack((np.cos(angles), np.sin(angles)))


def shadow(c, rr, rays, delta, upper):
    """Radial interval endpoints on each angular sector. Pad dot products in the safe direction."""
    norm = np.linalg.norm(c, axis=1)
    dot = rays@c.T
    perp = abs(rays[:, ::-1]@(c*np.array([1., -1.])).T)
    margin = delta*perp+.5*delta**2*norm+1.e-10
    t = dot+(margin if upper else -margin)
    disc = t*t+rr-norm**2+(1.e-10 if upper else -1.e-10)
    half = np.sqrt(np.maximum(disc, 0.))
    low = np.where(disc > 0., t-half, np.inf)
    high = np.where(disc > 0., t+half, 0.)
    return low, high


def disk(body):
    """A connected family of excluded radial intervals from zero out, valid on every ray in each sector."""
    c, rr = circles(body, 0, False)
    radii = []
    for rays in np.array_split(directions()[:N//2], 6):
        low, high = shadow(c, rr, rays, np.pi/N, False)
        end = np.zeros((len(rays), 1))
        # Each extension consumes a new interval. One last pass confirms closure.
        for _ in range(len(c)+1):
            step = np.maximum(end, np.max(np.where(low < end-1.e-10, high, 0.), axis=1, keepdims=True))
            if np.array_equal(step, end):
                break
            end = step
        else:
            raise ValueError("failed to connect the forbidden intervals")
        radii.extend(end[:, 0])
    radius = min(radii)-1.e-7
    check(radius > 0., "no excluded disk")
    bound = body["volume"]/(body["length"]*.5*np.sqrt(3.)*radius**2)
    return dict(disk_A=radius, upper=bound)


def span(i, j):
    return 1.-gcd(i, j, 12)/12.


def witness(body, result):
    ij = result["shift"]
    v = np.array(result["basis"])
    check(tuple(ij) in SHIFTS and v.shape == (2, 2) and np.linalg.det(v) > 0., "wrong shifted basis")
    lengths = np.linalg.norm(v, axis=1)
    check(lengths[0] <= lengths[1]+1.e-8 and abs(v[0]@v[1]) <= .5*lengths[0]**2+1.e-7, "unreduced lattice")
    area = np.linalg.det(v)
    period = body["period"]
    width = span(*ij)
    phi = body["volume"]/(period*area)
    def edge(a):
        m = int(np.floor(a/period-width))
        check(m >= 1 and (m+width)*period <= a, "strip too narrow")
        return phi*(m*period/a)
    return dict(**result, area=area, fraction=phi, span=width, nm16=edge(160.), nm32=edge(320.))


def explicit(body, result, stretch):
    """Independent exhaustive enumeration up to the smaller of the observed and proven image cutoffs."""
    check(1. <= stretch <= STRETCH, "wrong extension")
    a, r = body["xyz"], body["radii"]
    lateral, period = np.array(result["basis"]), body["period"]/stretch
    v = np.array([[period, 0., 0.], [result["shift"][0]*period/12., *lateral[0]],
                  [result["shift"][1]*period/12., *lateral[1]]])
    v[:, 2] *= stretch
    bridge = r[:, None]+r[None, :]
    # Start with the exact axial neighbor and bound every omitted image by projection on the dual basis.
    best = np.min(cdist(a+v[0], a)/bridge)
    reach = np.ptp(a, axis=0)+best*np.max(bridge)
    limits = np.floor(reach@abs(np.linalg.inv(v))+1.e-8).astype(int)
    entries = np.array(list(product(*(range(-m, m+1) for m in limits))))
    keep = np.any(entries, axis=1)
    rows = (entries[keep]@v)
    for vec in rows[np.all(abs(rows) <= reach, axis=1)]:
        best = min(best, np.min(cdist(a+vec, a)/bridge))
    check(best >= 1.-1.e-8, "overlapping construction")
    return best


def interval(body, result):
    """Include every possible contacting image over the entire stretch interval."""
    a, r, period = (body[k] for k in ("xyz", "radii", "period"))
    lateral = np.array(result["basis"])
    v = np.array([[period, 0., 0.], [result["shift"][0]*period/12., *lateral[0]],
                  [result["shift"][1]*period/12., *lateral[1]]])
    reach = (np.ptp(a, axis=0)+2.*max(r))*[STRETCH, 1., 1.]
    bounds = np.floor(reach@abs(np.linalg.inv(v))+1.e-8).astype(int)
    entries = np.array(list(product(*(range(-m, m+1) for m in bounds))))
    rows = entries[np.any(entries, axis=1)]@v
    delta = a[:, None]-a[None, :]
    squared = (r[:, None]+r[None, :])**2

    def verify(vec, start, stop, level):
        x, y, z = vec
        ends = np.array([[x/u, y, z*u] for u in (start, stop)])
        gap = np.maximum(np.maximum(np.min(ends, axis=0)-delta, delta-np.max(ends, axis=0)), 0.)
        if np.min(np.sum(gap*gap, axis=2)-squared) > 1.e-9:
            return level
        check(level < 18, "unresolved image on the loaded path")
        mid = .5*(start+stop)
        return max(verify(vec, start, mid, level+1), verify(vec, mid, stop, level+1))

    return max((verify(vec, 1., STRETCH, 0) for vec in rows if np.all(abs(vec) <= reach+1.e-8)), default=0)


def inspect(body, row):
    check((row["seed"], row["index"]) == (body["seed"], body["index"]) and
          [tuple(x["shift"]) for x in row["placements"]] == SHIFTS, "missing placement or identity")
    all_cases = [witness(body, x) for x in row["placements"]]
    bound = disk(body)
    flat = all_cases[0]
    check(flat["fraction"] <= bound["upper"], "flat cell violates exclusion")
    half = max(t["fraction"] for t in all_cases if all(z in (0, 6) for z in t["shift"]))
    chosen = {}
    lookup = {}
    for k in ("flat", "fraction", "nm16", "nm32"):
        best = flat if k == "flat" else max(all_cases, key=lambda t: t[k])
        label = tuple(best["shift"])
        if label not in lookup:
            lookup[label] = dict(**best, rest=explicit(body, best, 1.), loaded=explicit(body, best, STRETCH),
                                 depth=interval(body, best))
        chosen[k] = lookup[label]
    return dict(seed=body["seed"], index=body["index"], P=body["period"], volume=body["volume"],
                **bound, half=half, **chosen)


def analyze(raw):
    import json
    header, *rows = [json.loads(line) for line in raw.splitlines()]
    check(header == ev["report"]("room-scan", INPUTS, n=N, stretch=STRETCH, ratios=16, angles=13, rolls=N//4),
          "wrong source or angular rules")
    data = [inspect(b, r) for b, r in zip(structures(), rows, strict=True)]
    upper = np.array([t["upper"] for t in data])
    flat = np.array([t["flat"]["fraction"] for t in data])
    half = np.array([t["half"] for t in data])
    best, small, large = [np.array([t[k][k] for t in data]) for k in ("fraction", "nm16", "nm32")]
    ratio = np.median([t["fraction"]["loaded"] for t in data])
    q141 = dict(dense=max(upper) < .8, target=sum(upper < .64) >= 36,
                median=np.median(upper) < .55, spread=np.ptp(upper) >= .1)
    q142 = dict(usable=max(flat) >= .4, gap=np.median(flat) < .90*np.median(upper), target=max(flat) < .64)
    q143 = dict(improvement=sum(best >= 1.20*flat) >= 24, target=sum(best >= .64) >= 12, dense=sum(best >= .8) < 12,
                odd=max(best/half) > 1.02, contact=1. <= ratio <= 1.05)
    q144 = dict(edge=any((best >= .64) & (large < .64)), dense=max(small) < .8, wide=max(large) >= .64,
                changed=any(x["fraction"]["shift"] != x["nm16"]["shift"] for x in data),
                median=np.median(large) > np.median(small))
    return ev["report"]("room", [*INPUTS, "room_scan.jsonl"], Q141=dict(score=q141, rows=data),
                        Q142=dict(score=q142), Q143=dict(score=q143), Q144=dict(score=q144))


def study():
    return analyze((D/"room_scan.jsonl").read_bytes())


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "room.json"))
