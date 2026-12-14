"""Reveal and score the short-chain numerical outcomes after the forecast lock (Beads 1124)."""
from collections import defaultdict
import json
from statistics import mean
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from cold_score import check_digest
from short_chain import SOURCE, forecast, mask, model, save

HERE = Path(__file__).resolve().parent
LOCK = "901ee07f07b11ae2b2d082a0da56fb4fa4a819c6d3b9ce0cddcf85650b1e873d"


def score():
    if not __debug__:
        raise ValueError("Keep source and prediction assertions enabled")
    frozen = HERE / "short-forecast.json"
    check_digest(frozen, LOCK)
    pred = json.loads(frozen.read_bytes())
    check_digest(SOURCE, pred["source_sha256"])
    design = mask()
    assert forecast(design) == pred
    groups = {r["nPureOrMixtureDataNumber"]: r for r in json.loads(SOURCE.read_bytes())["PureOrMixtureData"]}
    errors = defaultdict(lambda: defaultdict(list))
    for row, q in zip(pred["rows"], design["rows"], strict=True):
        g = groups[row["group"]]
        value, = g["NumValues"][row["row"]]["PropertyValue"]
        k = row["kind"]
        y = value["nPropValue"] * (1000 if k == "fusion_J_mol" else 1)
        tags = ["fusion_pct" if k == "fusion_J_mol" else k]
        if k == "last_K":
            compound = any("intercomponent" in p["ePhase"] for p in g["PhaseID"])
            tags.extend(["compound_K" if compound else "simple_K", "-".join(q["keys"])])
        for tag in tags:
            for method, v in row["predictions"].items():
                errors[tag][method].append(abs(v-y)*(100/y if k == "fusion_J_mol" else 1))
    summary = {}
    for tag, methods in errors.items():
        limit = 10 if tag == "fusion_pct" else 3
        summary[tag] = {name: dict(n=len(e), mae=mean(e), worst=max(e), within=sum(v <= limit for v in e))
                        for name, e in methods.items()}
    return model.report(forecast_sha256=LOCK, summary=summary)


if __name__ == "__main__":
    save(Path("short-scores.json"), score())
