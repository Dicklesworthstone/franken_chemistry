"""Reveal only after checking the original forecast and input digests. Export derived comparisons."""
from decimal import Decimal
from hashlib import sha256
from math import fsum
from pathlib import Path
from statistics import fmean
import json
import runpy

if not __debug__:
    raise RuntimeError("Run with assertions enabled")
ROOT = "080f90c95c7ba88204267cd0618f034febeb98a6f170165d06da65058eba0cdb"
LIMITS = dict(rho=5, n=.001, c=15)


def check_file(path, digest):
    raw = Path(path).read_bytes()
    if sha256(raw).hexdigest() != digest:
        raise ValueError(f"Digest mismatch for {path}")
    return raw


def load():
    frozen = check_file("frozen.sha256", ROOT).decode()
    hashes = {path: h for h, path in map(str.split, frozen.splitlines())}
    for path in ("split.py", "protocol.md", "isolated/predict.py", "isolated/design.py"):
        check_file(path, hashes[path])

    def read(path):
        return json.loads(check_file(path, hashes[path]))

    forecasts = read("isolated/predictions.json")
    extra = read("isolated/secondary.json")
    inputs = read("isolated/inputs/pure.json")
    assert extra["forecast_sha256"] == hashes["isolated/predictions.json"]
    assert forecasts["inputs_sha256"] == hashes["isolated/inputs/pure.json"]
    split = runpy.run_path("split.py")
    assert [d["doi"] for d in inputs] == split["PAPERS"]
    assert set(forecasts["rows"]) == set(forecasts["sources"]) == set(split["PAPERS"])
    measured, widths, identities = {}, {}, {}
    for d in inputs:
        doi = d["doi"]
        source, digest = split["source"](doi)
        assert forecasts["sources"][doi] == digest == d["sha256"]
        assert d == json.loads(json.dumps(split["mask"](doi)))
        blocks = {r["nPureOrMixtureDataNumber"]: r for r in source["PureOrMixtureData"]}
        assert len(blocks) == len(source["PureOrMixtureData"])
        seen = set()
        assert len(d["rows"]) == len(forecasts["rows"][doi])
        for i, row in enumerate(d["rows"]):
            key = (doi, i)
            identities[key] = tuple(a["name"] for a in row["cards"])
            measured[key], widths[key] = {}, {}
            for k, (block, j, _) in row["locators"].items():
                assert (block, j) not in seen and d["blocks"][str(block)][0] == k
                seen.add((block, j))
                record = blocks[block]
                assert sorted(a["RegNum"]["nOrgNum"] for a in record["Component"]) == row["pair"]
                prop, = record["Property"]
                obs, = record["NumValues"][j]["PropertyValue"]
                assert obs["nPropNumber"] == prop["nPropNumber"]
                meta, u = prop["CombinedUncertainty"], obs["CombinedUncertainty"]
                assert meta["nCombUncertAssessNum"] == u["nCombUncertAssessNum"]
                assert meta["nCombUncertLevOfConfid"] == 95 and meta["sCombUncertEvaluator"] == "Data file compiler"
                measured[key][k] = Decimal(obs["nPropValue"])
                widths[key][k] = Decimal(u["nCombExpandUncertValue"])
                assert measured[key][k] > 0 and widths[key][k] >= 0
            assert set(measured[key]) == set(LIMITS)
    assert len(measured) == 337 and len(set(identities.values())) == 14
    return forecasts["rows"], forecasts["design"] | extra["design"], measured, widths, identities


def metrics(errors, limit):
    return dict(count=len(errors), within=sum(abs(e) <= limit for e in errors),
                mae=fmean(map(abs, errors)), bias=fmean(errors), worst=max(map(abs, errors)))


def evaluate(fc, measured, keys):
    models = next(iter(fc.values()))[0]
    return {k: {method: metrics([fc[d][i][k][method] - float(measured[d, i][k])
                                 for d, i in keys], limit) for method in models[k]}
            for k, limit in LIMITS.items()}


def trial(choice, fc, measured, widths, threshold):
    pairs = choice["best"]["fast_slow"]
    results = []
    for a, b in pairs:
        fast, slow = tuple(a), tuple(b)
        p, q = fc[a[0]][a[1]], fc[b[0]][b[1]]
        f, s = measured[fast], measured[slow]
        gn, gc = abs(f["n"]-s["n"]), f["c"]-s["c"]
        un, uc = (widths[fast][k]+widths[slow][k] for k in ("n", "c"))
        limit = Decimal(".001")
        results.append(dict(
            predicted_index_gap={k: abs(p["n"][k]-q["n"][k]) for k in ("LL", "volume")},
            predicted_speed_gap={k: p["c"][k]-q["c"][k] for k in ("Wood", "Nomoto")},
            predicted_delay_us={k: 1e4*(1/q["c"][k]-1/p["c"][k]) for k in ("Wood", "Nomoto")},
            index_gap=float(gn), speed_gap=float(gc), derived_delay_us=float(10000*(1/s["c"]-1/f["c"])),
            index_width_sum=float(un), speed_width_sum=float(uc),
            point_pass=gn <= limit and gc >= threshold,
            worst_case_pass=gn+un <= limit and gc-uc >= threshold,
            best_case_pass=gn-un <= limit and gc+uc >= threshold))
    return dict(conditions=results, **{name: all(r[name] for r in results)
                for name in ("point_pass", "worst_case_pass", "best_case_pass")})


def score():
    fc, designs, measured, widths, identities = load()
    pooled = evaluate(fc, measured, measured)
    papers = {doi: evaluate(fc, measured, [key for key in measured if key[0] == doi]) for doi in fc}
    systems = {" + ".join(names): evaluate(fc, measured, [k for k, v in identities.items() if v == names])
               for names in sorted(set(identities.values()))}
    macro = {k: {method: fmean(p[k][method]["mae"] for p in papers.values())
                 for method in methods} for k, methods in pooled.items()}
    outcomes = {name: trial(pick, fc, measured, widths, 10 if name == "4" else 30)
                for name, pick in designs.items()}
    return dict(colour="Estimated", admitted=False, grants=[], frozen_sha256=ROOT, pooled=pooled,
                by_paper=papers, by_system=systems, equal_paper_mae=macro, designs=outcomes)


if __name__ == "__main__":
    results = score()
    with Path("scores.json").open("x") as fp:
        json.dump(results, fp, sort_keys=True, allow_nan=False, indent=2)
        fp.write("\n")
    for k, models in results["pooled"].items():
        for method, m in models.items():
            print(k, method, m["within"], *(round(v, 7) for v in (m["mae"], results["equal_paper_mae"][k][method],
                                                                m["bias"], m["worst"])))
    for name, trial_result in results["designs"].items():
        for r in trial_result["conditions"]:
            print(name, r["index_gap"], r["speed_gap"], r["derived_delay_us"], r["index_width_sum"],
                  r["speed_width_sum"], r["point_pass"], r["worst_case_pass"], r["best_case_pass"])
