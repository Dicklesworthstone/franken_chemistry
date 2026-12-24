"""Q148. Challenge a choice of roll made at zero field with all viable quarter-degree samples."""
from itertools import groupby
from operator import itemgetter
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
reg = ev["model"]("register")
ca, load, check, EPS, STRIP, PHI = (reg[k] for k in ("ca", "load", "check", "EPS", "STRIP", "PHI"))
MONITOR = (12, 24, 64)


def possible(tensor):
    """Omit only rolls for which the inactive gap is over limit for every admissible γ and E."""
    p, chi = tensor
    angles = np.arange(1440)*np.pi/720.
    y = np.column_stack([np.zeros_like(angles), np.cos(angles), np.sin(angles)])
    z = np.column_stack([np.zeros_like(angles), -np.sin(angles), np.cos(angles)])
    projected = PHI*p@y.T
    transverse = y@chi
    a = STRIP/(3.*EPS+PHI*np.sum(y*transverse, axis=-1))
    series = 2.*a+(1.-2.*STRIP)/(3.*EPS)
    natural = 2.*a*projected/(series*3.*EPS)
    # |t| <= .1, |1-c| <= .005. Common roll rotates both strips, so the yz terms cancel at zero strain.
    shift = 10.*PHI*(.1*abs(transverse[:, :, 0])+.005*abs(np.sum(z*transverse, axis=-1)))*a/(series*3.*EPS)
    lower = np.max(abs(natural)-shift, axis=0)
    return np.flatnonzero(lower <= 10.+1.e-9).tolist()


def longest(indices, n):
    chosen = set(indices)
    check(len(indices) == len(chosen) and all(0 <= i < n for i in indices), "invalid angular samples")
    return min(n, max((len(list(rows)) for key, rows in groupby(i % n in chosen for i in range(2*n)) if key),
                      default=0))


def study():
    geom = load("room.json")["Q141"]["rows"]
    ref = load("register.json")["Q145"]["rows"]
    target = load("tripod_moments.json")["Q124"]["rows"][0]
    data = []
    for pair, source, r in zip(ca["population"]()[2], geom, ref, strict=True):
        raw, b = pair
        check(raw["seed"] == source["seed"] == r["seed"] and raw["index"] == source["index"] == r["index"],
              "pose mismatch")
        tensor = reg["tensors"]((raw, b))
        indices = possible(tensor)
        results = []
        for t in r["rows"]:
            n = t["repeats"]
            if n not in MONITOR or not (t["fits"] and t["thermal"]):
                continue
            case, phi = reg["shape"](source, n)
            check(phi >= PHI and case["dimensions"], "missing geometric rejection")
            for k in reg["SLIP"]:
                valid = []
                for j in indices:
                    units = reg["roll"](tensor, np.pi*j/720.)
                    trials = [reg["limits"](u, case, k) for u in units]
                    if all(w[-1] for w in trials):
                        valid.append(dict(j=j, volts=[q[0] for q in trials], fields=[q[1] for q in trials]))
                results.append(dict(m=n, Ks=k, winners=valid,
                                    consecutive=longest([u["j"] for u in valid], 1440)))
        data.append(dict(seed=r["seed"], index=r["index"], retained=len(indices), tests=results))
    wins = [r for r in data if any(v["winners"] for v in r["tests"])]
    q = dict(any=bool(wins), count=len(wins) < 6,
             representative=not any((r["seed"], r["index"]) == (target["seed"], target["index"]) for r in wins),
             width=all(v["consecutive"] < 5 for t in data for v in t["tests"]))
    return ev["report"]("loaded-roll", [*reg["INPUTS"], "register.json", "AXIAL_FORECAST.md"],
                        Q148=dict(score=q, groups=data))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "loaded_roll.json"))
