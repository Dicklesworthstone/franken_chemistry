"""Mask the ketone study, then forecast in a directory with only crystal-input.json."""
import json
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from cold_start import digest, kind, library, model, molar_mass, save
from thermal_crystal import chain, melting

STUDY = Path("quarantine/je100725a.json")
SOURCE = "75ff29b9274cc4b7b7fc04f72cd3f5d60de44b064d051a5db1dfc7fafe8981c7"
INPUT = Path("crystal-input.json")
OUTPUT = Path("crystal-forecast.json")
CAS = {
    "(=O)O": "142621 124072 334485 143077 544638 57103 57114 506309 112856 557595".split(),
    "O": "111273 111875 112301 112538 112721 36653824 112925 629969 661198 506514".split(),
}
KEYS = ("CATSNJVOTSVZJV VKCYHJWLYTUGCC KYWIYKKSMDLRDC LSKONYYRONEBKA CYIFVRUOHKNECG "
        "KBPLFHHGFOOTCA MWKFXSUHUHTGQN LQZZUXJYWNFBMV").split()


def study():
    assert digest(STUDY) == SOURCE
    doc = json.loads(STUDY.read_bytes())
    assert doc["Citation"]["sDOI"] == "10.1021/je100725a"
    ids = {v["RegNum"]["nOrgNum"]: v for v in doc["Compound"]}
    assert sorted(ids) == list(range(1, 9))
    for i, key in enumerate(KEYS, 1):
        assert ids[i]["sStandardInChIKey"] == key + "-UHFFFAOYSA-N"
    groups = {g["nPureOrMixtureDataNumber"]: g for g in doc["PureOrMixtureData"]}
    assert sorted(groups) == list(range(1, 52))
    return ids, groups


def observed(row):
    value, = row["PropertyValue"]
    return value["nPropValue"]


def mask():
    ids, groups = study()
    cards, _ = library()
    anchors = {k: v.tm_K for k, v in cards.items()}
    partners, alcohols, rows = {}, {}, []
    for i, compound in ids.items():
        props = {"fusion_J_mol": [], "tm_K": []}
        for index in range(1, 22):
            g = groups[index]
            component, = g["Component"]
            if component["RegNum"]["nOrgNum"] != i:
                continue
            name = kind(g)
            if i >= 6 and name == "tm_K":
                continue
            row, = g["NumValues"]
            props[name].append(observed(row))
        heat, = props["fusion_J_mol"]
        formula = compound["sFormulaMolec"]
        if i <= 5:
            assert len(props["tm_K"]) == 2
            partners[str(i)] = vars(model.Solid(molar_mass(formula), mean(props["tm_K"]), heat * 1000))
        else:
            n = 8 + 2 * (i - 6)
            assert formula == f"C{n}H{2*n+2}O"
            alcohols[str(i)] = dict(smiles="C"*n + "O", fusion_J_mol=heat * 1000)
    endpoints = 0
    for index in range(22, 52):
        g = groups[index]
        assert kind(g) == "last_K"
        a, b = sorted(v["RegNum"]["nOrgNum"] for v in g["Component"])
        assert str(a) in partners and str(b) in alcohols
        var, *rest = g["Variable"]
        assert var["nVarNumber"] == 1 and var["VarPhaseID"]["eVarPhase"] == "Liquid"
        spec = var["VariableID"]
        assert spec["VariableType"]["eComponentComposition"] == "Mole fraction"
        assert spec["RegNum"]["nOrgNum"] == a
        if rest:
            pressure, = rest
            assert pressure["VariableID"]["VariableType"]["ePressure"] == "Pressure, kPa"
        for j, pt in enumerate(g["NumValues"]):
            vv = {v["nVarNumber"]: v["nVarValue"] for v in pt["VariableValue"]}
            assert len(vv) == len(g["Variable"]) and vv.get(2, 101) == 101
            x = vv[1]
            assert 0 <= x <= 1
            if x in (0, 1):
                endpoints += 1
                continue
            rows.append([index, j, str(a), str(b), x])
    assert endpoints == 30 and len(rows) == 297 and len({tuple(r[2:4]) for r in rows}) == 15
    return dict(source=SOURCE, anchors=anchors, partners=partners, alcohols=alcohols, rows=rows)


def neighbors(key, anchors, minimum=0):
    n, family = chain(key)
    eligible = [k for k in anchors if k != key and chain(k)[1] == family and chain(k)[0] >= minimum]
    first, second = sorted(eligible, key=lambda k: (abs(chain(k)[0] - n), chain(k)[0]))[:2]
    return {first: anchors[first], second: anchors[second]}


def predict(key, refs):
    n, _ = chain(key)
    a, b = refs
    i, j = chain(a)[0], chain(b)[0]
    assert (abs(n-i), i) <= (abs(n-j), j)
    return dict(copy=refs[a], increment=refs[a] + 11.27*(n-i),
                linear=refs[a] + (refs[b]-refs[a])*(n-i)/(j-i),
                fixed=melting(key, {a: refs[a]})["tm_K"], reciprocal=melting(key, refs)["tm_K"])


def liquidus(partner, alcohol, x, tm):
    mass = model.structure(alcohol["smiles"])[2]
    return model.binary([model.Solid(**partner), model.Solid(mass, tm, alcohol["fusion_J_mol"])], x)


def forecast(data):
    assert data["source"] == SOURCE
    panel = {}
    for suffix, codes in CAS.items():
        for n, cas in zip(range(6, 25, 2), codes, strict=True):
            key = "C"*n + suffix
            refs = neighbors(key, data["anchors"])
            panel[cas] = dict(smiles=key, temperatures=predict(key, refs))
    tests = {}
    for mode in ("next", "joint"):
        pure = {}
        for b, alcohol in data["alcohols"].items():
            key = alcohol["smiles"]
            minimum = chain(key)[0] + 2 if mode == "next" else 14
            pure[b] = predict(key, neighbors(key, data["anchors"], minimum))
        rows = []
        for index, j, a, b, x in data["rows"]:
            values = {name: liquidus(data["partners"][a], data["alcohols"][b], x, tm)
                      for name, tm in pure[b].items()}
            rows.append([index, j, values])
        tests[mode] = dict(pure=pure, rows=rows)
    return model.report(webbook=panel, ketones=tests)


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("Keep the input assertions enabled")
    if sys.argv[1:] == ["mask"]:
        save(INPUT, mask())
        print(digest(INPUT))
    elif sys.argv[1:] == ["predict"]:
        save(OUTPUT, forecast(json.loads(INPUT.read_bytes())))
        print(digest(OUTPUT))
    else:
        raise SystemExit("expected mask or predict")
