"""Q157–160. Fourier pair energies of finite rows against a crystal periodic only along slip."""
import argparse
import json
import os
from pathlib import Path
import runpy
import sys
from time import monotonic

import numpy as np
from scipy.special import k0

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
st = ev["model"]("strips")
check = st["check"]
INPUTS = [*st["INPUTS"], "SURFACE_FORECAST.md", "strips.json"]
SCALE = 4184.e20/6.02214076e23
COULOMB = 8.9875517923e9*1.602176634e-19**2*1.e10*6.02214076e23/4184./3.
CUTOFFS = (34., 50.)
CONTACTS = (("A43", "A43"), ("B81", "B81"), ("A43", "A42"), ("B81", "B80"))


def power(k, rho):
    """Transforms of (ρ²+s²)^−3 and ^−6 over the whole sliding line."""
    x = k*rho
    base = np.pi*np.exp(-x)/rho
    sq = 1./rho**2
    sixth = base*(3.+x*(3.+x))*sq**2/8.
    twelfth = base*(945.+x*(945.+x*(420.+x*(105.+x*(15.+x)))))*sq**5/3840.
    return sixth, twelfth


def tables(root, a, b):
    left, right = (st["array"](root, key) for key in (a, b))
    check(left["first"] == right["first"] and left["normal"] == right["normal"], "different side axes")
    first, second = (st["rows"](root, strip) for strip in (left, right))
    dx = root["a"]+second[None, :, 0, 0]-first[:, None, -1, 0]
    dy = second[None, :, 0, 1]-first[:, None, -1, 1]
    # Aggregate the phases of all molecules with a shared lateral location before atomic evaluation.
    index = np.stack((dx, dy), axis=2).reshape(-1, 2)
    _, ids, labels = np.unique(np.rint(1.e8*index), return_index=True, return_inverse=True, axis=0)
    points = index[ids]
    check(np.max(abs(points[labels]-index)) < 1.e-8, "face grouping error")
    atom = st["atoms"](root, left)
    delta = (atom[None, :, :]-atom[:, None, :]).reshape(-1, 3)
    cutoff = np.min(dx)+np.min(delta[:, 0])
    r = root["body"]["radii"]
    radius = (r[:, None]+r[None, :]).ravel()
    charge = np.stack([np.outer(q, q).ravel() for q in root["charge"]])
    check(cutoff > 2. and np.max(abs(np.sum(root["charge"], axis=1))) < 1.e-8, "close or charged surface")
    return dict(left=left, right=right, x=points[:, 0], y=points[:, 1], labels=labels,
                q=charge, radius=radius, atom=delta, bound=cutoff, thickness=root["t"],
                phases=(first[:, ::-1, 2], second[:, :, 2]))


def pairs(system, k, cutoff=CUTOFFS[-1]):
    x, y, delta = (system[key] for key in ("x", "y", "atom"))
    reach = cutoff/k
    pitch = system["left"]["normal"]
    ma, mb = system["phases"]
    left = np.exp(-1.j*k*ma)
    right = np.exp(1.j*k*mb)
    valid = np.zeros_like(x, dtype=bool)
    groups, weights = [], []
    for offset in range(ma.shape[1]+mb.shape[1]-1):
        if system["bound"]+offset*pitch > reach+1.e-8:
            break
        lo, hi = max(0, offset+1-mb.shape[1]), min(ma.shape[1], offset+1)
        # For each pair of y rows the column indices i+j=offset have the same normal separation.
        phase = left[:, lo:hi]@right[:, offset+1-hi:offset+1-lo][:, ::-1].T
        coeff = np.zeros(len(x), dtype=complex)
        np.add.at(coeff, system["labels"], phase.ravel())
        gap = x+offset*pitch
        valid[:] = np.hypot(gap+np.min(delta[:, 0]),
                            np.maximum(0., abs(y)-np.max(abs(delta[:, 1])))) <= reach+1.e-8
        groups.extend(np.column_stack((gap[valid], y[valid])))
        weights.extend(coeff[valid])
    return np.array(groups).reshape(-1, 2), np.asarray(weights)


def harmonic(system, k, cuts=CUTOFFS):
    """Return the positive-frequency coefficient, including the factor two for the real part."""
    off, weights = pairs(system, k, cuts[-1])
    atom = system["atom"]
    den = system["radius"]
    q = system["q"]
    signal = np.exp(1.j*k*atom[:, 2])
    result = np.zeros((len(cuts), 3), dtype=complex)
    for first in range(0, len(off), 96):
        selected = off[first:first+96]
        rho = np.hypot(selected[:, 0, None]+atom[:, 0], selected[:, 1, None]+atom[:, 1])
        ii, jj = np.nonzero(k*rho <= cuts[-1])
        r = rho[ii, jj]
        base = weights[first+ii]*signal[jj]
        coul = 2.*COULOMB*k0(k*r)
        six, twelve = power(k, r)
        vdw = .05*(twelve*den[jj]**12-2.*six*den[jj]**6)
        values = base*np.vstack([q[:, jj]*coul, vdw])
        result[0] += values[:, k*r <= cuts[0]].sum(axis=1)
        result[1] += values.sum(axis=1)
    return 2.*SCALE*result/(system["left"]["period"]*system["right"]["period"]*system["thickness"])


def spectrum(root, left, right):
    t = tables(root, left, right)
    a, b = t["left"]["period"], t["right"]["period"]
    m = int(left[1:])
    check(abs(b/a-(m-int(left != right))/m) < 1.e-10, "nonrational surface")
    count = max(m, int(np.ceil(CUTOFFS[-1]*a/(t["bound"]*2.*np.pi))))
    values = np.stack([harmonic(t, 2.*np.pi*j/a) for j in range(1, count+1)])
    return dict(left=left, right=right, repeat=a, other=b, minimum=t["bound"],
                shape=values.shape, real=values.real.tolist(), imag=values.imag.tolist())


def acquire(dest):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "choose a new SSD surface file")
    root = st["build"](st["fill"]["selected"]())
    start = monotonic()
    data = []
    for a, b in CONTACTS:
        data.append(spectrum(root, a, b))
        print(a, b, data[-1]["shape"], round(monotonic()-start, 2), "s", flush=True)
    results = ev["report"]("surface-scan", INPUTS, rows=data, cutoffs=list(CUTOFFS), unit="J/m2")
    with dest.open("x", encoding="utf8") as output:
        print(json.dumps(results, allow_nan=False, separators=(",", ":")), file=output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        acquire(args.output)
    except (ValueError, ArithmeticError, RuntimeError, TypeError, KeyError, IndexError, OSError, MemoryError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", grants=[], admitted=False,
                              reason=str(error), next="Check the facing atomic positions and summation.")), file=sys.stderr)
        sys.exit(2)
