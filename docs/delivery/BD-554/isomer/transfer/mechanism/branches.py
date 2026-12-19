"""Retrospective two-solid tests. Never fit to the interior liquidus points."""

import json
import re
import sys
from collections import defaultdict
from itertools import combinations
from math import log
from pathlib import Path
from statistics import mean

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import audit
import diagnose
import excess
import phase
import records
import study
from phase import check

ACIDS = dict(
    zip(
        (
            "hexanedioic",
            "benzoic",
            "pentanedioic",
            "heptanedioic",
            "octanedioic",
            "nonanedioic",
            "decanedioic",
            "2,2-dimethylbutanedioic",
            "2,3-dimethylbutanedioic",
            "3-methylheptanedioic",
            "3-methylpentanedioic",
        ),
        "ABLPONTDSHG",
        strict=True,
    )
)
ACIDS["3-methylpenetandioic"] = "G"  # je200800f abstract. Full key and formula checked by records.read.


def pinned_json(file, digest):
    raw = audit.verify(file, digest)
    try:
        return json.loads(raw)
    except (ValueError, UnicodeError) as err:
        raise audit.DomainError("invalid pinned document", "Check the source file and archive revision.") from err


def abstracts(doc, pairs):
    """Read names in order. Numeric labels in some abstracts disagree with the x1E subscript."""
    pattern = (
        r"([\w,-]+) acid \(\d\) \+ ([\w,-]+) acid \(\d\) \([^()]*?TE\s*=\s*"
        r"([\d.]+) K, [^()]*?x1E\s*=\s*([\d.]+)"
    )
    out = {}
    for a, b, t, x in re.findall(pattern, " ".join(doc["Citation"]["sAbstract"].split())):
        i, j = ACIDS[a], ACIDS[b]
        pair = "".join(sorted((i, j)))
        check(pair not in out, "duplicate abstract entry")
        out[pair] = (float(t), float(x) if i < j else 1 - float(x))
    check(out.keys() == pairs.keys(), "abstract coverage mismatch", "Check names and original table orientation.")
    return out


def uncertainty(doc, paper, name):
    """Join compiler-expanded uncertainties to the exact validated row, including crystal."""
    ids, out = records.identify(doc), {}
    for g in doc["PureOrMixtureData"]:
        if records.model.prop(g)[0] != records.model.SLE:
            continue
        meta = g["Property"][0]["CombinedUncertainty"]
        check(
            meta["nCombUncertLevOfConfid"] == 95 and meta["sCombUncertEvaluator"] == "Data file compiler",
            "changed uncertainty convention",
        )
        a, b = [ids[i] for i in records.model.ids(g)]
        pair = "".join(sorted((a, b)))
        (solid,) = [ids[p["RegNum"]["nOrgNum"]] for p in g["PhaseID"] if p["ePhase"].startswith("Crystal")]
        for pt in g["NumValues"]:
            z = records.model.conditions(g, pt, 100 if name == records.LINEAR else 101)
            if not 0 < z < 1:
                continue
            key = (pair, z if a < b else 1 - z, records.model.value(g, pt), solid)
            unc = pt["PropertyValue"][0]["CombinedUncertainty"]
            check(
                key not in out
                and unc["nCombUncertAssessNum"] == meta["nCombUncertAssessNum"]
                and unc["nCombExpandUncertValue"] > 0,
                "ambiguous uncertainty",
            )
            out[key] = unc["nCombExpandUncertValue"]
    check(set(out) == {(k, *r) for k, d in paper.diagrams.items() for r in d.points}, "row identity drift")
    return out


def reversals(rows, dx):
    """Smallest extra symmetric temperature allowance forced by a two-row monotonicity witness."""
    witnesses = {}
    for (pair, x, t, s), (other, y, u, r) in combinations(rows, 2):
        if pair == other or s != r:
            continue
        a, b = x if s == pair[0] else 1 - x, y if r == other[0] else 1 - y
        if abs(a - b) <= 2 * dx + 1e-12 or (a - b) * (t - u) >= 0:
            continue
        du = rows[pair, x, t, s] + rows[other, y, u, r]
        gap = abs(t - u)
        key = "/".join(sorted((pair, other)))
        margin = (gap - du) / 2
        if margin > witnesses.get(key, {}).get("extra_K", 0):
            witnesses[key] = {
                "solid": s,
                "gap_K": gap,
                "combined_box_K": du,
                "extra_K": margin,
                "dx_limit": abs(a - b) / 2,
                "own_x": {pair: a, other: b},
                "warmer": pair if t > u else other,
            }
    return witnesses


def kernel(model, pair, te, xe, kind):
    """Return log activities from one convex Gibbs energy on the unit interval."""
    phases = [model[k] for k in pair]
    terms = {(0, 1): excess.interaction(pair, model, te, [xe, 1 - xe])}
    if kind == "rk":
        excess.stability(2, terms)

        def activities(x):
            g, h = excess.potential([x, 1 - x], terms)[1]
            return log(x) + g, log(1 - x) + h
    else:
        check(kind == "joined", "unknown potential")
        u, v = phases[0].log_sat(te) - log(xe), phases[1].log_sat(te) - log(1 - xe)
        right, left = u / (1 - xe) ** 2, v / xe**2
        # On either side g'' = 1/[x(1-x)] - 2a. Its minimum is closest to 1/2.
        for a, z in ((right, max(0.5, xe)), (left, min(0.5, xe))):
            check(
                1 / (z * (1 - z)) - 2 * a > 1e-9,
                "nonconvex joined potential",
                "Resolve the liquid activity or measure another composition on this branch.",
            )

        def activities(x):
            # Add linear terms to g so both partials join continuously at the eutectic.
            a = right if x >= xe else left
            return (log(x) + u + a * ((1 - x) ** 2 - (1 - xe) ** 2), log(1 - x) + v + a * (x**2 - xe**2))

    def predict(x):
        check(phase.bounded(x, 0, 1) and 0 < x < 1, "expected an interior mole fraction")
        la = activities(x)

        def residual(t):
            return [p.log_sat(t) - l for p, l in zip(phases, la, strict=True)]

        t = phase.crossing(lambda t: min(residual(t)), max(p.pure.tm_K for p in phases))
        return t, "".join(k for k, err in zip(pair, residual(t), strict=True) if abs(err) <= 1e-10)

    t, solids = predict(xe)
    check(abs(t - te) < 1e-7 and solids == pair, "binary anchor failed")
    return predict, activities


def score(predict, diagram):
    errors, hits = [], 0
    for x, actual, label in diagram.points:
        t, solid = predict(x)
        errors.append(abs(t - actual))
        hits += solid == label
    return {"n": len(errors), "mae_K": mean(errors), "hits": sum(e <= 3 for e in errors), "crystals": hits}


def pool(rows):
    n = sum(row["n"] for row in rows)
    return {
        "rows": n,
        "pairs": len(rows),
        "mae_K": sum(r["mae_K"] * r["n"] for r in rows) / n,
        "hits": sum(r["hits"] for r in rows),
        "crystals": sum(r["crystals"] for r in rows),
    }


def evaluate(q):
    papers = {name: records.read(q, name) for name in records.PINS}
    steps = records.transitions(q)
    screens, scores, rejected, topology = {}, defaultdict(dict), defaultdict(dict), {}
    probes = {"DG": diagnose.summarize(q)["probe"]["x_first"], "DP": 0.4, "AB": 0.3, "AL": 0.3}
    design = defaultdict(dict)
    for name, paper in papers.items():
        doc = pinned_json(q / (name + ".json"), records.PINS[name])
        rows = uncertainty(doc, paper, name)
        screens[name] = {str(dx): reversals(rows, dx) for dx in (0.0, 0.001, 0.0025, 0.005)}
        sources = {
            "abstract": abstracts(doc, paper.diagrams),
            "archive": {k: (paper.diagrams[k].eutectic, z) for k, (z, _) in diagnose.compositions(doc).items()},
        }
        models, _ = study.for_paper(papers, name, steps)
        for pair, d in paper.diagrams.items():
            for arm in ("path", "transfer"):

                def predict(x, pair=pair, arm=arm, models=models):
                    t, idx = phase.liquidus([models[arm][k] for k in pair], [x, 1 - x])
                    return t, "".join(pair[i] for i in idx)

                scores[arm][pair] = score(predict, d)
                if pair in probes:
                    design[pair][arm] = predict(probes[pair])
            for source, coords in sources.items():
                if pair not in coords:
                    continue
                te, xe = coords[pair]
                # Diagnostic only. Never filter or flip a composition using measured branches.
                lo = max(z for z, _, k in d.points if k == pair[1])
                hi = min(z for z, _, k in d.points if k == pair[0])
                if not lo < xe < hi:
                    topology[source + "/" + pair] = {"switch": xe, "observed_gap": [lo, hi]}
                for arm, kind in (("path", "rk"), ("path", "joined"), ("transfer", "joined")):
                    tag = source + "_" + (kind if arm == "path" else "hybrid")
                    try:
                        predict, _ = kernel(models[arm], pair, te, xe, kind)
                        scores[tag][pair] = score(predict, d)
                        if pair in probes:
                            design[pair][tag] = predict(probes[pair])
                    except audit.DomainError as e:
                        rejected[tag][pair] = e.detail
    summary = {}
    for tag, data in scores.items():
        keys = sorted(data)
        summary[tag] = {label: pool([scores[label][p] for p in keys]) for label in sorted({tag, "path", "transfer"})}
    return {
        "screens": screens,
        "summary": summary,
        "scores": scores,
        "refused": rejected,
        "topology": topology,
        "probe_x": probes,
        "predictions": design,
    }
