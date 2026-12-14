"""Score exposed results against the immutable forecasts in Beads comment 1108."""
from collections import defaultdict
from hmac import compare_digest
import json
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from cold_start import HERE, STUDIES, digest, kind, model, predict, save, source

EXPECTED = "c28272258f60dc5d6cea939b9935c0ae1497187a1710a0e1734717ad19e96739"


def check_digest(path, expected):
    """Fail explicitly on an archive mismatch, including in optimized Python."""
    if not compare_digest(digest(path), expected):
        raise ValueError(f"SHA-256 mismatch for {path}. Check the original input and archive version.")


def score():
    frozen = HERE / "cold.json"
    if not __debug__:
        raise ValueError("Keep forecast and group assertions enabled")
    check_digest(frozen, EXPECTED)
    pred = json.loads(frozen.read_bytes())
    assert predict() == pred
    groups = {}
    for study in STUDIES:
        doc, stamp = source(study)
        assert stamp == pred["inputs"][study]
        for r in doc["PureOrMixtureData"]:
            groups[study, r["nPureOrMixtureDataNumber"]] = r
    results = defaultdict(list)
    for row in pred["rows"]:
        study = row["study"]
        group = groups[study, row["group"]]
        k = kind(group)
        assert k == row["kind"]
        observed, = group["NumValues"][row["row"]]["PropertyValue"]
        value = observed["nPropValue"] * (1000 if k == "fusion_J_mol" else 1)
        scale = 100 / value if k == "fusion_J_mol" else 1
        errors = {m: (row[m] - value) * scale for m in ("card", "nearest")}
        results[study, k].append(errors)
        if study != "recovery":
            results["fresh", k].append(errors)
    summary = {}
    for (study, k), rows in results.items():
        limit = {"x1": .05, "fusion_J_mol": 10}.get(k, 3)
        stats = {}
        for tag in ("card", "nearest"):
            err = [abs(r[tag]) for r in rows]
            stats[tag] = dict(mae=mean(err), worst=max(err), within=sum(e <= limit for e in err))
        ok = stats["card"]["mae"] <= limit and stats["card"]["mae"] < stats["nearest"]["mae"]
        if k == "last_K":
            ok = ok and stats["card"]["within"] >= .75 * len(rows)
        name = study + "/" + ("fusion_pct" if k == "fusion_J_mol" else k)
        summary[name] = dict(n=len(rows), passed=ok, **stats)
    return model.report(summary=summary)


if __name__ == "__main__":
    save(Path("cold-scores.json"), score())
