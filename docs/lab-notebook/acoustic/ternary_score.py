"""Reveal ternary mixtures and compare the two information sets on identical states."""
from pathlib import Path
import json
import runpy

base = runpy.run_path("score.py")
ROOT = "018ed88e20ae338fb29c5778d129ddb6ad74f339da581ae2ebb0956520bdd0f5"
PRIMARY = {"rho": "additive", "n": "volume", "c": "volume"}


def score():
    verify = base["check_file"]
    hashes = {path: h for h, path in map(str.split, verify("ternary.sha256", ROOT).decode().splitlines())}
    for path, h in hashes.items():
        verify(path, h)
    mod = runpy.run_path("ternary_mask.py")
    d = json.loads(Path("isolated/inputs/ternary.json").read_bytes())
    assert mod["prepare"]() == d
    f = json.loads(Path("isolated/ternary_predictions.json").read_bytes())
    assert f["inputs_sha256"] == hashes["isolated/inputs/ternary.json"]
    raw, stamp = mod["m"]["source"](d["doi"])
    assert stamp == d["sha256"] == f["source_sha256"] and f["doi"] == d["doi"]
    blocks = {r["nPureOrMixtureDataNumber"]: r for r in raw["PureOrMixtureData"]}
    assert len(blocks) == len(raw["PureOrMixtureData"])
    y, seen = {}, set()
    for i, row in enumerate(d["rows"]):
        y[i] = {}
        for k, (block, j) in row["locators"].items():
            assert (block, j) not in seen
            seen.add((block, j))
            record = blocks[block]
            assert sorted(v["RegNum"]["nOrgNum"] for v in record["Component"]) == [1, row["alcohol"], 4]
            value, = record["NumValues"][j]["PropertyValue"]
            assert record["Property"][0]["nPropNumber"] == value["nPropNumber"]
            y[i][k] = float(value["nPropValue"])
            assert y[i][k] > 0
    assert len(seen) == 198 and len(y) == len(f["rows"]) == 66

    def evaluate(indices, method):
        fc = [r[method] for r in f["rows"]]
        metrics = {k: {name: base["metrics"]([fc[i][k][name]-y[i][k] for i in indices], limit)
                       for name in fc[0][k]} for k, limit in base["LIMITS"].items()}
        joint = sum(all(abs(fc[i][k][name]-y[i][k]) <= base["LIMITS"][k] for k, name in PRIMARY.items())
                    for i in indices)
        return dict(metrics=metrics, joint=joint, count=len(indices))

    scores = {}
    for a, name in ((None, "pooled"), (2, "methanol"), (3, "ethanol")):
        indices = [i for i, row in enumerate(d["rows"]) if a is None or a == row["alcohol"]]
        scores[name] = {method: evaluate(indices, method) for method in ("pure", "stock")}
    return dict(colour="Estimated", admitted=False, grants=[], frozen_sha256=ROOT, scores=scores)


if __name__ == "__main__":
    out = score()
    for group, methods in out["scores"].items():
        for kind, r in methods.items():
            print(group, kind, r["joint"], "/", r["count"],
                  [(k, round(r["metrics"][k][m]["mae"], 6), r["metrics"][k][m]["within"]) for k, m in PRIMARY.items()])
    with Path("ternary_scores.json").open("x") as fp:
        json.dump(out, fp, allow_nan=False, sort_keys=True, indent=2)
        fp.write("\n")
