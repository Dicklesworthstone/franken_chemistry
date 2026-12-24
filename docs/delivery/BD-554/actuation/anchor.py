"""Q17. Response of two explicitly placed terminal atoms with centered or offset attachments."""
import json
from math import isfinite, pi
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.special import softmax

HERE = Path(__file__).resolve().parent
evaluate = runpy.run_path(str(HERE/"evaluate.py"))
drive = evaluate["model"]("drive")
check, KT, CELL = [drive[k] for k in ("check", "KT", "CELL")]
NA, D = (drive["grid"][k] for k in ("NA", "D"))
FILES = ("ANCHOR_FORECAST.md", "anchor_identities.json", "terminals.json")
NAMES = ("N1-core", "Ph-45", "N1-45", "N2-45", "N2-44")


def load():
    return read("terminals.json", "anchor_identities.json", NAMES)


def read(trace, inventory, names):
    data = evaluate["replay"]["envelope"](trace)
    ids = json.loads((HERE/inventory).read_bytes())
    rows = data["records"]
    check(data["schema"] == "quiet.terminals.v1" and data["inventory_sha256"] ==
          evaluate["sha"](inventory) and tuple(r["name"] for r in rows) == names and
          [(r["name"], r["id"]) for r in rows] == [(r["name"], r["id"]) for r in ids["molecules"]],
          "terminal rosters disagree")
    for row in rows:
        check([g["bins"] for g in row["grids"]] == [48, 96], "missing resolution")
        for g in row["grids"]:
            n = g["bins"]
            samples = g["samples"]
            check(len(samples) == n//2 and
                  all(r["deg"] == (i+.5)*360./n and 1 <= r["successes"] <= 2 and
                      0 <= r["error_deg"] <= .15 and -.05 <= r["energy_kJ_mol"] < 250 and
                      len(r["ends_A"]) == len(row["ends"]) for i, r in enumerate(samples)),
                  "incomplete, inconsistent or unresolved terminal samples")
    return {r["name"]: r for r in rows}


def ensemble(grid):
    positive = np.array([r["energy_kJ_mol"] for r in grid["samples"]])*1000/(NA*KT)
    return np.r_[positive[::-1], positive]


def coordinates(grid, h, alternate=False, span=10., projected=False):
    """Positive h puts a rigid extension above the terminal on the fixed ring, along field +v."""
    check(isfinite(h) and -10. <= h <= 10. and 5. <= span <= 40., "offset or scale out of range")
    samples = grid["samples"]
    endpoints = np.asarray([r["ends_A"] for r in samples])
    check(endpoints.shape == (grid["bins"]//2, 2, 3), "two complete terminals required")
    positive = endpoints[:, 1, :] - endpoints[:, 0, :]
    chord = np.concatenate((positive[::-1]*[1., 1., -1.], positive))
    lengths = np.linalg.norm(chord - np.array([0., 0., h]), axis=1)
    check(np.isfinite(lengths).all() and min(lengths) >= 3., "invalid attachment length")
    e = (chord[:, 2] if projected else -lengths)/span
    energy = ensemble(grid)
    mv = np.array([r["alternate_D" if alternate else "mu_D"][2] for r in samples])
    mu = D*np.r_[-mv[::-1], mv]
    return 2*pi/grid["bins"], energy, e, mu


def case(row, h=3., *, fine=False, alternate=False, span=10., volume=1., diffusion=1.e4, projected=False,
         hz=10., tension=50000., modulus=15.e6, fixed_b=None, finite=False):
    check(.5 <= volume <= 8., "volume outside study")
    g = row["grids"][int(fine)]
    features = coordinates(g, h, alternate, span, projected)
    _, u, strain, moment = features
    weights = softmax(-u)
    d0 = (strain-weights@strain)@(weights*(moment-weights@moment))/KT
    b = volume*CELL
    d, c, chi = drive["susceptibility"](*features, False, diffusion, hz, modulus, tension, b)
    result = dict(name=row["name"], hz=hz, diffusion=diffusion, half=False, bins=g["bins"], h_A=h,
                  span_A=span, cell_nm3=volume, Y_MPa=modulus*1.e-6, alternate=alternate, projected=projected,
                  zero_pm_V=d0*1.e12, min_A=None if projected else min(-span*strain),
                  max_A=None if projected else max(-span*strain),
                  mean_A=None if projected else -span*(weights@strain),
                  **drive["ports"](d, c, chi, hz, tension, fixed_b))
    if finite:
        result["finite"] = drive["finite_response"](*features, result, volume=b)
    return result


def occupancy(row, fine=False):
    g = row["grids"][int(fine)]
    n = g["bins"]
    w = softmax(-ensemble(g))
    return dict(name=row["name"], bins=n, probability=float(w[n//4:3*n//4].sum()),
                largest_start_gap_kJ_mol=max(r["gap_kJ_mol"] for r in g["samples"]),
                worst_error_deg=max(r["error_deg"] for r in g["samples"]),
                accepted=sum(r["successes"] for r in g["samples"]))


def study():
    rows = load()
    names = NAMES[1:]
    half = [occupancy(r, fine) for fine in (False, True) for r in rows.values()]
    cases = {(k, h): case(rows[k], h, finite=k == "N2-45" and h == 3.) for k in names for h in (0., 3., -3.)}
    a, p, axial = [cases[k, 3.] for k in ("N2-45", "Ph-45", "N2-44")]
    key = "zero_pm_V"
    symmetry = all(abs(cases[k, 0.][key]) < .01 and
                   abs(cases[k, 3.][key]+cases[k, -3.][key]) < .01 for k in names)
    scores = dict(pyridyl=half[0]["probability"] > .60, symmetric=abs(half[3]["probability"]-.5) < .02,
                  parity=symmetry, signed=a[key] > 100., isomer=a[key] > 5*abs(axial[key]),
                  passive=not a["slack"] and a["output_J_m3"] > 50.,
                  slow=p["output_J_m3"] < .5*a["output_J_m3"])
    controls = [case(rows[k], fine=True) for k in names]
    controls += [case(rows[k], alternate=True) for k in names]
    sensitivity = [case(rows["N2-45"], **change) for change in (
        dict(projected=True), dict(span=a["mean_A"]), dict(span=20., volume=2.), dict(volume=2.),
        dict(h=1.), dict(h=2.), dict(h=4.), dict(h=6.), dict(modulus=1.e6), dict(diffusion=100.),
        dict(diffusion=1.e3), dict(diffusion=1.e5), dict(diffusion=1.e6), dict(tension=2.e4),
        dict(h=-3., fixed_b=a["B_Pa_s"]), dict(fine=True, finite=True))]
    result = dict(score=scores, half_turn=half, cases=list(cases.values()), controls=controls, sensitivity=sensitivity)
    return evaluate["report"]("anchor", FILES, Q17=result)


if __name__ == "__main__":
    sys.exit(evaluate["cli"](__doc__, study, "anchor.json"))
