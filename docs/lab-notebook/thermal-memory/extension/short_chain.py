"""Masked challenge. 'predict' runs on the sanitized design alone, in a different directory."""
from collections import Counter
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from cold_start import digest, kind, library, model, save

DOI = "10.1016/j.jct.2014.06.011"
SOURCE = Path("quarantine/j.jct.2014.06.011.json")
KEYS = {"WWZKQHOCKIZLMA-UHFFFAOYSA-N": "C"*8+"(=O)O", "GHVNFZFCNZKVNT-UHFFFAOYSA-N": "C"*10+"(=O)O",
        "KBPLFHHGFOOTCA-UHFFFAOYSA-N": "C"*8+"O", "MWKFXSUHUHTGQN-UHFFFAOYSA-N": "C"*10+"O"}


def mask():
    doc = json.loads(SOURCE.read_bytes())
    assert doc["Citation"]["sDOI"] == DOI
    names = {v["RegNum"]["nOrgNum"]: KEYS[v["sStandardInChIKey"]] for v in doc["Compound"]}
    assert len(names) == len(set(names.values())) == 4
    rows = []
    excluded = Counter()
    for g in doc["PureOrMixtureData"]:
        prop, = g["Property"]
        desc, = [p["ePropName"] for p in prop["Property-MethodID"]["PropertyGroup"].values()
                 if isinstance(p, dict)]
        if desc.startswith("Quadruple"):
            excluded["quadruple"] += len(g["NumValues"])
            continue
        k = kind(g)
        ids = [v["RegNum"]["nOrgNum"] for v in g["Component"]]
        assert len(ids) == len(set(ids)) == (2 if k in ("last_K", "te_K") else 1)
        for i, pt in enumerate(g["NumValues"]):
            x = None
            if k == "last_K":
                var, = g["Variable"]
                point, = pt["VariableValue"]
                assert var["nVarNumber"] == point["nVarNumber"] and var["VarPhaseID"]["eVarPhase"] == "Liquid"
                spec = var["VariableID"]
                assert spec["VariableType"]["eComponentComposition"] == "Mole fraction"
                assert spec["RegNum"]["nOrgNum"] == ids[0]
                x = point["nVarValue"]
                assert 0 <= x <= 1
                if x in (0, 1):
                    excluded["endpoints"] += 1
                    continue
            rows.append(dict(group=g["nPureOrMixtureDataNumber"], row=i, kind=k,
                             keys=[names[j] for j in ids], x=x))
    assert excluded == {"endpoints": 8, "quadruple": 3}
    assert Counter(r["kind"] for r in rows) == dict(tm_K=4, fusion_J_mol=4, te_K=5, last_K=57)
    refs, _ = library()
    return dict(sha256=digest(SOURCE), rows=rows,
                c12={k: vars(v) for k, v in refs.items() if k.count("C") == 12})


def forecast(design):
    estimates = {}
    for key in KEYS.values():
        ref = "C"*12 + key.lstrip("C")
        anchor = dict(smiles=ref, card=design["c12"][ref])
        anchored = model.fragments(key, anchor)
        mass = model.structure(key)[2]
        estimates[key] = dict(joback=model.Solid(**model.fragments(key)["card"]),
                              one_anchor=model.Solid(**anchored["card"]),
                              copy=model.Solid(**(anchor["card"] | {"g_mol": mass})))
    rows = []
    for row in design["rows"]:
        k = row["kind"]
        values = {}
        for tag in ("joback", "one_anchor", "copy"):
            cards = [estimates[key][tag] for key in row["keys"]]
            if k == "last_K":
                values[tag] = model.binary(cards, row["x"])
            elif k == "te_K":
                values[tag] = model.invariant(cards)[0]
            else:
                values[tag] = getattr(cards[0], k)
        rows.append(dict(group=row["group"], row=row["row"], kind=k, predictions=values))
    return model.report(source_sha256=design["sha256"], doi=DOI, rows=rows)


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("Keep the input assertions enabled")
    if sys.argv[1:] == ["mask"]:
        save(Path("design.json"), mask())
    elif sys.argv[1:] == ["predict"]:
        output = Path("short-forecast.json")
        save(output, forecast(json.loads(Path("design.json").read_bytes())))
        print(digest(output))
    else:
        raise SystemExit("expected mask or predict")
