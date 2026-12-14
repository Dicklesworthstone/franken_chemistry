"""Choose three controls using composition only. Never inspect a remaining ternary value."""
from collections import defaultdict
from copy import deepcopy
from decimal import Decimal
from itertools import combinations
from math import fsum
from pathlib import Path
import json
import runpy

if not __debug__:
    raise RuntimeError("Enable assertions")
mask = runpy.run_path("mask.py")
MASS = "10.1021/je201010s"
WATER = "10.1016/j.jct.2016.07.041"
PAPERS = ["10.1021/je050031f", "10.1021/je050367p", "10.1021/je700626v", MASS, WATER]
mask["ATOMIC"]["B"] = 10.81


def water_density(t):
    """Kell atmospheric-pressure correlation, Celsius argument, output kg/m³."""
    c = t-273.15
    assert 19.99 <= c <= 60.01
    return (999.83952 + 16.945176*c - .0079870401*c**2 - 46.170461e-6*c**3
            + 105.56302e-9*c**4 - 280.54253e-12*c**5)/(1+.01687985*c)


def ordinate(points, x):
    if x in points:
        return points[x]
    lo = max(v for v in points if v < x)
    hi = min(v for v in points if v > x)
    return points[lo]+float((x-lo)/(hi-lo))*(points[hi]-points[lo])


def extra(doi, strip=False):
    """Two stress studies. Pure and pair data only plus interior locations."""
    doc, digest = mask["read"](doi)
    ids = {v["RegNum"]["nOrgNum"]: v["sStandardInChIKey"] for v in doc["Compound"]}
    masses = {v["RegNum"]["nOrgNum"]: mask["molar_mass"](v["sFormulaMolec"]) for v in doc["Compound"]}
    assert len(set(ids.values())) == 3 and ids[3] == "XLYOFNOQVPJJNP-UHFFFAOYSA-N"
    pure = defaultdict(dict)
    binary = defaultdict(dict)
    targets = defaultdict(dict)
    fields = ("rho", "n") if doi == MASS else ("rho",)
    for b in doc["PureOrMixtureData"]:
        prop, = b["Property"]
        spec, = [v for v in prop["Property-MethodID"]["PropertyGroup"].values() if isinstance(v, dict)]
        k = mask["PROPS"].get(spec["ePropName"])
        if k not in fields:
            continue
        assert [p["ePhase"] for p in b["PhaseID"]] == ["Liquid"]
        components = tuple(sorted(v["RegNum"]["nOrgNum"] for v in b["Component"]))
        # Read the original decimal coordinates. Only modify the parser's local copy.
        layout = dict(b, Variable=deepcopy(b["Variable"]))
        for v in layout["Variable"]:
            vt = v["VariableID"]["VariableType"]
            if "eComponentComposition" in vt:
                assert vt["eComponentComposition"] == ("Mass fraction" if doi == MASS else "Mole fraction")
                vt["eComponentComposition"] = "Mole fraction"
        for j, row in enumerate(b["NumValues"]):
            state, x = mask["conditions"](layout, row, components)
            assert state["Pressure, kPa"] in (101, 101.325) and len(state) == 2
            t = state["Temperature, K"]
            fractions = tuple(x[i] for i in components)
            if len(components) == 3:
                if strip:
                    del row["PropertyValue"]
                if min(fractions) > 0:
                    loc = targets[t, fractions]
                    assert k not in loc
                    loc[k] = [b["nPureOrMixtureDataNumber"], j]
                continue
            obs, = row["PropertyValue"]
            assert prop["nPropNumber"] == obs["nPropNumber"]
            y = float(obs["nPropValue"])
            if len(components) == 1:
                card = pure[t, components[0]]
                assert k not in card
                card[k] = y
            else:
                points = binary[t, components, k]
                assert fractions[0] not in points
                points[fractions[0]] = y

    def mole(components, fractions):
        vals = [float(z) / (masses[i] if doi == MASS else 1.)
                for i, z in zip(components, fractions, strict=True)]
        return {ids[i]: v/fsum(vals) for i, v in zip(components, vals, strict=True)}

    def cards(t, components):
        return {ids[i]: dict(kg_mol=masses[i], **pure[t, i]) for i in components}

    models, rows = [], []
    for index, temp in enumerate(sorted({t for t, _ in targets})):
        if doi == WATER:
            assert (temp, 3) not in pure
            pure[temp, 3] = dict(rho=water_density(temp))
        assert all(set(pure[temp, i]) == set(fields) for i in ids)
        pairs = []
        for i, j in combinations((1, 2, 3), 2):
            source_t = 323.15 if doi == MASS and (i, j) == (1, 2) else temp
            curves = {k: binary[source_t, (i, j), k] for k in fields}
            for k, curve in curves.items():
                assert len(curve) >= 8
                for z, component in ((Decimal(1), i), (Decimal(0), j)):
                    control = pure[source_t, component][k]
                    if z in curve:
                        assert abs(curve[z]-control) <= {"rho": .11, "n": .0001}[k]
                    curve[z] = control
            samples = []
            for z in sorted(curves["rho"]):
                if 0 < z < 1:
                    x = mole((i, j), (z, 1-z))[ids[i]]
                    samples.append(dict(x=x, **{k: ordinate(points, z) for k, points in curves.items()}))
            pair = dict(ids=[ids[i], ids[j]], samples=samples)
            if source_t != temp:
                # Transfer the absolute molar departures, then reconstruct at the target pure controls.
                liquid = runpy.run_path("liquid_response.py")["LiquidResponse"]
                source = liquid(source_t, 101., cards(source_t, (i, j)), [pair])
                model = source.at_temperature(temp, cards(temp, (i, j)))
                for sample in samples:
                    x = sample["x"]
                    sample.update(model.estimate({ids[i]: x, ids[j]: 1-x}))
            pairs.append(pair)
        models.append(dict(temperature_K=temp, pressure_kPa=101., components=cards(temp, (1, 2, 3)), pairs=pairs))
        for (t, fractions), loc in sorted(targets.items()):
            if t == temp:
                assert set(loc) == set(fields)
                rows.append(dict(model=index, x=mole((1, 2, 3), fractions), loc=loc))
    assert models and rows
    return dict(doi=doi, source_sha256=digest, models=models, rows=rows)


def design(data):
    temps = [m["temperature_K"] for m in data["models"]]
    ref = min(range(len(temps)), key=lambda j: (abs(temps[j]-298.15), temps[j]))
    rows = data["rows"]
    eligible = [i for i, r in enumerate(rows) if r["model"] == ref]
    controls = []
    for compound in sorted(data["models"][ref]["components"]):
        def distance(i):
            return fsum((v-(.6 if k == compound else .2))**2 for k, v in rows[i]["x"].items())
        controls.append(min(eligible, key=distance))
    assert len(set(controls)) == 3
    return ref, controls


def observed(blocks, row):
    values = {}
    for k, (block, j) in row["loc"].items():
        b = blocks[block]
        assert len(b["Component"]) == 3
        obs, = b["NumValues"][j]["PropertyValue"]
        assert b["Property"][0]["nPropNumber"] == obs["nPropNumber"]
        values[k] = float(obs["nPropValue"])
    return values


def extract(doi, strip=False):
    data = extra(doi, strip) if doi in (MASS, WATER) else mask["extract"](doi, strip=True)
    ref, controls = design(data)
    source, stamp = mask["read"](doi)
    assert data["source_sha256"] == stamp
    blocks = {b["nPureOrMixtureDataNumber"]: b for b in source["PureOrMixtureData"]}
    assert len(blocks) == len(source["PureOrMixtureData"])
    rows = data["rows"]
    keep = {(b, j) for i in controls for b, j in rows[i]["loc"].values()}
    if strip:
        for b, block in blocks.items():
            if len(block["Component"]) == 3:
                for j, row in enumerate(block["NumValues"]):
                    if (b, j) not in keep:
                        del row["PropertyValue"]
    anchors = [dict(x=rows[i]["x"], observed=observed(blocks, rows[i])) for i in controls]
    targets = [row for i, row in enumerate(rows) if i not in controls]
    assert all((b, j) not in keep for row in targets for b, j in row["loc"].values())
    return dict(data, rows=targets, anchors=anchors, reference=ref)


if __name__ == "__main__":
    studies = [extract(d) for d in PAPERS]
    assert studies == [extract(d, True) for d in PAPERS]
    print([(d["doi"], len(d["rows"]), len(d["models"])) for d in studies])
    with Path("isolated/inputs.json").open("x") as fp:
        json.dump(studies, fp, sort_keys=True, allow_nan=False)
