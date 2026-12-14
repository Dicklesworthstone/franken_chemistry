"""Score the size-coordinate trial and separately revisit the five exposed papers."""
from contextlib import chdir
from hashlib import sha256
import json
from math import isfinite
from pathlib import Path
import runpy

if not __debug__:
    raise RuntimeError("Enable assertions")
STAMP = "0e0e6bb4aa9e81a3b83f70a181512c494b7660221dbcffa32b1130eea9cb10ae"


def evaluate(intake, studies, predictions, modes):
    stats = runpy.run_path("thermal_score.py")["stats"]
    errors = {}
    for d in studies:
        doi = d["doi"]
        doc, digest = intake["m"]["read"](doi)
        result = predictions[doi]
        assert digest == result["source_sha256"] == d["source_sha256"]
        blocks = {b["nPureOrMixtureDataNumber"]: b for b in doc["PureOrMixtureData"]}
        errors[doi] = []
        used = set()
        for system, forecasts in zip(d["systems"], result["systems"], strict=True):
            for r, estimates in zip(system["rows"], forecasts, strict=True):
                assert set(estimates) == set(modes)
                assert r["t"] != system["ref"] or r["x"] not in [s["x"] for s in system["samples"]]
                for block, j in r["loc"].values():
                    assert (block, j) not in used and j >= 0
                    used.add((block, j))
                y = {k: intake["value"](blocks, *loc) for k, loc in r["loc"].items()}
                z0 = y["rho"]*y["c"]
                row = {}
                for mode, v in estimates.items():
                    assert set(y) == set(v) == {"rho", "c"}
                    assert all(isfinite(a) and a > 0 for a in [*v.values(), *y.values()])
                    dr, dc = v["rho"]-y["rho"], v["c"]-y["c"]
                    z = v["rho"]*v["c"]
                    row[mode] = dict(dr=dr, dc=dc, joint=abs(dc) <= 15 and abs(dr) <= 5,
                                     device=abs(10000/v["c"]-10000/y["c"]) <= .02
                                     and 2*abs(z-z0)/(z+z0) <= .01)
                errors[doi].append(row)
    summary = dict(pooled=stats(errors, modes),
                   papers={doi: stats({doi: v}, modes) for doi, v in errors.items()})
    for doi, v in {**summary["papers"], "pooled": summary["pooled"]}.items():
        print(doi, v["reduced"]["count"], [(v[k]["joint"], v[k]["density"]["mae"], v[k]["speed"]["mae"])
                                            for k in modes])
    return summary


if __name__ == "__main__":
    lock = Path("size.sha256").read_bytes()
    assert sha256(lock).hexdigest() == STAMP
    for line in lock.decode().splitlines():
        h, name = line.split()
        assert sha256(Path(name).read_bytes()).hexdigest() == h, name
    intake = runpy.run_path("thermal_intake.py")
    raw = Path("size/inputs.json").read_bytes()
    studies = json.loads(raw)
    with chdir("size"):
        predictor = runpy.run_path("size_predict.py")
    modes = predictor["MODES"]
    forecasts = json.loads(Path("size/forecasts.json").read_bytes())
    assert forecasts["inputs_sha256"] == sha256(raw).hexdigest()
    assert set(forecasts["studies"]) == set(predictor["PAPERS"])
    assert studies == [intake["prepare"](doi, True) for doi in predictor["PAPERS"]]
    print("Verified size freeze and stripped inputs", flush=True)
    report = evaluate(intake, studies, forecasts["studies"], modes)
    previous = json.loads(Path("thermal/inputs.json").read_bytes())
    assert previous == [intake["prepare"](doi, True) for doi in intake["PAPERS"]]
    with chdir("size"):
        exposed = {s["doi"]: predictor["predict"](s) for s in previous}
    repeat = evaluate(intake, previous, exposed, modes)
    old = json.loads(Path("thermal_scores.json").read_bytes())
    assert repeat["pooled"]["reduced"] == old["all"]["pooled"]["ratio"]
    with Path("size_scores.json").open("x") as fp:
        json.dump(dict(report, colour="Estimated", admitted=False, grants=[], previously_exposed=repeat,
                       freeze_sha256=STAMP), fp, indent=2, sort_keys=True, allow_nan=False)
        fp.write("\n")
