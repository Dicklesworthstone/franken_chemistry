"""Open measurements only after verifying the freeze, coordinates and control partition."""
from hashlib import sha256
import json
from math import fsum, isfinite
from pathlib import Path
import runpy

if not __debug__:
    raise RuntimeError("Assertions must be enabled")

STAMP = "e2098c6093e5ff9115a41e2d443f45f8edf1f91824c9feb148cecd2649e5fa46"
LIMIT = {"rho": 5., "n": .001, "c": 15.}
METHODS = ("pair", "volume", "raw", "ternary")


def verify():
    lock = Path("freeze.sha256").read_bytes()
    assert sha256(lock).hexdigest() == STAMP
    for line in lock.decode().splitlines():
        expected, name = line.split()
        assert sha256(Path(name).read_bytes()).hexdigest() == expected, name


def residuals(intake, study, result):
    doi = study["doi"]
    source, digest = intake["mask"]["read"](doi)
    assert result["source_sha256"] == digest == study["source_sha256"]
    blocks = {b["nPureOrMixtureDataNumber"]: b for b in source["PureOrMixtureData"]}
    assert len(blocks) == len(source["PureOrMixtureData"])
    used, errors = set(), []
    controls = [a["x"] for a in study["anchors"]]
    for row, forecast in zip(study["rows"], result["rows"], strict=True):
        assert row["model"] != study["reference"] or row["x"] not in controls
        for key, (block, index) in row["loc"].items():
            assert (block, index) not in used and index >= 0
            used.add((block, index))
            prop, = blocks[block]["Property"]
            spec, = [v for v in prop["Property-MethodID"]["PropertyGroup"].values() if isinstance(v, dict)]
            assert intake["mask"]["PROPS"][spec["ePropName"]] == key
        obs = intake["observed"](blocks, row)
        assert set(forecast) == set(METHODS) and "rho" in obs
        assert all(set(y) == set(obs) for y in forecast.values())
        assert all(isfinite(v) and v > 0 for y in [obs, *forecast.values()] for v in y.values())
        errors.append({m: {k: forecast[m][k]-v for k, v in obs.items()} for m in METHODS})
    return errors


def metrics(rows):
    values = {}
    for k, tol in LIMIT.items():
        e = [r[k] for r in rows if k in r]
        if e:
            values[k] = dict(count=len(e), hits=sum(abs(v) <= tol for v in e),
                             mae=fsum(map(abs, e))/len(e), bias=fsum(e)/len(e), worst=max(map(abs, e)))
    return dict(count=len(rows), hits=sum(all(abs(v) <= LIMIT[k] for k, v in r.items()) for r in rows),
                properties=values)


def aggregate(by_paper):
    result = {}
    for method in METHODS:
        stats = [metrics([r[method] for r in rows]) for rows in by_paper.values()]
        pooled = metrics([r[method] for rows in by_paper.values() for r in rows])
        for k, out in pooled["properties"].items():
            means = [s["properties"][k]["mae"] for s in stats if k in s["properties"]]
            out.update(papers=len(means), equal_paper_mae=fsum(means)/len(means))
        result[method] = pooled
    return result


def summarize(errors, groups):
    papers = {doi: aggregate({doi: rows}) for doi, rows in errors.items()}
    groups = {name: aggregate({doi: errors[doi] for doi in ids}) for name, ids in groups.items()}
    return dict(colour="Estimated", admitted=False, grants=[], papers=papers, groups=groups,
                pooled=aggregate(errors))


def save(path, result):
    with Path(path).open("x") as fp:
        json.dump(result, fp, indent=2, sort_keys=True, allow_nan=False)
        fp.write("\n")
    for name, stats in {**result["papers"], **result["groups"], "all": result["pooled"]}.items():
        print(name, stats["pair"]["count"], "  ".join(f'{m} {stats[m]["hits"]}' for m in METHODS))
    for m in METHODS:
        print(m, {k: (v["mae"], v["equal_paper_mae"]) for k, v in result["pooled"][m]["properties"].items()})


if __name__ == "__main__":
    verify()
    intake = runpy.run_path("intake.py")
    ids = intake["PAPERS"]
    inputs = Path("isolated/inputs.json").read_bytes()
    studies = json.loads(inputs)
    forecasts = json.loads(Path("isolated/forecasts.json").read_bytes())
    assert forecasts["inputs_sha256"] == sha256(inputs).hexdigest()
    assert set(forecasts["studies"]) == set(ids)
    assert studies == [intake["extract"](doi, True) for doi in ids]
    print("Freeze verified. Stripped inputs identical.", flush=True)
    errors = {s["doi"]: residuals(intake, s, forecasts["studies"][s["doi"]]) for s in studies}
    report = summarize(errors, dict(ordinary=ids[:3], stress=ids[3:], dual=ids[:4], density_only=ids[4:]))
    props = report["pooled"]["ternary"]["properties"]
    assert {k: v["count"] for k, v in props.items()} == {"rho": 447, "n": 225}
    save("scores.json", dict(report, freeze_sha256=STAMP))
