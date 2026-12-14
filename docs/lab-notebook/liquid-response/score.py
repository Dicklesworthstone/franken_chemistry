"""Reveal the six studies only after checking the frozen source, inputs and forecast."""
from collections import defaultdict
from hashlib import sha256
from math import isfinite
from pathlib import Path
from statistics import fmean
import json
import runpy

ROOT = "ba5cbf9847c5f4bb118fe284182dd52df126a9cb578b98e0355a4b60617f60e2"
LIMIT = {"rho": 5., "c": 15., "n": .001}
if not __debug__:
    raise RuntimeError("Assertions must be enabled")


def load():
    manifest = Path("freeze.sha256").read_bytes()
    if sha256(manifest).hexdigest() != ROOT:
        raise ValueError("Unrecognized manifest")
    for line in manifest.decode().splitlines():
        digest, path = line.split()
        if sha256(Path(path).read_bytes()).hexdigest() != digest:
            raise ValueError(f"Digest mismatch for {path}")
    mask = runpy.run_path("mask.py")
    fc = json.loads(Path("isolated/forecast.json").read_bytes())
    inputs = Path("isolated/controls.json").read_bytes()
    assert sha256(inputs).hexdigest() == fc["input_sha256"]
    docs = json.loads(inputs)
    assert [d["doi"] for d in docs] == mask["PAPERS"]
    cases = []
    for d in docs:
        doi = d["doi"]
        assert mask["extract"](doi, strip=True) == d
        raw, digest = mask["read"](doi)
        study = fc["studies"][doi]
        assert digest == d["source_sha256"] == study["source_sha256"]
        blocks = {b["nPureOrMixtureDataNumber"]: b for b in raw["PureOrMixtureData"]}
        seen = set()
        for row, pred in zip(d["rows"], study["rows"], strict=True):
            truth = {}
            for k, (block, j) in row["loc"].items():
                assert (block, j) not in seen
                seen.add((block, j))
                b = blocks[block]
                assert len(b["Component"]) == 3
                prop, = b["Property"]
                val, = b["NumValues"][j]["PropertyValue"]
                assert val["nPropNumber"] == prop["nPropNumber"]
                truth[k] = float(val["nPropValue"])
                assert isfinite(truth[k]) and truth[k] > 0
            assert set(truth) == set(pred["kohler"])
            key = (doi, row["model"], tuple(sorted(row["x"].items())))
            cases.append((key, truth, pred))
    assert len(cases) == 621 and len({k for k, _, _ in cases}) == 616
    return cases


def stats(records):
    errors = [v for _, v in records]
    groups = defaultdict(list)
    for key, error in records:
        groups[key].append(abs(error))
    return dict(n=len(errors), bias=fmean(errors), worst=max(map(abs, errors)), mae=fmean(map(abs, errors)),
                unique_n=len(groups), unique_mae=fmean(map(fmean, groups.values())))


def evaluate(cases):
    errors = defaultdict(lambda: defaultdict(list))
    joint, diagnostic = defaultdict(list), defaultdict(list)
    for key, truth, forecasts in cases:
        for name, pred in forecasts.items():
            for k, v in pred.items():
                errors[k][name].append((key, v-truth[k]))
            if set(truth) == set(pred):
                joint[name].append(all(abs(pred[k]-truth[k]) <= LIMIT[k] for k in truth))
                if "c" in truth:
                    a, b = pred["rho"]*pred["c"], truth["rho"]*truth["c"]
                    diagnostic[name].append(abs(1e4/pred["c"]-1e4/truth["c"]) <= .02 and
                                            2*abs(a-b)/(a+b) <= .01)
    metrics = {k: {m: dict(**stats(r), within=sum(abs(e) <= LIMIT[k] for _, e in r))
                   for m, r in table.items()} for k, table in errors.items()}
    return dict(n=len(cases), metrics=metrics, joint={m: sum(v) for m, v in joint.items()},
                timing={m: dict(n=len(v), within=sum(v)) for m, v in diagnostic.items()})


def score():
    cases = load()
    pooled = evaluate(cases)
    papers = {doi: evaluate([r for r in cases if r[0][0] == doi]) for doi in sorted({r[0][0] for r in cases})}
    macro = {k: {m: fmean(p["metrics"][k][m]["mae"] for p in papers.values() if k in p["metrics"])
                 for m in table} for k, table in pooled["metrics"].items()}
    return dict(colour="Estimated", admitted=False, grants=[], freeze=ROOT,
                pooled=pooled, by_paper=papers, equal_paper_mae=macro)


if __name__ == "__main__":
    r = score()
    for k, models in r["pooled"]["metrics"].items():
        for name, v in models.items():
            print(k, name, v["n"], v["within"], *[round(s, 7) for s in
                  (v["mae"], r["equal_paper_mae"][k][name], v["unique_mae"], v["worst"])])
    print("Joint", r["pooled"]["joint"], "Timing", r["pooled"]["timing"])
    for doi, p in r["by_paper"].items():
        print(doi, p["n"], p["joint"])
    with Path("scores.json").open("x") as fp:
        json.dump(r, fp, sort_keys=True, allow_nan=False, indent=2)
        fp.write("\n")
