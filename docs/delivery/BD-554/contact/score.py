"""Consume locked predictions. Never fit a parameter or regenerate a missing forecast."""
from collections import defaultdict
import json
from math import isclose, log
from pathlib import Path
from statistics import mean
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from contact import mask as m
from contact import predict as p

LOCK = "deda1e83f50de40fc908f15ddf5645b1a27d8fc1d1591e090563cdee427aa8b0"


def locked():
    """Check code and inputs and decode the exact prediction bytes covered by the two seals."""
    files = {}
    for name in ("design.sha256", "pure.sha256"):
        contents = m.pinned(HERE / name, LOCK) if name == "design.sha256" else files[name]
        for line in contents.decode().splitlines():
            digest, item = line.split("  ")
            base = HERE.parents[3] if item.startswith("docs/") else HERE if item == "pure.sha256" else Path()
            files[item] = m.pinned(base/item, digest)
    return tuple(json.loads(files[f"blind/{name}.json"]) for name in ("pure", "minima", "design", "forecast"))


def summary(errors):
    return dict(n=len(errors), mae_K=mean(map(abs, errors)), bias_K=mean(errors),
                worst_K=max(map(abs, errors)), hits=sum(abs(e) <= 3 for e in errors))


def score(key, groups, card, minima, forecasts):
    predictions = {(i, j, x): result for i, j, x, result in forecasts}
    roots = {(i, j): result for i, j, result in minima}
    assert len(predictions) == len(forecasts) == m.N[key]
    assert sorted(roots) == m.PAIRS[key]
    errors = defaultdict(lambda: defaultdict(list))
    observed = defaultdict(dict)
    for group in groups:
        pair, prop = m.component_ids(group), m.property_name(group)
        if prop == m.SLE:
            for row in group["NumValues"]:
                x = m.fraction(group, row)
                if x in (0, 1):
                    continue
                pred = predictions.pop((*pair, x))
                assert pred["colour"] == "Estimated" and not pred["grants"] and not pred["admitted"]
                # Independently invert the ideal branch equations to check root and orientation.
                data = p.setup(card, pair)
                direct = max(1/(1/t - p.R*log(y)/h) for t, y, h in
                             zip(data["tm_K"], [x, 1-x], data["fusion_J_mol"], strict=True))
                assert isclose(direct, pred["ideal_K"], rel_tol=0, abs_tol=1e-8)
                for arm in [*roots[pair], "linear_K"]:
                    errors[arm][pair].append(pred[arm] - m.value(row))
        elif prop.startswith("Eutectic"):
            row, = group["NumValues"]
            if prop == "Eutectic temperature, K":
                assert "K" not in observed[pair]
                observed[pair]["K"] = m.value(row)
            else:
                assert prop == "Eutectic composition: mole fraction" and "x" not in observed[pair]
                observed[pair]["x"] = m.orient(group, group["Property"][0]["Property-MethodID"], m.value(row))
    assert not predictions and sorted(observed) == ([] if key == m.SPLIT else m.PAIRS[key])
    results = {}
    for arm, blocks in errors.items():
        assert sorted(blocks) == m.PAIRS[key]
        result = summary([e for block in blocks.values() for e in block])
        assert result["n"] == m.N[key]
        result["pair_mae_K"] = mean(mean(map(abs, row)) for row in blocks.values())
        result["pairs"] = [[*pair, summary(row)] for pair, row in sorted(blocks.items())]
        if observed and arm != "linear_K":
            dt = [roots[k][arm]["K"]-v["K"] for k, v in observed.items()]
            dx = [roots[k][arm]["x"][0]-v["x"] for k, v in observed.items()]
            result["eutectic"] = dict(n=len(dt), mae_K=mean(map(abs, dt)), mae_x=mean(map(abs, dx)),
                                      joint=sum(abs(t) <= 3 and abs(x) <= .05
                                                for t, x in zip(dt, dx, strict=True)))
        results[arm] = result
    for arm, result in results.items():
        if arm != "linear_K":
            eut = result.get("eutectic")
            result["pass_screen"] = (4*result["hits"] >= 3*result["n"]
                                     and result["mae_K"] < results["linear_K"]["mae_K"]
                                     and (not eut or 3*eut["joint"] >= 2*eut["n"]))
    return results, observed


def controls(card, candidate, observed):
    """Post-lock comparisons. Keep the originally selected recipe and setpoint."""
    common = candidate["common"]
    ids = [i for i in candidate["ids"] if i != common]
    pair = p.setup(card, ids)
    x = p.normalized([candidate["x"][candidate["ids"].index(i)] for i in ids])
    binary = p.fc.forecast(x=x, **pair)
    ideal = p.minimum(**dict(pair, activity=None))
    parts = [tuple(part) for part in candidate["precursors"]]
    margin = min(observed[k]["K"] for k in parts) - (273.15+candidate["test_C"])
    return dict(estimated_without_common=binary, estimated_optimal_binary=ideal,
                lower_binary_margin_K=margin, binary_screen=candidate["screen"] and margin >= 3)


def run():
    cards, minima, design, predictions = locked()
    sources = m.sources()
    for mode, expected in ((False, cards), (True, design)):
        for records in (sources, m.poison(sources)):
            assert json.loads(json.dumps(m.extract(records, mode))) == expected
    report = dict(colour="Estimated", grants=[], admitted=False)
    for key, groups in sources.items():
        report[key], obs = score(key, groups, cards[key], minima[key], predictions[key])
        if key == m.ACID:
            report["contact"] = controls(cards[key], minima["ranking"][0], obs)
    return report


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required.")
    print(json.dumps(run(), sort_keys=True, allow_nan=False, indent=2))
