"""Check and score the locked one-anchor run without writing joined tables."""
from hashlib import sha256
from math import isfinite
from pathlib import Path
from statistics import fmean
import json
import runpy
import sys

base = runpy.run_path("score.py")
ROOT = "7e3cb89e04de1138b28304a73dfd3560d25baba20b89299de3cc42c3c85f0035"
STRESS = "5a3f0527bbf887258139a816798285fd1456b402b1a8a5dfa740bfcf19bee618"


def load(stress=False):
    folder = Path("stress" if stress else "sparse")
    manifest = folder.with_suffix(".sha256").read_bytes()
    assert sha256(manifest).hexdigest() == (STRESS if stress else ROOT)
    for line in manifest.decode().splitlines():
        h, name = line.split()
        if sha256(Path(name).read_bytes()).hexdigest() != h:
            raise ValueError(f"Digest mismatch for {name}")
    mask = runpy.run_path("curvature.py" if stress else "sparse_mask.py")
    source = runpy.run_path("mask.py")
    raw = (folder/"controls.json").read_bytes()
    fc = json.loads((folder/"forecast.json").read_bytes())
    assert sha256(raw).hexdigest() == fc["input_sha256"]
    docs = json.loads(raw)
    assert [d["doi"] for d in docs] == mask["PAPERS"]
    cases = []
    for d in docs:
        doi = d["doi"]
        assert d == mask["parse" if stress else "extract"](doi, strip=True)
        doc, digest = source["read"](doi)
        study = fc["studies"][doi]
        assert digest == d["source_sha256"] == study["source_sha256"]
        blocks = {b["nPureOrMixtureDataNumber"]: b for b in doc["PureOrMixtureData"]}
        seen = set()
        for s, forecasts in zip(d["systems"], study["systems"], strict=True):
            reference = 298.15 if stress else s["reference"]
            anchors = s["samples"] if stress else [s["anchor"]]
            for row, pred in zip(s["targets"], forecasts, strict=True):
                assert row["t"] != reference or row["x"] not in {a["x"] for a in anchors}
                truth = {}
                for k, (block, index) in row["loc"].items():
                    assert (block, index) not in seen
                    seen.add((block, index))
                    b = blocks[block]
                    assert len(b["Component"]) == 2
                    obs, = b["NumValues"][index]["PropertyValue"]
                    assert obs["nPropNumber"] == b["Property"][0]["nPropNumber"]
                    truth[k] = float(obs["nPropValue"])
                    assert isfinite(truth[k]) and truth[k] > 0
                key = (doi, row["t"] == reference, tuple(s["ids"]), row["t"], row["x"])
                cases.append((key, truth, pred))
    assert len(cases) == len({key for key, _, _ in cases}) == (758 if stress else 702)
    return cases


def score(stress=False):
    cases = load(stress)
    evaluate = base["evaluate"]
    pooled = evaluate(cases)
    papers = {doi: evaluate([r for r in cases if r[0][0] == doi]) for doi in sorted({r[0][0] for r in cases})}
    macro = {k: {m: fmean(p["metrics"][k][m]["mae"] for p in papers.values())
                 for m in table} for k, table in pooled["metrics"].items()}
    return dict(colour="Estimated", admitted=False, grants=[], freeze=STRESS if stress else ROOT, pooled=pooled,
                by_paper=papers, equal_paper_mae=macro,
                same_T=evaluate([r for r in cases if r[0][1]]), other_T=evaluate([r for r in cases if not r[0][1]]))


if __name__ == "__main__":
    assert sys.argv[1:] in ([], ["stress"])
    stress = bool(sys.argv[1:])
    r = score(stress)
    for k, models in r["pooled"]["metrics"].items():
        for name, v in models.items():
            print(k, name, v["within"], *[round(s, 7) for s in
                  (v["mae"], r["equal_paper_mae"][k][name], v["worst"])])
    for key in ("pooled", "same_T", "other_T"):
        print(key, r[key]["n"], r[key]["joint"], r[key]["timing"]["three" if stress else "reduced"])
    for doi, p in r["by_paper"].items():
        print(doi, p["n"], p["joint"])
    with Path("stress_scores.json" if stress else "sparse_scores.json").open("x") as fp:
        json.dump(r, fp, sort_keys=True, allow_nan=False, indent=2)
        fp.write("\n")
