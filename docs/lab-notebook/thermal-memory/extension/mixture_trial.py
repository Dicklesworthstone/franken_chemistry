"""Frozen six-pair challenge. The forecast process needs only the projected design."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from crystal_score import activity_inputs, bradley, document, fingerprint, pinned
from crystal_trial import model, save
from thermal import melting

DOI = "10.1016/j.fluid.2017.03.012"
SOURCE = "cffd608c9cd133767621bb59c35b710a23f7d2387b8c016c2665f444519dbd6a"
DESIGN = "e3aedec26a155c635e0a63e1ab34136f90ebab529bc218333c78c98bd455f2c5"
KEYS = ["CBFCDTFDPHXCNY", "POOSGDOYLQNASK", "ZUOUZKKEUPVFJK", "GLDOVTGHNKAZLK", "BTFJIXJJCSYFAL"]
CHAINS = {1: "C"*20, 2: "C"*24, 4: "C"*18+"O", 5: "C"*20+"O"}
GROUPS = {"CH3": "[1]CH2", "CH2": "[1]CH2", "OH": "[5]OH", "AC": "[3]ACH", "ACH": "[3]ACH"}
CALIBRATION = {"": (18, 16), "O": (16, 14)}
INPUT = Path("mixture-input.json")
OUTPUT = Path("mixture-forecast.json")


def inputs(design):
    assert design["doi"] == DOI and design["sha256"] == SOURCE
    refs = {"C"*n+s for s, counts in CALIBRATION.items() for n in counts}
    assert refs.isdisjoint(CHAINS.values())
    return dict(design=design, references=bradley(refs)[0], parameters=activity_inputs(GROUPS))


def counts(i):
    if i == 3:
        return {"ACH": 10, "AC": 2}
    key = CHAINS[i]
    n = key.count("C")
    if key.endswith("O"):
        return {"CH3": 1, "CH2": n-1, "OH": 1}
    return {"CH3": 2, "CH2": n-2}


def alternatives(i, anchors):
    key = CHAINS[i]
    suffix = key.lstrip("C")
    n = key.count("C")
    a, b = CALIBRATION[suffix]
    first, second = ("C"*k + suffix for k in (a, b))
    refs = {first: anchors[first], second: anchors[second]}
    return dict(copy=refs[first], linear=refs[first]+(n-a)*(refs[second]-refs[first])/(b-a),
                fixed=melting(key, {first: refs[first]}, exploratory=True)["tm_K"],
                damped=melting(key, refs, exploratory=True)["tm_K"])


def forecast(data):
    design = data["design"]
    assert design["doi"] == DOI and design["sha256"] == SOURCE
    cards = {c["id"]: c for c in design["compounds"]}
    assert list(cards) == [1, 2, 3, 4, 5]
    for i, key in enumerate(KEYS, 1):
        assert cards[i]["inchikey"] == key + "-UHFFFAOYSA-N"
        assert cards[i]["carbons"] == sum(q for k, q in counts(i).items() if k != "OH")
    assert data["references"].keys() == {"C"*n+s for s, ns in CALIBRATION.items() for n in ns}
    predicted = {i: alternatives(i, data["references"]) for i in CHAINS}
    rows = []
    for row in design["rows"]:
        a, b = row["ids"]
        x = row["x"]
        assert a in (1, 2, 3) and b in (4, 5) and 0 < x < 1
        params = dict(data["parameters"], counts=[counts(a), counts(b)])
        heats = [cards[i]["fusion_J_mol"] for i in (a, b)]
        values = {}
        for name in ("measured", "copy", "linear", "fixed", "damped"):
            tm = [cards[i]["tm_K"] if name == "measured" or i == 3 else predicted[i][name] for i in (a, b)]
            out = model.forecast([x, 1-x], tm, heats, [150., 500.], activity=params)
            values[name] = {k: out[k] for k in ("ideal_K", "unifac_K")}
        rows.append(dict(group=row["group"], row=row["row"], predictions=values))
    assert len({(r["group"], r["row"]) for r in rows}) == len(rows) == 58
    assert len({tuple(r["ids"]) for r in design["rows"]}) == 6
    return model.report(rows=rows, pure={str(i): p for i, p in predicted.items()},
                        design_sha256=fingerprint(design), parameter_sha256=fingerprint(data["parameters"]),
                        input_sha256=fingerprint(data))


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("Keep source assertions enabled")
    if sys.argv[1:] == ["prepare"]:
        path = Path("quarantine/cust-design.json")
        data = inputs(document(pinned(path, DESIGN)))
        save(INPUT, data)
    elif sys.argv[1:] == ["predict"]:
        data = forecast(document(pinned(INPUT, "6cc90d26933f3a3df9cfdf224e62c30908b14a7c12be5f9071f996137c363574")))
        save(OUTPUT, data)
    else:
        raise SystemExit("expected prepare or predict")
    print(fingerprint(data))
