"""Second unmasking and scoring. Check both locks first."""
from collections import defaultdict
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from score import metrics, verified
from transfer import FIRST, digest, manifest, predict, save
from transfer_mask import TEST, extract, source

MODELS = ("clapeyron", "constant", "common")


def verified_transfer(expected):
    if not __debug__ or digest(Path("transfer-lock.json")) != expected:
        raise ValueError("provide the original second SHA256 and enable Python assertions")
    verified(FIRST)
    data = json.loads(Path("quarantine/transfer.json").read_bytes())
    assert manifest(data) == json.loads(Path("transfer-lock.json").read_bytes())
    assert all(extract(k) == v for k, v in data.items())
    prediction = json.loads(Path("transfer-predictions.json").read_bytes())
    assert predict(data) == prediction
    return data, prediction


def unmask(data):
    out = {}
    for name in TEST:
        d, stamp = source(name)
        assert stamp == data[name]["sha256"]
        groups = {r["nPureOrMixtureDataNumber"]: r for r in d["PureOrMixtureData"]}
        for pt in data[name]["points"]:
            r = groups[pt["group"]]
            value, = r["NumValues"][pt["row"]]["PropertyValue"]
            t = value["nPropValue"]
            assert 0 < t < 1000
            out[name, pt["group"], pt["row"]] = dict(**pt, t=t)
    return out


def stats(errors):
    return {k: dict(n=len(errors), mae=sum(abs(e[k]) for e in errors) / len(errors),
                    bias=sum(e[k] for e in errors) / len(errors), worst=max(abs(e[k]) for e in errors),
                    within3=sum(abs(e[k]) <= 3 for e in errors)) for k in MODELS}


def evaluate(data, prediction):
    obs = unmask(data)
    ambient, pressure, reference = defaultdict(list), defaultdict(list), {}
    for row in prediction["forecasts"]:
        name = row["study"]
        pt = obs[name, row["group"], row["row"]]
        err = {k: v - pt["t"] for k, v in row["K"].items()}
        if name != "pressure" or pt["p"] <= 101:
            kind = "eutectic" if pt["x"] is None else "liquidus"
            for k in (name, name + "/" + "-".join(map(str, pt["ids"]))):
                ambient[k + "/" + kind].append({k: v for k, v in err.items() if k not in MODELS})
        if name != "pressure":
            continue
        if len(pt["keys"]) == 1:
            pressure["pure"].append(err)
        else:
            key = tuple(pt["keys"]), pt["x"], pt["p"]
            assert key not in reference
            reference[key] = err
    for (keys, x, p), err in reference.items():
        if p <= 101:
            continue
        base = reference[keys, x, 100]
        shift = {k: err[k] - base[k] for k in MODELS}
        for level in [str(p)] + (["high"] if p >= 40000 else []):
            pressure[level + "/absolute"].append(err)
            pressure[level + "/shift"].append(shift)
    out = {k: stats(v) for k, v in pressure.items()}
    absolute = out["high/absolute"]["clapeyron"]
    shift = out["high/shift"]
    assert absolute["n"] == 117 and out["pure"]["constant"]["n"] == 12
    passed = (absolute["mae"] <= 3 and absolute["within3"] >= .75 * absolute["n"]
              and shift["clapeyron"]["mae"] <= 1
              and shift["clapeyron"]["mae"] < min(shift[k]["mae"] for k in ("constant", "common")))
    return dict(colour="Estimated", admitted=False, grants=[], pressure_pass=passed, pressure=out,
                ambient={k: metrics(v) for k, v in ambient.items()})


if __name__ == "__main__":
    expected, = sys.argv[1:]
    report = evaluate(*verified_transfer(expected))
    save(Path("transfer-scores.json"), report)
    print("pressure_pass", report["pressure_pass"])
