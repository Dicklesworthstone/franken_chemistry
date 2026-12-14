"""Freeze cross-publication forecasts without reading any of the new paper files."""
import json
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from predict import HERE, digest, estimate, eutectic, melt, molar_mass, save

FIRST = "9012ffa23671a013546a179ae7b51397726932e078ad2c182c379bbeb2ca1f45"


def library():
    assert digest(Path("lock.json")) == FIRST
    masked = Path("quarantine/masked.json")
    assert digest(masked) == json.loads(Path("lock.json").read_bytes())["mask"]
    data = json.loads(masked.read_bytes())
    # Fixed precedence. All acid constants for the acid challenge are from 2016.
    result = {}
    for year in ("2016", "2019", "2014"):
        for p in data[year]["pure"].values():
            result.setdefault(p["key"], p)
    return result


def predict(data):
    inputs = library()
    out = []
    omitted = []
    for name, study in data.items():
        anchors = study["anchor"]
        slopes = {k: (v["20000"] - v["100"]) / 19900 for k, v in anchors.items()}
        for row in study["points"]:
            key = dict(study=name, group=row["group"], row=row["row"])
            keys, x = row["keys"], row["x"]
            if x in (0, 1):
                continue
            if any(k not in inputs for k in keys):
                assert name == "alcohol" and row["ids"] == [1, 2]
                omitted.append(key)
                continue
            solids = [melt["Solid"](molar_mass(p["formula"]), p["tm_K"], p["fusion_J_mol"])
                      for p in (inputs[k] for k in keys)]
            dp = (row["p"] or 100) - 100
            if len(keys) == 1:
                k, = keys
                values = dict(clapeyron=anchors[k]["100"] + slopes[k] * dp,
                              constant=anchors[k]["100"], common=anchors[k]["100"] + mean(slopes.values()) * dp)
            elif x is None:
                values = dict(ideal=eutectic(solids)[0], low=min(p.tm_K for p in solids))
            else:
                values = estimate(solids, x)
                if name == "pressure":
                    def at(delta):
                        adjusted = []
                        for k, p in zip(keys, solids):
                            t0 = anchors[k]["100"]
                            tm = t0 + slopes[k] * delta
                            adjusted.append(melt["Solid"](p.g_mol, tm, p.fusion_J_mol * tm / t0))
                        return estimate(adjusted, x)["ideal"]
                    values.update(clapeyron=at(dp), constant=at(0), common=at(0) + mean(slopes.values()) * dp)
            out.append(dict(**key, K=values))
    assert len(omitted) == 14 and len(out) == 326
    return dict(colour="Estimated", admitted=False, grants=[], forecasts=out, missing_octanol=omitted)


def manifest(data):
    return dict(code={f: digest(HERE / f) for f in ("transfer.py", "transfer_mask.py", "transfer_score.py",
                                                      "transfer.md", "predict.py", "design.py", "score.py")},
                first=FIRST, sources={k: v["sha256"] for k, v in data.items()},
                mask=digest(Path("quarantine/transfer.json")), predictions=digest(Path("transfer-predictions.json")))


if __name__ == "__main__":
    data = json.loads(Path("quarantine/transfer.json").read_bytes())
    save(Path("transfer-predictions.json"), predict(data))
    save(Path("transfer-lock.json"), manifest(data))
    print(digest(Path("transfer-lock.json")))
