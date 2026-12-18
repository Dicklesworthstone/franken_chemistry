"""Check the forecast commitment and score each measured speed. No parameter updates."""
from collections import defaultdict
import json
from pathlib import Path
from statistics import mean
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import forecast
from inputs import ARCHIVE, check, masked, records, sources, verified

LOCK = "25dddd58f296eee55c3d7524b5d883877f20d9ddcef73bdf63252d162ffeb811"


def load():
    files = {}
    for line in verified(HERE/"frozen.sha256", LOCK).decode().splitlines():
        digest, name = line.split("  ")
        base = HERE.parents[3] if name.startswith("docs/") else Path()
        files[name] = verified(base/name, digest)
    return tuple(json.loads(files[f"blind/{name}.json"]) for name in ("mass", "conditions", "predictions"))


def statistics(rows, low):
    result = {"n": len(rows)}
    for arm in ("pr", "ideal", "frozen"):
        errors = [100*(prediction[arm]/observed-1) for prediction, observed in rows]
        result[arm] = dict(mare_pct=mean(map(abs, errors)), bias_pct=mean(errors),
                           max_pct=max(map(abs, errors)), hits=sum(abs(e) <= (1 if low else 2) for e in errors))
    a = result["pr"]
    result["screen"] = (10*a["hits"] >= 9*len(rows) and a["mare_pct"] <= (.5 if low else 1)
                        and (low or a["mare_pct"] < result["ideal"]["mare_pct"]))
    return result


def run():
    mass, coords, frozen = load()
    check(json.loads(json.dumps(masked())) == coords, "Different projection")
    check(forecast.predict(mass, coords) == frozen, "Cannot reproduce predictions")
    studies, low, by_mix = {}, defaultdict(list), defaultdict(list)
    for key, doc in sources().items():
        lookup = {(tuple(map(tuple, x)), t, p): result for (x, t, p), result in
                  zip(coords[key], frozen["predictions"][key], strict=True)}
        rows = []
        seen = set()
        for pt, row in records(doc):
            obs, = row["PropertyValue"]
            measured = obs["nPropValue"]
            check(measured > 0, "Invalid speed")
            pair = lookup[pt], measured
            seen.add(pt)
            rows.append(pair)
            by_mix["+".join(i for i, _ in pt[0])].append(pair)
            if pt[2] <= 1e6:
                low[key].append(pair)
                low["combined"].append(pair)
        check(len(rows) == ARCHIVE[key][1] and seen == set(lookup), "Missing conditions")
        studies[key] = statistics(rows, False)
    return dict(colour="Estimated", grants=[], admitted=False, studies=studies,
                low_pressure={k: statistics(v, True) for k, v in low.items()},
                by_species={k: statistics(v, False) for k, v in by_mix.items()})


if __name__ == "__main__":
    print(json.dumps(run(), sort_keys=True, allow_nan=False, indent=2))
