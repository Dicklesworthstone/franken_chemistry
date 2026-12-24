"""Construct one-site periodic packing witnesses, using all atom pairs and bounded load distortion."""
import argparse
from functools import lru_cache
import json
import os
from pathlib import Path
import runpy
import sys
from time import monotonic

import numpy as np

D = Path(__file__).resolve().parent
m = runpy.run_path(str(D/"room.py"))
ev, check, N, STRETCH, SHIFTS, COEFF = (m[k] for k in ("ev", "check", "N", "STRETCH", "SHIFTS", "COEFF"))


def exits(body):
    # Rotation of a transverse vector is bounded by asin(max singular distortion relative to identity).
    delta = np.pi/N+np.arcsin(STRETCH-1.)
    values = np.zeros((12, N))
    for offset in m["OFFSETS"]:
        if offset > 6:
            values[offset] = np.roll(values[12-offset], N//2)
            continue
        c, rr = m["circles"](body, offset, True)
        blocks = []
        for rays in np.array_split(m["directions"]()[:N//2 if offset in (0, 6) else N], 6):
            _, high = m["shadow"](c, rr, rays, delta, True)
            blocks.append(np.max(high, axis=1))
        values[offset] = np.tile(np.concatenate(blocks), 2 if offset in (0, 6) else 1)
    return values


@lru_cache(maxsize=1)
def bases():
    groups = []
    for ratio in np.arange(25, 41)*.04:
        lower = np.arccos(.5/ratio)
        for angle in np.linspace(lower, np.pi-lower, 13):
            groups.append([[1., 0.], [ratio*np.cos(angle), ratio*np.sin(angle)]])
    frames = np.array(groups)
    vectors = COEFF@frames
    angle = np.arctan2(vectors[:, :, 1], vectors[:, :, 0])
    rays = (np.rint(angle*N/(2.*np.pi)).astype(int)[:, :, None]+np.arange(0, N//2, 2)) % N
    return frames, rays, np.linalg.norm(vectors, axis=2), np.linalg.det(frames)


def find(body):
    limits = exits(body)
    frames, rays, lengths, areas = bases()
    # Outside the enumerated square of coefficients the normal projection onto one
    # of the two basis perpendiculars has length at least 4 sin(60°) in these units.
    omitted = np.max(limits)/(4.*np.sqrt(.75))
    cases = []
    for pair in SHIFTS:
        offsets = (COEFF@pair) % 12
        check(set(offsets) <= set(m["OFFSETS"]), "unexpected phase")
        goal = np.full((len(frames), rays.shape[-1]), omitted)
        for i, value in enumerate(offsets):
            goal = np.maximum(goal, limits[value, rays[:, i]]/lengths[:, i, None])
        costs = goal**2*areas[:, None]
        i, j = np.unravel_index(int(np.argmin(costs)), costs.shape)
        a = j*4.*np.pi/N
        transform = np.array([[np.cos(a), np.sin(a)], [-np.sin(a), np.cos(a)]])
        best = (goal[i, j]+1.e-5)*frames[i]@transform
        cases.append(dict(shift=list(pair), basis=best.tolist()))
    return dict(seed=body["seed"], index=body["index"], placements=cases)


def acquire(dest):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "choose a new SSD path")
    start = monotonic()
    with dest.open("x", encoding="utf8") as output:
        def emit(row):
            print(json.dumps(ev["replay"]["canonical"](row), allow_nan=False, separators=(",", ":")),
                  file=output, flush=True)
        emit(ev["report"]("room-scan", m["INPUTS"], n=N, stretch=STRETCH, ratios=16, angles=13, rolls=N//4))
        for k, body in enumerate(m["structures"]()):
            q = find(body)
            emit(q)
            if k % 6 == 0:
                print(k+1, "structures", round(monotonic()-start, 2), "s", flush=True)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("output", type=Path)
    args = p.parse_args()
    try:
        acquire(args.output)
    except (ValueError, ArithmeticError, RuntimeError, OSError, TypeError, MemoryError, IndexError, KeyError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", grants=[], admitted=False,
                              reason=str(error), next="Resolve periodic geometry before claiming a packing.")),
              file=sys.stderr)
        sys.exit(2)
