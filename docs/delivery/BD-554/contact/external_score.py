"""Unmask only after checking the transfer seal and the blinded input projection."""
from collections import defaultdict
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from contact import mask, transfer
from contact.score import summary

LOCK = "484eebea99ed859d8109e1fc19e1e658cc23eb4c4a2f99c1a4ea0c0b7c01c3b4"


def run():
    files = {}
    for line in mask.pinned(HERE / "external.sha256", LOCK).decode().splitlines():
        digest, item = line.split("  ")
        base = HERE.parents[3] if item.startswith("docs/") else Path()
        files[item] = mask.pinned(base / item, digest)
    design = json.loads(files["blind/external.json"])
    forecasts = json.loads(files["blind/external-forecast.json"])
    assert json.loads(json.dumps(transfer.project())) == design
    assert transfer.forecast(design) == forecasts
    points = []
    for group in transfer.groups(mask):
        solvent = mask.component_ids(group)[-1]
        for row in group["NumValues"]:
            variables = {v["nVarNumber"]: v["nVarValue"] for v in row["VariableValue"]}
            points.append(([solvent, variables[1], variables[2]], mask.value(row)))
    rows = defaultdict(lambda: defaultdict(list))
    assert len(points) == 128
    for (key, observed), coords, forecast in zip(sorted(points), design["rows"], forecasts, strict=True):
        assert coords == key and not forecast["admitted"] and forecast["grants"] == []
        for label in ("overall", {3: "methanol", 4: "ethanol"}[key[0]]):
            for arm in ("unifac_K", "ideal_K", "linear_K"):
                rows[label][arm].append(forecast[arm]-observed)
    result = {}
    for label, arms in rows.items():
        scores = {arm: summary(errors) for arm, errors in arms.items()}
        primary = scores["unifac_K"]
        assert primary["n"] == (128 if label == "overall" else 64)
        scores["pass_screen"] = (4*primary["hits"] >= 3*primary["n"] and
                                 primary["mae_K"] < min(scores[k]["mae_K"] for k in ("ideal_K", "linear_K")))
        result[label] = scores
    return dict(colour="Estimated", admitted=False, grants=[], scores=result,
                pass_screen=all(s["pass_screen"] for s in result.values()))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required.")
    print(json.dumps(run(), sort_keys=True, allow_nan=False, indent=2))
