"""Independent post-freeze checks for duplicate curves and mislabeled liquids."""
from collections import defaultdict
from pathlib import Path
import json
import runpy

base = runpy.run_path("score.py")


def duplicates(values, systems):
    curves = defaultdict(list)
    for key, row in values.items():
        curves[(key[0], systems[key])].append(tuple(sorted(row.items())))
    signatures = defaultdict(list)
    for identity, curve in curves.items():
        signatures[tuple(sorted(curve))].append(identity)
    return [dict(series=items, points=len(sig)) for sig, items in signatures.items() if len(items) > 1]


def audit():
    fc, _, y, _, systems = base["load"]()
    # Cross-check the second binary named in the paper title against all three mixture blocks.
    m = runpy.run_path("split.py")
    doi = "10.1021/je030218b"
    doc, _ = m["source"](doi)
    assert "ethanol + 2-methyl-1-propanol" in doc["Citation"]["sTitle"].lower()
    names = {c["RegNum"]["nOrgNum"]: c["sCommonName"][0] for c in doc["Compound"]}
    assert [names[i] for i in (1, 3, 4)] == ["ethyl acetate", "ethanol", "2-methyl-1-propanol"]
    blocks = {r["nPureOrMixtureDataNumber"]: r for r in doc["PureOrMixtureData"]}
    assert all({c["RegNum"]["nOrgNum"] for c in blocks[i]["Component"]} == {1, 4} for i in (22, 23, 24))
    dup = duplicates(y, systems)
    assert len(dup) == 1 and dup[0]["points"] == 19 and len(dup[0]["series"]) == 2
    flagged = {(doi, ("ethyl acetate", "2-methyl-1-propanol")), *dup[0]["series"]}
    assert {d for d, _ in flagged} == {doi, "10.1021/je900481e", "10.1021/je060052p"}
    # Even the shared lactate mole fractions agree.
    masked = json.loads(Path("isolated/inputs/pure.json").read_bytes())
    from decimal import Decimal
    curves = []
    for paper, pair in dup[0]["series"]:
        rows = next(v["rows"] for v in masked if v["doi"] == paper)
        series = []
        for i, row in enumerate(rows):
            if systems[paper, i] == pair:
                x = Decimal(str(row["x"]))
                series.append((x if pair[0] == "DL-ethyl lactate" else 1-x, y[paper, i]))
        curves.append(sorted(series))
    same_compositions = sum(a == b for a, b in zip(*curves, strict=True))
    kept = [key for key in y if (key[0], systems[key]) not in flagged]
    assert len(kept) == 280
    return dict(colour="Estimated", admitted=False, grants=[], duplicate_curves=dup,
                identical_with_fraction=same_compositions, title_conflict_blocks=[22, 23, 24],
                flagged=sorted(flagged), sensitivity_only=base["evaluate"](fc, y, kept))


if __name__ == "__main__":
    result = audit()
    print(result["duplicate_curves"], result["identical_with_fraction"])
    for k, methods in result["sensitivity_only"].items():
        print(k, [(name, round(r["mae"], 6), r["within"]) for name, r in methods.items()])
    with Path("audit.json").open("x") as fp:
        json.dump(result, fp, allow_nan=False, indent=2, sort_keys=True)
        fp.write("\n")
