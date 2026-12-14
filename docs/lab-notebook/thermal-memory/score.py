"""Unmask only after verifying the digest recorded BEFORE access to outcomes. Run without -O."""
from collections import defaultdict
import json
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mask import STUDIES, extract, read
from predict import digest, forecast, manifest, save


def verified(expected):
    if not __debug__ or digest(Path("lock.json")) != expected:
        raise ValueError("expected the original pre-reveal SHA256, with Python assertions enabled")
    data = json.loads(Path("quarantine/masked.json").read_bytes())
    assert manifest(data) == json.loads(Path("lock.json").read_bytes())
    prediction = json.loads(Path("predictions.json").read_bytes())
    assert forecast(data) == prediction
    for year in STUDIES:
        assert json.loads(json.dumps(extract(year))) == data[year]
    return data, prediction


def observations(data):
    out = {}
    for year, study in data.items():
        doc, stamp = read(year)
        assert stamp == study["sha256"]
        groups = {r["nPureOrMixtureDataNumber"]: r for r in doc["PureOrMixtureData"]}
        for p in study["points"]:
            r = groups[p["group"]]
            value, = r["NumValues"][p["row"]]["PropertyValue"]
            t = value["nPropValue"]
            assert 0 < t < 1000
            key = year, p["group"], p["row"]
            assert key not in out
            out[key] = dict(t=t, **p)
    return out


def metrics(rows):
    n = len(rows)
    if not n:
        return None
    by_model = {}
    for name in rows[0]:
        err = [r[name] for r in rows]
        by_model[name] = dict(mae=mean(map(abs, err)), bias=mean(err), worst=max(map(abs, err)),
                              within3=sum(abs(e) <= 3 for e in err))
    ideal = by_model["ideal"]
    if "low" in by_model:
        passed = ideal["mae"] <= 3 and ideal["mae"] < by_model["low"]["mae"]
    else:
        bench = min(by_model[k]["mae"] for k in ("linear", "high"))
        passed = ideal["mae"] <= 3 and ideal["within3"] >= .75 * n and ideal["mae"] <= .75 * bench
    return dict(n=n, ideal_pass=passed, models=by_model)


def score(rows, obs):
    errors = defaultdict(list)
    for row in rows:
        year = row["year"]
        p = obs[year, row["group"], row["row"]]
        kind = "eutectic" if p["x"] is None else "liquidus"
        assert ("low" in row["K"]) == (kind == "eutectic") and p["x"] not in (0, 1)
        err = {k: t - p["t"] for k, t in row["K"].items()}
        for label in ("all", year, year + "/" + "-".join(map(str, p["ids"]))):
            errors[label, kind].append(err)
    return {label + "/" + kind: metrics(values) for (label, kind), values in errors.items()}


def application(cells, obs):
    curve = defaultdict(list)
    for (year, _, _), point in obs.items():
        if year == "2014" and point["ids"] == [1, 4] and point["x"] is not None:
            curve[point["x"]].append(point["t"] - 273.15)
    ts = {k: mean(v) for k, v in curve.items()}
    cells_out = {}
    for label, p in cells.items():
        x = p["x_acid"]
        left = max((k for k in ts if k <= x), default=None)
        right = min((k for k in ts if k >= x), default=None)
        if left is None or right is None or right - left > .20 + 1e-12:
            return dict(unresolved=label, reason="missing or wide bracket")
        width = right - left
        t = ts[left] if not width else ts[left] + (ts[right] - ts[left]) * (x - left) / width
        near = min((k for k in ts if 0 < k < 1), key=lambda k: (abs(k - x), k))
        cells_out[label] = dict(width=width, interp_C=t, error_K=p["last_C"] - t,
                                near_dx=near - x, near_error_K=p["last_C"] - ts[near])
    low = min(cells_out[k]["interp_C"] for k in ("A", "B"))
    pooled = cells_out["pooled"]["interp_C"]
    return dict(cells=cells_out, gap_K=low - pooled, screen=low >= 33 and pooled <= 31 and low - pooled >= 4,
                accurate=all(abs(v["error_K"]) <= 2 for v in cells_out.values()))


def evaluate(data, pred):
    obs = observations(data)
    survey = score(pred["survey"], obs)
    primary = score(pred["independent_inputs"], obs)
    assert survey["all/liquidus"]["n"] == 135 and survey["all/eutectic"]["n"] == 9
    return dict(colour="Estimated", admitted=False, grants=[], survey=survey, primary=primary,
                application=application(pred["design"]["cells"], obs))


if __name__ == "__main__":
    expected, = sys.argv[1:]
    data, pred = verified(expected)
    report = evaluate(data, pred)
    save(Path("scores.json"), report)
    print(json.dumps(report["application"]))
