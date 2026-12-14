"""Mask all three-component property blocks, including their repeated edge data."""
from decimal import Decimal as D
from pathlib import Path
import json
import runpy

if not __debug__:
    raise RuntimeError("Run with assertions enabled")
m = runpy.run_path("split.py")
DOI = "10.1016/j.tca.2005.04.030"


def prepare():
    d, digest = m["source"](DOI)
    formula = {c["RegNum"]["nOrgNum"]: c["sFormulaMolec"] for c in d["Compound"]}
    assert formula == {1: "H2O", 2: "CH4O", 3: "C2H6O", 4: "C8H18O"}
    pure = {i: {"molar_mass": m["mass"](s)} for i, s in formula.items()}
    stocks, targets = {}, {}
    for r in d["PureOrMixtureData"]:
        prop, = r["Property"]
        spec, = [v for v in prop["Property-MethodID"]["PropertyGroup"].values() if isinstance(v, dict)]
        k = m["PROPS"][spec["ePropName"]]
        ids = sorted(a["RegNum"]["nOrgNum"] for a in r["Component"])
        assert [v["ePhase"] for v in r["PhaseID"]] == ["Liquid"]
        for j, row in enumerate(r["NumValues"]):
            if len(ids) == 3:
                assert ids in ([1, 2, 4], [1, 3, 4])
                cond = {next(v for a, v in c["ConstraintID"]["ConstraintType"].items() if a.startswith("e")):
                        c["nConstraintValue"] for c in r["Constraint"]}
                assert cond == {"Temperature, K": 298, "Pressure, kPa": 101}
                var = {v["nVarNumber"]: v["VariableID"] for v in r["Variable"]}
                assert all("Mole fraction" in v["VariableType"].values() for v in var.values())
                x = {var[v["nVarNumber"]]["RegNum"]["nOrgNum"]: D(v["nVarValue"]) for v in row["VariableValue"]}
                a = ids[1]
                assert set(x) == {4, a} and min(x.values()) > 0
                water = 1-x[a]-x[4]
                assert water >= 0
                if not water:
                    continue
                loc = targets.setdefault((a, water, x[a], x[4]), {})
                assert k not in loc
                loc[k] = [r["nPureOrMixtureDataNumber"], j]
                continue
            v, = row["PropertyValue"]
            f = m["conditions"](r, row)
            if len(ids) == 1:
                assert f["Temperature, K"] in (D("298.1"), D("298.15")) and f["Pressure, kPa"] == D("101.325")
                dest = pure[ids[0]]
            else:
                assert ids in ([2, 4], [3, 4]) and f["id"] == 4
                assert f["Temperature, K"] == 298 and f["Pressure, kPa"] == 101
                dest = stocks.setdefault((ids[0], D(f["Mole fraction"])), {})
            assert k not in dest
            dest[k] = float(v["nPropValue"])
    rows = []
    for (a, water, alcohol, ether), loc in sorted(targets.items()):
        frac = ether/(alcohol+ether)
        feed = min((x for i, x in stocks if i == a), key=lambda x: abs(x-frac))
        assert abs(feed-frac) <= D("0.0001") and set(loc) == {"n", "rho", "c"}
        feed_card = dict(stocks[a, feed], molar_mass=float(frac)*pure[4]["molar_mass"] +
                         float(1-frac)*pure[a]["molar_mass"])
        rows.append(dict(alcohol=a, x=list(map(float, (water, alcohol, ether))), cards=[pure[1], pure[a], pure[4]],
                         feed=feed_card, feed_dx=float(abs(feed-frac)), locators=loc))
    assert len(rows) == 66 and len(stocks) == 57
    return dict(doi=DOI, sha256=digest, rows=rows)


if __name__ == "__main__":
    doc = prepare()
    print(len(doc["rows"]), max(r["feed_dx"] for r in doc["rows"]))
    with Path("isolated/inputs/ternary.json").open("x") as fp:
        json.dump(doc, fp, allow_nan=False, sort_keys=True)
