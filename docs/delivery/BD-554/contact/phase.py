"""Prospective check of an observation made AFTER opening the diacid records.

Four additional papers, all assigned binary mole-fraction curves with complete
pure controls in the remaining screened files. Use normal melting or, if only
that is available, the pure triple point as an approximation, and measured heats.
Pre-reveal metadata exception: j.fluid.2010.09.015 specifies CRYSTAL mole
fractions. Keep its mechanical predictions and four-paper scores but also
report the liquid-only set. Crystal inputs cannot test a liquidus forecast.
Predict last solid by which side of the ideal eutectic the liquid occupies.
Compare with larger mole fraction, higher pure temperature and larger x*Tm.
Break control ties by lower ID. Model ties within 1e-9 of the switch count as misses.
Test every interior point with multiplicity. Require at least 90% correct overall
and 80% per paper, and strictly beat all three controls overall. Also report
performance where the model contradicts majority and where the assigned solid
is the minority. Secondary temperature screen per paper as before (75% within
3 K and beat linear MAE). Never reverse crystal labels based on apparent errors.
"""
from copy import deepcopy
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from contact import predict as p

ARTICLES = {
    "j.tca.2012.04.032": (37, "96eb1593be983abdfa07d12fe7a050b334353f7784f8dcfc680097d425fdb8c0"),
    "j.jct.2015.05.020": (14, "74727d5114a08391e8c4f3847c2fda3716841023b20f6965a5a27e2cec0a8258"),
    "j.tca.2012.02.020": (45, "0f7062df12f4dd2c9f4affd37060b0c6e90bca980fe16a33f7cebebcbf04819d"),
    "j.fluid.2010.09.015": (51, "c2aa1be085d2ae34ea3adf6b97f6cbb1d122a740c2ecabcd724a93f826605ca4"),
}


def records(m):
    return {k: json.loads(m.pinned(Path("quarantine", k+".json"), h))["PureOrMixtureData"]
            for k, (_, h) in ARTICLES.items()}


def fraction(g, row, m):
    # One study also varies pressure. The locked ambient-pressure model has no pressure correction.
    var, = [v for v in g["Variable"] if
            v["VariableID"]["VariableType"].get("eComponentComposition") == "Mole fraction"]
    assert var["VarPhaseID"]["eVarPhase"] in ("Liquid", "Crystal")
    x, = [v["nVarValue"] for v in row["VariableValue"] if v["nVarNumber"] == var["nVarNumber"]]
    return m.orient(g, var["VariableID"], x)


def project(groups, n, m):
    tm, heat, points = {}, {}, []
    for g in groups:
        ids = m.component_ids(g)
        field = m.property_name(g)
        if len(ids) == 1:
            row, = g["NumValues"]
            if field in ("Normal melting temperature, K", "Triple point temperature, K"):
                assert ids[0] not in tm
                tm[ids[0]] = m.value(row)
            elif field == "Molar enthalpy of transition or fusion, kJ/mol":
                heat[ids[0]] = 1000*m.value(row)
        elif field == m.SLE:
            i, j = ids
            points.extend((i, j, fraction(g, row, m)) for row in g["NumValues"])
    assert len(points) == n and set(tm) == set(heat) == {v for i, j, x in points for v in (i, j)}
    return dict(tm=tm, heat=heat, pairs=sorted({(i, j) for i, j, x in points}),
                design=sorted(set(pt for pt in points if 0 < pt[2] < 1)))


def masked():
    from contact import mask as m
    data = {}
    for key, groups in records(m).items():
        n = ARTICLES[key][0]
        basis = "Crystal" if key == "j.fluid.2010.09.015" else "Liquid"
        assert all(v["VarPhaseID"]["eVarPhase"] == basis for g in groups if m.property_name(g) == m.SLE
                   for v in g["Variable"] if "eComponentComposition" in v["VariableID"]["VariableType"])
        data[key] = project(groups, n, m)
        scrambled = deepcopy(groups[::-1])
        for g in scrambled:
            if len(g["Component"]) > 1:
                g["PhaseID"] = None
                g["Property"][0]["PropPhaseID"] = None
                g["NumValues"].reverse()
                for r in g["NumValues"]:
                    r["PropertyValue"] = None
        assert project(scrambled, n, m) == data[key]
    return data


def forecast(cards):
    result = {}
    for key, card in cards.items():
        switches = p.minima(card)
        points = []
        for i, j, x in card["design"]:
            data = p.setup(card, [i, j])
            t, u = data["tm_K"]
            boundary = switches[i, j]["ideal_K"]["x"][0]
            solid = None if abs(x-boundary) <= 1e-9 else (i if x > boundary else j)
            labels = dict(ideal=solid, majority=i if x >= .5 else j, hotter=i if t >= u else j,
                          weighted=i if x*t >= (1-x)*u else j)
            points.append((i, j, x, labels, p.fc.forecast(x=[x, 1-x], **data)))
        result[key] = points
    return result


if __name__ == "__main__":
    if not __debug__ or sys.argv[1:] not in (["project"], ["forecast"]):
        raise SystemExit("Run without -O and choose project or forecast.")
    obj = masked() if sys.argv[1] == "project" else forecast(json.loads(Path("identity.json").read_bytes()))
    print(json.dumps(obj, sort_keys=True, allow_nan=False))
