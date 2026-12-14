"""Score the second locked experiment and test both pairs. No measured rows exported."""
from decimal import Decimal as D
from pathlib import Path
import json
import runpy

base = runpy.run_path("score.py")
verify = base["check_file"]
ROOT = "b31e545f0a67bb28be559966248d3472672876466d5e847a6d8d559c769c481a"


def read(r, index):
    prop, = r["Property"]
    v, = r["NumValues"][index]["PropertyValue"]
    assert prop["nPropNumber"] == v["nPropNumber"]
    meta, u = prop["CombinedUncertainty"], v["CombinedUncertainty"]
    assert meta["nCombUncertAssessNum"] == u["nCombUncertAssessNum"]
    assert meta["nCombUncertLevOfConfid"] == 95 and meta["sCombUncertEvaluator"] == "Data file compiler"
    y, width = D(v["nPropValue"]), D(u["nCombExpandUncertValue"])
    assert y > width >= 0
    return y, width


def check_limits(m, blocks):
    controls, endpoints = {}, []
    for block, r in blocks.items():
        prop, = r["Property"]
        spec, = [v for v in prop["Property-MethodID"]["PropertyGroup"].values() if isinstance(v, dict)]
        k = m["PROPS"].get(spec["ePropName"])
        if k is None:
            continue
        ids = [v["RegNum"]["nOrgNum"] for v in r["Component"]]
        if len(ids) == 1:
            assert len(r["NumValues"]) == 1 and (ids[0], k) not in controls
            controls[ids[0], k] = read(r, 0)
        else:
            for index, row in enumerate(r["NumValues"]):
                conditions = m["conditions"](r, row)
                x = conditions["Mole fraction"]
                if x in (0, 1):
                    i, = [a for a in ids if (a == conditions["id"]) == (x == 1)]
                    endpoints.append((block, i, k, *read(r, index)))
    flags = []
    for block, i, k, y, u in endpoints:
        value, width = controls[i, k]
        if abs(y-value) > u+width:
            flags.append([block, i, k])
    return dict(endpoints=len(endpoints), flagged=flags)


def impedance(y, widths, fast, slow):
    def z(key, sign):
        return (y[key]["rho"]+sign*widths[key]["rho"])*(y[key]["c"]+sign*widths[key]["c"])

    def spread(a, b):
        return 2*abs(a-b)/(a+b)

    nominal = spread(z(fast, 0), z(slow, 0))
    worst = max(spread(z(fast, i), z(slow, j)) for i in (-1, 1) for j in (-1, 1))
    speed = y[fast]["c"]-y[slow]["c"]
    lower = speed-widths[fast]["c"]-widths[slow]["c"]
    delay = 10000*(1/y[slow]["c"]-1/y[fast]["c"])
    return dict(mismatch=float(nominal), worst_mismatch=float(worst), speed_gap=float(speed),
                min_speed_gap=float(lower), derived_delay_us=float(delay),
                point_pass=nominal <= D(".01") and speed >= 40,
                worst_case_pass=worst <= D(".01") and lower >= 40)


def score():
    frozen = verify("transfer.sha256", ROOT).decode()
    hashes = {path: h for h, path in map(str.split, frozen.splitlines())}
    for path, h in hashes.items():
        verify(path, h)
    mask = runpy.run_path("transfer_mask.py")
    m = mask["m"]
    docs = json.loads(Path("isolated/inputs/transfer.json").read_bytes())
    assert docs == json.loads(json.dumps(mask["prepare"]()))
    frozen_fc = json.loads(Path("isolated/transfer_predictions.json").read_bytes())
    assert frozen_fc["inputs_sha256"] == hashes["isolated/inputs/transfer.json"]
    assert json.loads(Path("isolated/bridge.json").read_bytes())["forecast_sha256"] == hashes["isolated/transfer_predictions.json"]
    result = {}
    _, _, all_rows, _, systems = base["load"]()
    for d in docs:
        doi = d["doi"]
        source, digest = m["source"](doi)
        record = frozen_fc["studies"][doi]
        assert digest == d["sha256"] == record["sha256"]
        blocks = {r["nPureOrMixtureDataNumber"]: r for r in source["PureOrMixtureData"]}
        assert len(blocks) == len(source["PureOrMixtureData"])
        checks = check_limits(m, blocks)
        optical = doi == mask["ETHERS"]
        assert checks["endpoints"] == (18 if optical else 32)
        seen, y, u = set(), {}, {}
        assert len(d["rows"]) == len(record["rows"])
        for i, row in enumerate(d["rows"]):
            key = (doi, i)
            y[key], u[key] = {}, {}
            systems[key] = tuple(a["name"] for a in row["cards"])
            for k, (block, j, _) in row["locators"].items():
                assert (block, j) not in seen
                seen.add((block, j))
                r = blocks[block]
                assert sorted(a["RegNum"]["nOrgNum"] for a in r["Component"]) == row["pair"]
                y[key][k], u[key][k] = read(r, j)
            assert set(y[key]) == set(record["rows"][i]) == ({"rho", "c", "n"} if optical else {"rho", "c"})
        all_rows.update(y)
        fc = record["rows"]
        fast, slow = [(doi, i) for i in record["design"]["best"]["fast_slow"]]
        if optical:
            trial = base["trial"]({"best": {"fast_slow": [[fast, slow]]}}, {doi: fc}, y, u, 30)
        else:
            trial = impedance(y, u, fast, slow)

        def metrics(keys):
            return {k: {name: base["metrics"]([fc[i][k][name]-float(y[d, i][k]) for d, i in keys],
                                              base["LIMITS"][k]) for name in methods}
                    for k, methods in fc[0].items()}

        by_system = {" + ".join(pair): metrics([key for key in y if systems[key] == pair])
                     for pair in sorted({systems[key] for key in y})}
        result[doi] = dict(checks=checks, metrics=metrics(y), trial=trial, by_system=by_system)
    audit = runpy.run_path("audit.py")
    duplicates = audit["duplicates"](all_rows, systems)
    new_flags = [v for v in duplicates if any(doi in result for doi, _ in v["series"])]
    return dict(colour="Estimated", admitted=False, grants=[], frozen_sha256=ROOT,
                studies=result, new_duplicate_curves=new_flags)


if __name__ == "__main__":
    result = score()
    for doi, study in result["studies"].items():
        print(doi, study["checks"], study["trial"])
        for k, methods in study["metrics"].items():
            print(k, [(method, round(r["mae"], 6), r["within"]) for method, r in methods.items()])
    print("New duplicates", result["new_duplicate_curves"])
    with Path("transfer_scores.json").open("x") as fp:
        json.dump(result, fp, sort_keys=True, indent=2, allow_nan=False)
        fp.write("\n")
