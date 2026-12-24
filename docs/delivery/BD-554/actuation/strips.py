"""Q156. Place both families of CN strips at equal total polar occupation and finite width."""
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
fill = ev["model"]("fill")
ax, reg, pv, room, check, load = (fill[k] for k in ("ax", "reg", "pv", "room", "check", "load"))
INPUTS = [*fill["INPUTS"], "fill.json", "SURFACE_FORECAST.md"]
M, V = 64, .70
CODES = ("A43", "A42", "B81", "B80")


def build(item):
    lattice = next(v for v in load("fill.json")["Q155"]["edges"] if v["m"] == M)
    pose = item["pack"]["fraction"]
    step = np.array([lattice["step"], lattice["ij"]])
    rot = np.array(lattice["rotation"])
    phase = step@pose["shift"] % 12
    v = step@pose["basis"]@rot
    check(item["name"] == "CN" and lattice["ij"] == [0, 1] and list(phase) == [8, 8]
          and abs(v[1, 0]) < 1.e-8 and abs(v[0, 0]-lattice["dy"]) < 1.e-8 and abs(v[1, 1]-lattice["dz"]) < 1.e-8,
          "different row basis")
    # Normalize the transverse stagger to half a z repeat and retain its actual axial phase.
    count = int(np.rint(v[0, 1]/v[1, 1]-.5))
    check(abs(v[0, 1]/v[1, 1]-.5-count) < 1.e-9, "non-half row")
    phase[0] = (phase[0]-count*phase[1]) % 12
    body = item["geom"]
    xyz = body["xyz"].copy()
    xyz[:, 1:] = xyz[:, 1:]@rot
    case = fill["design"](item, M, V)
    return dict(case=case, a=case["a"]*10., t=case["t"]*10., rotation=rot, phase=phase.tolist(), dy=lattice["dy"],
                dz=lattice["dz"], body=dict(body, xyz=xyz), charge=np.array(item["family"]["record"]["charges_e"]))


def array(root, code):
    check(code in CODES, "unknown strip")
    body, a, t, dy = (root[k] for k in ("body", "a", "t", "dy"))
    phi = root["case"]["phi"]
    unit = body["volume"]
    first = code.startswith("A")
    n = int(code[1:])
    yrows = n if first else 43
    if first:
        p = body["period"]
        dz = unit*M*yrows/(a*t*phi)
        normal, period, layers = p/3., 3.*dz, 3*M
        groups = 3*M*yrows
    else:
        dz = root["dz"]
        p = unit*n*yrows/(a*t*phi)
        normal, period, layers = dz, p, n
        groups = n*yrows
    check(abs(groups*unit/(a*t*period)-phi) < 1.e-9, "density mismatch")
    return dict(code=code, first=first, p=p, dz=dz, layers=layers, normal=normal, period=period, count=groups,
                rows=yrows, dy=dy)


def rows(root, system):
    """Column offsets in (normal to sliding face, y, sliding) order. One image of each molecule along slip."""
    n, m, dz = system["layers"], system["rows"], system["dz"]
    j, k = np.indices((m, n))
    dy, phase = root["dy"], root["phase"]
    y = (j-.5*(m-1))*dy
    if system["first"]:
        # For each successive third of the axial pitch, solve for the translated row along z.
        check(phase[1] == 8 and phase[0] % 4 == 0, "unexpected third-period assignment")
        u = (2*(k-j*(phase[0]//4))) % 3
        z = (u+.5*j) % 3
        axial = (k-.5*(n-1))*system["normal"]
        slip = z*dz
        check(np.all((j*phase[0]+u*phase[1]-4*k) % 12 == 0), "incorrect A registry")
    else:
        u = k-j//2
        axial = (k-.5*(n-1)+.5*(j % 2)-.25)*dz
        slip = ((j*phase[0]+u*phase[1]) % 12)*(system["p"]/12.)
    check(slip.min() >= 0. and slip.max() < system["period"], "periodic images miscounted")
    return np.stack([axial, y, slip], axis=-1)


def atoms(root, strip):
    axes = (0, 1, 2) if strip["first"] else (2, 1, 0)
    p = root["body"]["xyz"][:, axes].copy()
    r = root["body"]["radii"]
    # Place the center of each occupied atomic envelope on its row center.
    return p-.5*(np.max(p+r[:, None], axis=0)+np.min(p-r[:, None], axis=0))


def geometry(root, strip):
    loc, xyz = rows(root, strip), atoms(root, strip)
    body = dict(root["body"], period=strip["p"])
    r = body["radii"]
    dz, dy = strip["dz"], strip["dy"]
    witness = dict(basis=[[dy, .5*dz], [0., dz]], shift=root["phase"])
    # A and B use the same one-site parent lattice. The finite strips retain a subset.
    rest = room["explicit"](body, witness, 1.)
    end, depth = rest, 0
    if strip["first"]:
        end = room["explicit"](body, witness, room["STRETCH"])
        depth = room["interval"](body, witness)
    extent = np.max(xyz+r[:, None], axis=0)-np.min(xyz-r[:, None], axis=0)
    length = room["STRETCH"] if strip["first"] else 1.
    gap = (root["a"]-np.ptp(loc[:, :, 0]))/length-extent[0]
    lateral = root["t"]-np.ptp(loc[:, :, 1])-extent[1]
    check(loc.shape[:2] == (strip["rows"], strip["layers"]) and np.prod(loc.shape[:2]) == strip["count"]
          and np.allclose(np.diff(loc[:, :, 0], axis=1), strip["normal"], atol=1.e-9),
          "rows or pitch mismatch")
    return dict(**strip, rest=rest, loaded=end, clearance_A=gap, y_A=lateral, depth=depth)


def tests(item, root):
    case, r = root["case"], root["rotation"]
    angle = np.arctan2(r[1, 0], r[0, 0])
    prior = next(v for v in load("fill.json")["Q153"]["groups"]["CN"] if v["m"] == M and v["v"] == V)
    check(prior["common"] and case["dimensions"], "changed prototype")
    results = []
    for name in ("tensor", "rhf"):
        for model, u in zip(reg["MODELS"], reg["roll"](item[name], angle), strict=True):
            result = [reg["limits"](u, case, ks) for ks in reg["SLIP"]]
            results.append(dict(name=name, model=model, tests=result))
    return results


def study():
    item = fill["selected"]()
    root = build(item)
    records = [geometry(root, array(root, code)) for code in CODES]
    controls = tests(item, root)
    score = dict(rest=min(x["rest"] for x in records) >= 1., stretch=min(x["loaded"] for x in records[:2]) >= 1.,
                 normal=all(min(x["clearance_A"], x["y_A"]) >= 0. for x in records),
                 small=min(x["rest"] for x in records) < 1.02,
                 motion=all(v[-1] for t in controls for v in t["tests"]))
    return ev["report"]("strips", INPUTS, Q156=dict(score=score, geometry=root["case"], phase=root["phase"],
                                                   rows=records, controls=controls))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "strips.json"))
