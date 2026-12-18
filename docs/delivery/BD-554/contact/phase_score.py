"""Compare committed primary crystal predictions with the reported phase tags."""
from collections import defaultdict
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from contact import mask as m, phase
from contact.score import summary

LOCK = "851da736d309e3dfd4869ddd83513429aa3e0c58e32c57a30e2946acabab7388"


def tally(points):
    counts = {arm: sum(pred[arm] == label for pred, label, *_ in points)
              for arm in ("ideal", "majority", "hotter", "weighted")}
    for name, subset in (("disagreements", [pt for pt in points if pt[0]["ideal"] != pt[0]["majority"]]),
                         ("minority", [pt for pt in points if pt[2] < .5])):
        counts[name] = [sum(pred["ideal"] == label for pred, label, *_ in subset), len(subset)]
    t = summary([pt[3] for pt in points])
    t["linear_mae_K"] = summary([pt[4] for pt in points])["mae_K"]
    t["pass_screen"] = 4*t["hits"] >= 3*len(points) and t["mae_K"] < t["linear_mae_K"]
    return dict(n=len(points), identity=counts, temperature=t)


def run():
    files = {}
    for line in m.pinned(HERE / "phase.sha256", LOCK).decode().splitlines():
        digest, item = line.split("  ")
        base = HERE.parents[3] if item.startswith("docs/") else Path()
        files[item] = m.pinned(base / item, digest)
    design = json.loads(files["blind/identity.json"])
    forecasts = json.loads(files["blind/phase-forecast.json"])
    assert json.loads(json.dumps(phase.masked())) == design
    assert json.loads(json.dumps(phase.forecast(design))) == forecasts
    points = defaultdict(list)
    for key, groups in phase.records(m).items():
        lookup = {(i, j, x): (pred, t) for i, j, x, pred, t in forecasts[key]}
        used = set()
        endpoints = 0
        for g in groups:
            if m.property_name(g) != m.SLE:
                continue
            i, j = m.component_ids(g)
            solid, = [s["RegNum"]["nOrgNum"] for s in g["PhaseID"] if s["ePhase"] == "Crystal"]
            assert solid in (i, j)
            for row in g["NumValues"]:
                x = phase.fraction(g, row, m)
                if x in (0, 1):
                    endpoints += 1
                    continue
                pred, t = lookup[i, j, x]
                used.add((i, j, x))
                obs = m.value(row)
                points[key].append((pred, solid, x if solid == i else 1-x, t["ideal_K"]-obs, t["linear_K"]-obs))
        assert len(points[key]) + endpoints == phase.ARTICLES[key][0] and used == set(lookup)
    papers = {k: tally(rows) for k, rows in points.items()}

    def aggregate(keys):
        result = tally([row for k in keys for row in points[k]])
        counts = result["identity"]
        result["identity_pass"] = (10*counts["ideal"] >= 9*result["n"]
                                   and all(5*papers[k]["identity"]["ideal"] >= 4*papers[k]["n"] for k in keys)
                                   and counts["ideal"] > max(counts[c] for c in ("hotter", "majority", "weighted")))
        return result

    return dict(colour="Estimated", admitted=False, grants=[], papers=papers, all_records=aggregate(list(papers)),
                liquid_only=aggregate([k for k in papers if k != "j.fluid.2010.09.015"]))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required.")
    print(json.dumps(run(), sort_keys=True, allow_nan=False, indent=2))
