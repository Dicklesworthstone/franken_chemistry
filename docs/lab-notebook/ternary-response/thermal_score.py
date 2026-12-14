"""Score locked acoustic transfers. Keep the exposed development article separate."""
from collections import defaultdict
from contextlib import chdir
from hashlib import sha256
import json
from math import fsum, isfinite
from pathlib import Path
import runpy

if not __debug__:
    raise RuntimeError("Enable assertions")

STAMP = "2af6f6c16ff3406568fb769c7bf4166d76f9f85cfc0144f616dc420595c8f7ce"
METHODS = ("compression", "volume", "offset", "ratio")


def residuals(intake, study, forecasts):
    doc, digest = intake["m"]["read"](study["doi"])
    assert digest == study["source_sha256"] == forecasts["source_sha256"]
    blocks = {b["nPureOrMixtureDataNumber"]: b for b in doc["PureOrMixtureData"]}
    used = set()
    for system, preds in zip(study["systems"], forecasts["systems"], strict=True):
        for row, pred in zip(system["rows"], preds, strict=True):
            same = row["t"] == system["ref"]
            assert not same or row["x"] not in [s["x"] for s in system["samples"]]
            for block, j in row["loc"].values():
                assert len(blocks[block]["Component"]) == 2
                assert (block, j) not in used and j >= 0
                used.add((block, j))
            truth = {k: intake["value"](blocks, *p) for k, p in row["loc"].items()}
            assert set(pred["speeds"]) == set(METHODS)
            assert all(isfinite(v) and v > 0 for v in [pred["rho"], *pred["speeds"].values(), *truth.values()])
            z0 = truth["c"]*truth["rho"]
            dr = pred["rho"]-truth["rho"]
            errors = {}
            for name, speed in pred["speeds"].items():
                dc = speed-truth["c"]
                z = speed*pred["rho"]
                errors[name] = dict(dc=dc, dr=dr, joint=abs(dc) <= 15 and abs(dr) <= 5,
                                    device=abs(10000/speed-10000/truth["c"]) <= .020
                                    and 2*abs(z-z0)/(z+z0) <= .01)
            yield same, row["t"], errors


def stats(papers, methods=METHODS):
    out = {}
    for key in methods:
        rows = [row[key] for group in papers.values() for row in group]
        n = len(rows)
        def summarize(field):
            e = [r[field] for r in rows]
            means = [fsum(abs(r[key][field]) for r in group)/len(group) for group in papers.values()]
            return dict(mae=fsum(map(abs, e))/n, equal_paper_mae=fsum(means)/len(means),
                        worst=max(map(abs, e)), bias=fsum(e)/n)
        out[key] = dict(count=n, joint=sum(r["joint"] for r in rows), device=sum(r["device"] for r in rows),
                        speed=summarize("dc"), density=summarize("dr"))
    return out


def summarize(data):
    result = {}
    for name, match in (("transfer", False), ("reference", True), ("all", None)):
        groups = {doi: [r for same, t, r in rows if match is None or same == match] for doi, rows in data.items()}
        result[name] = dict(pooled=stats(groups), papers={doi: stats({doi: rows}) for doi, rows in groups.items()})
        for label, v in {**result[name]["papers"], "pooled": result[name]["pooled"]}.items():
            print(name, label, v["ratio"]["count"], [round(v[m]["speed"]["mae"], 4) for m in METHODS])
    return result


if __name__ == "__main__":
    lock = Path("thermal.sha256").read_bytes()
    assert sha256(lock).hexdigest() == STAMP
    for line in lock.decode().splitlines():
        expected, name = line.split()
        assert sha256(Path(name).read_bytes()).hexdigest() == expected, name
    intake = runpy.run_path("thermal_intake.py")
    raw = Path("thermal/inputs.json").read_bytes()
    studies = json.loads(raw)
    forecasts = json.loads(Path("thermal/forecasts.json").read_bytes())
    assert forecasts["inputs_sha256"] == sha256(raw).hexdigest()
    assert set(forecasts["studies"]) == set(intake["PAPERS"])
    assert studies == [intake["prepare"](doi, True) for doi in intake["PAPERS"]]
    print("Verified thermal freeze and stripped inputs", flush=True)
    data = {s["doi"]: list(residuals(intake, s, forecasts["studies"][s["doi"]])) for s in studies}
    result = summarize(data)
    assert result["transfer"]["pooled"]["ratio"]["count"] == 728
    assert result["reference"]["pooled"]["ratio"]["count"] == 177
    # Previously exposed. This article influenced the choice of the reference scale.
    old = intake["prepare"](intake["EXPOSED"], True)
    with chdir("thermal"):
        predicted = runpy.run_path("thermal_predict.py")["predict"](old)
    rows = list(residuals(intake, old, predicted))
    by_temp = defaultdict(list)
    for _, t, r in rows:
        by_temp[t].append(r)
    development = summarize({old["doi"]: rows})
    development["temperatures"] = {str(t): stats({old["doi"]: g}) for t, g in by_temp.items()}
    development["source_sha256"] = old["source_sha256"]
    with Path("thermal_scores.json").open("x") as fp:
        json.dump(dict(result, previously_exposed=development, colour="Estimated", admitted=False, grants=[],
                       freeze_sha256=STAMP), fp, indent=2, sort_keys=True, allow_nan=False)
        fp.write("\n")
