"""Leave one whole paper out. No measured crystal labels enter a prediction for that paper."""
import json
import sys
from dataclasses import replace
from hashlib import sha256
from pathlib import Path
from statistics import mean

sys.path.insert(0, str(Path(__file__).resolve().parent))
import phase
import records
from phase import Phase, check, report

ARMS = ("ideal", "fixed", "cp", "steps", "path", "transfer")


def training(papers, excluded, k):
    """One secant fit per independent partner. Exclude all pairs of the held paper."""
    out = {}
    for name, paper in papers.items():
        for pair, curve in paper.diagrams.items():
            if pair in excluded or k not in pair:
                continue
            pts = [(x if k == pair[0] else 1-x, y) for x, y, solid in curve.points if solid == k]
            check(pair not in out, "duplicate partner", "Resolve papers sharing a binary before fitting.")
            out[pair] = (name, curve.endpoints[k], pts)
    return out


def fit(other, excluded, pure, steps):
    models = {a: {} for a in ARMS}
    audit = {}
    for k, p in pure.items():
        c = replace(p, delta_cp_J_mol_K=p.fusion_J_mol/p.tm_K)
        path = steps.get(k, ())
        models["ideal"][k] = Phase(p)
        models["fixed"][k] = Phase(replace(p, fusion_J_mol=30000.))
        models["cp"][k] = Phase(c)
        models["steps"][k] = Phase(p, path)
        models["path"][k] = Phase(c, path)
        branches = training(other, excluded, k)
        fitted = phase.calibrate(models["path"][k], [(tm, pts) for _, tm, pts in branches.values()])
        models["transfer"][k] = fitted
        audit[k] = {"effective_J_mol_K": fitted.pure.delta_cp_J_mol_K,
                    "train": {pair: [name, len(pts)] for pair, (name, _, pts) in branches.items()}}
    return models, audit


def for_paper(papers, target, steps, local=False):
    # The primary comparison preserves the old outside pure-card priorities, even on G.
    other = {k: p for k, p in papers.items() if k != target}
    held = papers[target]
    if target == records.TARGET and not local:
        pool = {k: p for paper in ("je200681k", "je400686f", records.LINEAR)
                for k, p in other[paper].pure.items()}
        pure = {k: pool[k] for k in held.pure}
    else:
        pure = held.pure
    return fit(other, set(held.diagrams), pure, steps)


def errors(pair, diagram, model):
    phases = [model[k] for k in pair]
    te, xe = phase.eutectic(phases)
    values, matches = [], 0
    for x, actual, label in diagram.points:
        t, indices = phase.liquidus(phases, [x, 1-x])
        matches += indices == (pair.index(label),)
        values.append(t-actual)
    return {"errors_K": values, "matches": matches, "eut_error_K": te-diagram.eutectic, "eut_x": xe[0]}


def summary(results):
    values = [x for row in results.values() for x in row["errors_K"]]
    hits = sum(abs(x) <= 3 for x in values)
    e = [r["eut_error_K"] for r in results.values()]
    return {"n": len(values), "hits": hits, "mae_K": mean(map(abs, values)), "bias_K": mean(values),
            "max_K": max(map(abs, values)), "crystals": sum(r["matches"] for r in results.values()),
            "pair_mae_K": mean(mean(map(abs, r["errors_K"])) for r in results.values()),
            "pairs": len(e), "eut_hits": sum(abs(x) <= 3 for x in e), "eut_mae_K": mean(map(abs, e))}


def evaluate(paper, models):
    return {arm: {pair: errors(pair, diagram, model) for pair, diagram in paper.diagrams.items()}
            for arm, model in models.items()}


def run(directory):
    papers = {k: records.read(directory, k) for k in records.PINS}
    steps = records.transitions(directory)
    fits, results = {}, {}
    for name, paper in papers.items():
        models, fits[name] = for_paper(papers, name, steps)
        results[name] = evaluate(paper, models)
    models, _ = for_paper(papers, records.TARGET, steps, local=True)
    local = evaluate(papers[records.TARGET], models)
    covered = {k: {pair: row for pair, row in arm.items() if "G" not in pair}
               for k, arm in results[records.TARGET].items()}
    pooled = {arm: {(k, pair): row for k, r in results.items() for pair, row in r[arm].items()}
              for arm in ARMS}
    groups = {**results, "same_66": covered, "local_pure": local, "all": pooled}
    metrics = {k: {arm: summary(rows) for arm, rows in result.items()} for k, result in groups.items()}
    for table in metrics.values():
        for r in table.values():
            r["screen"] = (r["mae_K"] <= 3 and 5*r["hits"] >= 4*r["n"] and 10*r["crystals"] >= 9*r["n"]
                           and r["mae_K"] < table["fixed"]["mae_K"] and r["eut_hits"] == r["pairs"])
    return report(exposed=True, summary=metrics, papers=results, calibration=fits,
                  transitions_sha256=sha256(json.dumps(steps, sort_keys=True).encode()).hexdigest())


if __name__ == "__main__":
    result = run(Path(sys.argv[1]))
    with Path(sys.argv[2]).open("x") as f:
        json.dump(result, f, sort_keys=True, allow_nan=False)
        f.write("\n")
