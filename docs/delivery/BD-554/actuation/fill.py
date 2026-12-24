"""Q153–155. Vary the number of dipoles per strip and count space for two orthogonal moving interfaces."""
from itertools import product
from math import gcd
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
ax = ev["model"]("axial")
reg, room, load, check, lat = (ax[t] for t in ("reg", "room", "load", "check", "lat"))
pv = reg["pv"]
VOLUMES = tuple(i/40. for i in range(24, 33))
INPUTS = [*ax["INPUTS"], "axial.json", "FILL_FORECAST.md"]


def cases():
    data = load("axial.json")
    for fam, raw, source in ax["raw"]["selection"]():
        name = source["name"]
        ref = data["Q149"]["groups"][name]
        b, geom = ax["setup"](fam, raw)
        tensor = reg["tensors"]((raw, b))
        scale = b["density"]*ax["so"]["g"]["charge"]/ax["fa"]["DEBYE"]
        electronic = np.array([ref["electronic_D"]]*2)*scale
        check(np.max(abs(tensor[0][:, 0]/scale-ref["axial_D"][:2])) < 1.e-7, "changed molecular axes")
        yield dict(name=name, row=raw, family=fam, body=b, geom=geom, tensor=tensor, rhf=(electronic, tensor[1]),
                   roll=data["Q152"]["groups"][name]["angle"], ref=ref, pack=data["Q151"]["groups"][name],
                   old=data["Q152"]["groups"][name]["rows"])


def selected():
    return next(c for c in cases() if c["name"] == "CN")


def design(item, n, volume):
    pitch = (n+item["pack"]["fraction"]["span"])*.1*item["pack"]["P"]
    return pv["geometry"](dict(a=pitch, v=volume, G=reg["G"], B=reg["B"]), pitch/32., True)


def basis_samples():
    table = load("lattice.json")["Q134"]["sizes"]
    return next(t["by_size"] for t in table if t["G"] == reg["G"] and t["B"] == reg["B"])


def solve(item, reference):
    def orientations(key):
        return [reg["roll"](item[key], item["roll"]+x) for x in (0., np.pi)]
    models = [orientations(k) for k in ("tensor", "rhf")]
    rows = []
    for n, v in product(reg["REPEATS"], VOLUMES):
        case = design(item, n, v)
        _, cap = reg["shape"](item["pack"], n)
        thermal = ax["thermal"](item["body"], item["tensor"], item["ref"], case["a"], reference, v)
        geometry = case["dimensions"] and case["phi"] <= cap and thermal
        for ks in reg["SLIP"]:
            scores = []
            if geometry:
                for o in models:
                    checks = [[reg["limits"](u, case, ks) for u in units] for units in o]
                    scores.append([max(x[0] for x in t) if all(x[-1] for x in t) else None for t in checks])
            else:
                scores = [[None, None], [None, None]]
            if v == .6:
                prior = next(r for r in item["old"] if r["m"] == n and r["Ks"] == ks)
                check(bool(prior["complete"]) == any(x is not None for x in scores[0]), "changed Q152 control")
            rows.append(dict(m=n, v=v, Ks=ks, room=case["phi"] <= cap, thermal=thermal, size=case["dimensions"],
                             atomic=scores[0], electronic=scores[1],
                             common=any(a is not None and b is not None for a, b in zip(*scores, strict=True))))
    return rows


def rows_in_plane(ij, basis, xyz, radius):
    """A primitive repeat parallel to z and one adjacent row along y, with the exact lateral phase retained."""
    i, j = ij
    check(gcd(i, j) == 1, "nonprimitive period")
    ref = np.array(ij)@basis
    repeat = np.linalg.norm(ref)
    z = ref/repeat
    y = np.array([z[1], -z[0]])
    rotation = np.column_stack([y, z])
    c = next((p, q) for p, q in product(range(-4, 5), repeat=2) if p*j-q*i == 1)
    v = np.array(c)@basis@rotation
    check(abs(v[0]*repeat-np.linalg.det(basis)) < 1.e-7 and v[0] > 0., "row reduction error")
    skew = v[1] % repeat
    extent = lambda t: np.max(t+radius)-np.min(t-radius)
    wy, wz = [extent(a) for a in (xyz[:, 1:]@rotation).T]
    return dict(ij=list(ij), step=list(c), rotation=rotation.tolist(), dy=v[0], dz=repeat, skew=skew, wy=wy, wz=wz)


def sites(rows, width, period, shift):
    """Place the first z center of one row against the allowed boundary, which attains a maximal count."""
    index = np.arange(rows)
    offsets = (index*shift) % period
    # Every point enters through the leading side as the common translation is swept.
    origins = (offsets[None, :]-offsets[:, None]+1.e-8) % period
    counts = np.maximum(0., np.floor((width-origins)/period)+1.).astype(int)
    pick = np.argmax(counts.sum(axis=1))
    check(np.all(origins[pick]+(counts[pick]-1)*period <= width+1.e-7), "z edge collision")
    return int(sum(counts[pick])), int(pick)


def capacity(item, n, lattice):
    record = item["pack"]
    case = design(item, n, .6)
    a, t, p = case["a"]*10., case["t"]*10., record["P"]
    dy, dz = lattice["dy"], lattice["dz"]
    count_y = int(np.floor((t-lattice["wy"]-1.e-6)/dy)+1.)
    check(count_y >= 1, "no complete row fits")
    # A is infinite in z. B is infinite in x. Neither has a second allocation of the pivot gap.
    cells, origin = sites(count_y, a-lattice["wz"]-1.e-6, dz, lattice["skew"])
    v1 = n*count_y*record["volume"]/(a*t*dz)
    v2 = cells*record["volume"]/(a*t*p)
    limit = min(v1, v2)*2.*reg["STRIP"]
    return dict(**lattice, m=n, a=a*.1, ny=count_y, nz_total=cells, offset_row=origin,
                fraction_A=v1, fraction_B=v2, overall=limit)


def trims(item):
    geom = item["geom"]
    basis = np.array(item["pack"]["fraction"]["basis"])
    dirs = [(i, j) for i, j in product(range(-3, 4), repeat=2) if gcd(i, j) == 1 and (i > 0 or i == 0 and j > 0)]
    lattices = [rows_in_plane(ij, basis, geom["xyz"], geom["radii"]) for ij in dirs]
    return [max((capacity(item, n, row) for row in lattices), key=lambda t: t["overall"])
            for n in (*reg["REPEATS"][1:], 96)]


def qualifies(row, key):
    return any(x is not None for x in row[key])


def study():
    models = list(cases())
    reference = basis_samples()
    grids = {t["name"]: solve(t, reference) for t in models}
    names = lambda k: [name for name, rows in grids.items() if any(qualifies(t, k) for t in rows)]
    cn = [t for t in grids["CN"] if qualifies(t, "atomic")]
    base = names("atomic")
    first = min((t["v"] for t in cn), default=None)
    one = dict(cn="CN" in base, only=base == ["CN"], threshold=first in (.65, .675),
               both=sum(t["v"] == .70 and t["m"] == 48 for t in cn) == 2,
               minority=len(cn) < len(grids["CN"])/2)
    other = names("electronic")
    voltages = {k: min(v for t in grids[k] for v in t["electronic"] if v is not None) for k in other}
    two = dict(spread=len(other) >= 3, long="YCN" in voltages and min(voltages, key=voltages.get) == "YCN",
               fluorine="F" not in other and "CF3" not in other,
               original=any(t["v"] == .6 and qualifies(t, "electronic") for k in other for t in grids[k]),
               shared=any(t["common"] for group in grids.values() for t in group))
    edges = trims(next(t for t in models if t["name"] == "CN"))
    capacities = {t["m"]: t["overall"] for t in edges}
    enough = [t for t in cn if t["v"] <= capacities.get(t["m"], 0.)]
    three = dict(room=max(capacities.values()) >= .7, small=max(v for m, v in capacities.items() if m < 24) < .70,
                 large=min(capacities[48], capacities[64]) >= .675, cost=len(cn) > len(enough),
                 common=any(t["common"] for t in enough))
    return ev["report"]("fill", INPUTS, Q153=dict(score=one, groups=grids), Q154=dict(score=two, best=voltages),
                        Q155=dict(score=three, edges=edges))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "fill.json"))
