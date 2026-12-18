"""Reveal only the pinned density data after both forecast files have been checked."""
from collections import defaultdict
import json
from pathlib import Path
from statistics import mean
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from inputs import check, verified
import density

LOCK = "f156595de5cbe23a9173ca5f3ae96eb6ad40ae35e2e13bd4a6a8bd3775f92c03"


def stats(rows, low):
    result = dict(n=len(rows))
    for arm in ("pr", "ideal"):
        errors = [100*(pred[arm]/obs-1) for pred, obs in rows]
        result[arm] = dict(hits=sum(abs(e) <= (1 if low else 2) for e in errors),
                           mare_pct=mean(map(abs, errors)), bias_pct=mean(errors), max_pct=max(map(abs, errors)))
    pr = result["pr"]
    result["screen"] = (10*pr["hits"] >= 9*len(rows) and pr["mare_pct"] <= (.5 if low else 1)
                        and (low or pr["mare_pct"] < result["ideal"]["mare_pct"]))
    return result


def run():
    data = {}
    for line in verified(HERE/"density.sha256", LOCK).decode().splitlines():
        digest, path = line.split("  ")
        base = HERE.parents[3] if path.startswith("docs/") else Path()
        data[path] = verified(base/path, digest)
    cards, design, saved = (json.loads(data[f"blind/{name}.json"]) for name in ("mass", "densities", "rho"))
    check(json.loads(json.dumps(density.project())) == design, "Wrong projection")
    check(density.predict(cards, design) == saved, "Wrong predictions")
    studies, low = {}, defaultdict(list)
    for key in density.RECORDS:
        names, group = density.source(key)
        lookup = {(tuple(map(tuple, x)), t, p): pred for (x, t, p), pred in
                  zip(design[key], saved["predictions"][key], strict=True)}
        rows = []
        for row in group["NumValues"]:
            pt = density.point(names, group, row)
            prop, = row["PropertyValue"]
            obs = prop["nPropValue"]
            check(obs > 0, "Invalid density")
            item = lookup[pt], obs
            rows.append(item)
            if pt[2] <= 1e6:
                low[key].append(item)
                low["combined"].append(item)
        studies[key] = stats(rows, False)
    return dict(colour="Estimated", grants=[], admitted=False, studies=studies,
                low_pressure={k: stats(v, True) for k, v in low.items()})


if __name__ == "__main__":
    print(json.dumps(run(), sort_keys=True, allow_nan=False, indent=2))
