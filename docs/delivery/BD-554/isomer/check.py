"""Recheck both trials from original files. Run after scoring and keep inputs outside Git."""
import json
import sys
from hashlib import sha256
from math import fsum, isclose, log
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import itertools

import candidate
import chain
import chain_score
import score
import sensitivity
import trial
from trial import R, require

ORIGINAL_CANDIDATE = "689a958421535614fa9e9d4c0226efc227124c3883256ffdf4084c8b5e95947c"


def agrees(x, y):
    require(isclose(x, y, abs_tol=1e-7), "independent calculation disagrees")


def wire(result):
    """Exactly the bytes written by trial.dump. In particular False cannot become 0."""
    return (json.dumps(result, sort_keys=True, allow_nan=False, separators=(",", ":"))+"\n").encode()


def check_candidate(raw, recipe, training):
    """Check the weighed recipe independently and retain the original, explicitly labelled replay."""
    a, b, f = (recipe[k] for k in ("x8_in_A", "x12_in_B", "A_in_pool"))
    prior = sha256(raw).hexdigest() == ORIGINAL_CANDIDATE
    expected = {**recipe, "tests": {}}
    if prior:
        print("Historical candidate only. Off-nominal corners used mole share. See docs/rigor/INDICATOR.md.")
        expected.pop("corner_basis")
    for name, values in recipe["tests"].items():
        cards = [p for n in (8, 12) for p in chain.components((n, n+6), training)[1][name]]
        mass = [p.g_mol for p in cards]
        corners, old = [], []
        for da, db, df in itertools.product((-candidate.TOL, candidate.TOL), repeat=3):
            left, right, w = a+da, b+db, f+df
            na = w/(mass[0]*left+mass[1]*(1-left))
            nb = (1-w)/(mass[2]*right+mass[3]*(1-right))
            share = na/(na+nb)
            corners.append(candidate.prediction(cards, left, right, share))
            if prior:
                old.append(candidate.prediction(cards, left, right, w))
        for col, (low, high) in zip(zip(*corners, strict=True), values["corner_span_C"], strict=True):
            agrees(min(col), low)
            agrees(max(col), high)
        expected["tests"][name] = dict(values)
        if prior:
            expected["tests"][name]["corner_span_C"] = [[min(c), max(c)] for c in zip(*old, strict=True)]
    require(raw == wire(expected), "changed replay candidate.json")


def verify(work):
    q = work/"quarantine"
    grid = work/"locked"
    first = score.score(q, grid/"curves.json")
    second = chain_score.audit(q, grid/"chain.json")
    recipe = candidate.screen(q/"acids.json")
    for path, result in [(q/"scores.json", first), (q/"audit.json", second)]:
        require(path.read_bytes() == wire(result), "changed replay "+path.name)

    # Without the outcome file, the target is absent from trial.pure_inputs. Identify
    # unexpected component keys after opening. The supplemental result cannot count as coverage.
    data = trial.pure_inputs(q)
    bank = trial.library(data)
    target = first["panels"][trial.TARGET]
    require(target["excluded"] == {"DG": 15, "GP": 15} and not target["pass"], "coverage")
    try:
        panel = json.loads((grid/"curves.json").read_bytes())["panels"][trial.TARGET]
    except (ValueError, KeyError, TypeError) as exc:
        raise ValueError("invalid frozen panel") from exc
    for pair in target["excluded"]:
        panel[pair] = {"crossing": trial.model.minimum([bank[k] for k in pair], "ideal")}
    diag = score.panel(q, trial.TARGET, bank, panel)
    print("Post-reveal only, C6 in place of C8", diag["n"], diag["within_3K"], diag["mae_K"])
    rows = 0
    for paper, out in first["panels"].items():
        obs = score.observations(q, paper)
        require(set(out["pairs"]) | set(out["excluded"]) == set(obs), "dropped pair")
        require(out["all_interior"]+out["endpoints"] == sum(len(values[0]) for values in obs.values()), "lost row")
        for pair, item in out["pairs"].items():
            pts, te, _ = obs[pair]
            cards = [(bank if paper == trial.TARGET else data[paper])[k] for k in pair]
            for (x, y, phase), row in zip([pt for pt in pts if 0 < pt[0] < 1], item["errors"], strict=True):
                values = [c["h"]/(c["h"]/c["tm"]-R*log(z)) for c, z in zip(cards, (x, 1-x), strict=True)]
                agrees(max(values)-y, row["ideal"])
                require((pair[values.index(max(values))] == phase) == row["correct"], "solid")
                rows += 1
            # At the predicted eutectic the saturation ceilings sum to one.
            agrees(sum(trial.capacities(te+item["eut_error_K"], dict(zip(pair, cards, strict=True))).values()), 1)
    require(rows == 212, "diacid coverage")
    print("First trial and auxiliaries", rows, "interior rows with predictions, 30 uncovered")

    pure = q/"acids.json"
    training = chain.references(pure)
    check_candidate((work/"candidate.json").read_bytes(), recipe, training)
    pdf, arc = chain_score.original(q/"source.pdf"), chain_score.archive(q/"target2.json")
    for k in (8, 10, 12, 14):
        ids = k, k+6
        train, cards = chain.components(ids, training)
        require(not set(ids) & set(train), "target entered training")
        altered = dict(training)
        for n in ids:
            key = chain.smiles(n)
            altered[key] = chain.estimates.Solid(chain.estimates.structure(key)[2], 280., 7000.)
        require(chain.components(ids, altered) == (train, cards), "target influence")
    for label, obs in (("original_tables", pdf), ("as_archived", arc)):
        summary = second[label]
        residuals = []
        for n, points in obs.items():
            _, arms = chain.components((n, n+6), training)
            for x, observed, _ in points:
                if 0 < x < 1:
                    roots = [p.fusion_J_mol/(p.fusion_J_mol/p.tm_K-R*log(z))
                             for p, z in zip(arms["neighbor"], (float(x), float(1-x)), strict=True)]
                    residuals.append(max(roots)-float(observed))
        require(len(residuals) == summary["n"] == 33, "partial paper")
        agrees(fsum(map(abs, residuals))/len(residuals), summary["mae_K"]["neighbor"])
        require(sum(abs(e) <= 3 for e in residuals) == summary["within_3K"], "hit rate")
        print(label, summary["n"], summary["within_3K"], summary["mae_K"]["neighbor"])
    require(sum(r["table_only"] for r in second["discrepancies"].values()) == 2, "table differences")
    require(len(second["as_archived"]["endpoint_conflicts"]) == 5, "label conflicts")

    a, b, f = (recipe[k] for k in ("x8_in_A", "x12_in_B", "A_in_pool"))
    agrees(14-6*a, 18-6*b)
    agrees(fsum(recipe["mass_fractions"][0][:2]), f)
    for fractions in recipe["mass_fractions"]:
        agrees(sum(fractions), 1)
    for n, x in ((8, a), (12, b)):
        ordered = [(float(z), float(y)) for z, y, _ in pdf[n]]
        lo, hi = next((l, h) for l, h in itertools.pairwise(ordered) if l[0] <= x <= h[0])
        print("Post-reveal interpolation only, C", n, lo[1]+(hi[1]-lo[1])*(x-lo[0])/(hi[0]-lo[0])-273.15)
    require(recipe["rank"][1:] == [64, 35] and recipe["n_commands"] == 6039, "changed design")
    stress = sensitivity.compare(q)
    require((work/"sensitivity.json").read_bytes() == wire(stress), "changed sensitivity replay")
    require(stress["counts"] == {"all_targets": 10, "gap_and_order": 21, "split_35": 22, "joint": 0},
            "changed multi-input screen")
    results = stress["selected_C"]
    require(all(row["pool"] < 35 < row["mirror"] and row["mirror_gap"] > 6 for row in results.values()),
            "mirror control")
    for name in ("neighbor", "affine"):
        agrees(results[name]["pool"], recipe["tests"][name]["nominal_C"][0])
    require(results["donor"]["equal"] < 35 < results["neighbor"]["equal"], "equal-control disagreement")
    print("Five input sets, joint passes", stress["counts"]["joint"], "of", stress["n"])
    print("Passed. Estimates only. No physical validation.")


if __name__ == "__main__":
    verify(Path(sys.argv[1]))
