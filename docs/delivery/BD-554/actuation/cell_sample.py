"""Q86. Sample the allowed portion of an azimuth grid with continuous axial slide."""
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.special import logsumexp

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
grid = ev["model"]("clear_cells")
ew, cell, check, D, P = (grid[k] for k in ("ew", "cell", "check", "D", "P"))


def draw(arcs, seed):
    check(len(arcs) > 0 and 0 < seed <= 100000, "unknown conditional distribution")
    a, b, start, end = np.asarray(arcs).T
    check(np.all((end > start) & (start >= 0.) & (end <= P)), "invalid axial intervals")
    lengths = end-start
    edges = np.cumsum(lengths)
    values = np.random.Generator(np.random.PCG64(seed)).random(64)*edges[-1]
    i = np.searchsorted(edges, values, side="right")
    slides = end[i]-(edges[i]-values)
    check(np.all((slides >= start[i]-1.e-10) & (slides < end[i]+1.e-10)), "invalid conditional draws")
    return np.column_stack((a[i], b[i], slides))


def sample(geom, item, q, i, j, arcs):
    seed = 50309+100*i+j
    values = draw(arcs, seed)
    opposite = item["opposite"]
    box = cell["angular_boxes"](geom, opposite, D)
    rows, errors = [], []
    for index, (a, b, slide) in enumerate(values):
        center = a, b, slide/P, P
        low = box(center, (0.,)*4)[0]
        check(low >= 1.-1.e-10, "sample violates contact constraint")
        x, y = cell["coordinates"](geom, center, opposite)
        xyz = np.array([x, y+[slide, D, 0.]])
        energies = []
        for charges in q:
            primary = ew["periodic"](xyz, charges, alpha=.29, cut=6.2)["conducting"]
            if index % 16 == 0:
                errors.append(abs(primary-ew["periodic"](xyz, charges)["conducting"]))
            energies.append(primary)
        rows.append([a, b, slide, low, *energies])
    check(max(errors) < 1.e-7, "energy change under resplitting")
    return dict(seed=seed, draws=rows, error=max(errors))


def weights(energies, fraction):
    u = np.asarray(energies, float)
    check(0. < fraction <= 1. and u.ndim == 1 and u.size > 0 and np.isfinite(u).all(), "invalid weighting")
    logs = -2.*u
    z = logsumexp(logs)
    w = np.exp(logs-z)
    return dict(logZ=np.log(fraction)+z-np.log(u.size), logMean=np.log(fraction)-2.*u.mean(),
                effective=1./(w@w), largest=w.max(), min_u=u.min(), max_u=u.max(), mean_u=u.mean())


def compare(same, opposite, charge):
    def summarize(r):
        vals = np.array([q["draws"] for q in r["blocks"]])[:, :, 4+charge]
        check(vals.shape == (4, 64), "missing energy samples")
        return weights(vals.ravel(), r["fraction"]), [weights(u, r["fraction"])["logZ"] for u in vals]
    p, a = summarize(same)
    n, b = summarize(opposite)
    blocks = np.array(a)-b
    delta = p["logZ"]-n["logZ"]
    consistent = min(blocks) > 0. or max(blocks) < 0.
    reasons = []
    if not consistent:
        reasons.append("block signs")
    if min(p["effective"], n["effective"]) < 20.:
        reasons.append("weight concentration")
    if max(same["grid_change"], opposite["grid_change"]) > .10:
        reasons.append("clearance quadrature")
    return dict(seed=same["seed"], charge=charge, log_ratio=delta,
                mean_substitution=p["logMean"]-n["logMean"], geometric=np.log(same["fraction"]/opposite["fraction"]),
                blocks=blocks.tolist(), consistent=consistent, unresolved=reasons, parallel=p, opposite=n)


def study():
    prior = ev["replay"]["envelope"]("clear_cells.json")["Q85"]["cases"]
    raw = cell["wd"]["t"]["nb"]["inv"]["read"]()["RFM-5"]
    models = [np.array([q, q]) for q in raw["charges_e"]]
    draws = []
    source = list(cell["source"]())
    for i, r in enumerate(prior):
        geom, _, old = source[i//2]
        check(old["seed"] == r["seed"] and r["opposite"] == bool(i % 2), "wrong placement order")
        arcs, _ = grid["allowed"](geom, r["opposite"], 64, 1.)
        fraction = grid["measure"](arcs, 64)
        check(abs(fraction/r["fine"]-1.) < 1.e-9, "different geometry measure")
        blocks = [sample(geom, r, models, i, j, arcs) for j in range(4)]
        draws.append(dict(seed=r["seed"], opposite=r["opposite"], fraction=fraction,
                          grid_change=r["grid_change"], blocks=blocks))
    results = [compare(draws[i], draws[i+1], c) for i in (0, 2) for c in range(2)]
    score = dict(first=results[0]["log_ratio"] < 0., second=results[2]["log_ratio"] < 0.,
                 charges=max(results[k]["log_ratio"] for k in (1, 3)) < 0.,
                 mean=any(r["log_ratio"]*r["mean_substitution"] < 0. for r in results),
                 effective=any(min(r["parallel"]["effective"], r["opposite"]["effective"]) < 20. for r in results),
                 blocks=any(not r["consistent"] for r in results))
    return ev["report"]("cell-sample", ["ENSEMBLE_FORECAST.md", "clear_cells.json", "width.json", "ewald.json",
                                       "mesogens.json", "mesogen_identities.json", "inventory.json", "coupled.json"],
                        Q86=dict(score=score, results=results, draws=draws,
                                 columns=["alpha_rad", "beta_rad", "slide_A", "clearance", "MMFF_kBT", "Gast_kBT"]))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "cell_sample.json"))
