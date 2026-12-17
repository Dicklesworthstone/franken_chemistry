"""Exploration helper (not part of the scored pipeline): print rows of density/RI/SoS blocks."""
import json
import sys


def aslist(x):
    if x is None:
        return []
    return x if isinstance(x, list) else [x]


def find_key(o, key):
    out = []
    if isinstance(o, dict):
        for k, v in o.items():
            if k == key:
                out.append(v)
            out.extend(find_key(v, key))
    elif isinstance(o, list):
        for v in o:
            out.extend(find_key(v, key))
    return out


KEEP = ("Mass density", "Refractive index", "Speed of sound")
for path in sys.argv[1:]:
    d = json.load(open(path))
    print("=" * 80)
    print(path)
    for b in aslist(d.get("PureOrMixtureData")):
        names = find_key(b.get("Property"), "ePropName")
        if not any(n.startswith(KEEP) for n in names):
            continue
        comps = [c["RegNum"]["nOrgNum"] for c in aslist(b.get("Component"))]
        varmap = {}
        for v in aslist(b.get("Variable")):
            vt = v["VariableID"]["VariableType"]
            key = [k for k in vt if k != "tml_elements"][0]
            varmap[v["nVarNumber"]] = vt[key]
        cons = [(c["ConstraintID"]["ConstraintType"], c.get("nConstraintValue")) for c in aslist(b.get("Constraint"))]
        cons = [([v for k, v in ct.items() if k != "tml_elements"][0], val) for ct, val in cons]
        print("block", b["nPureOrMixtureDataNumber"], comps, names, cons)
        for nv in aslist(b.get("NumValues")):
            vv = {varmap[x["nVarNumber"]]: (x["nVarValue"], x.get("nVarDigits")) for x in aslist(nv.get("VariableValue"))}
            pv = [(x["nPropValue"], x.get("nPropDigits"), find_key(x, "nCombExpandUncertValue") + find_key(x, "nStdUncertValue")) for x in aslist(nv.get("PropertyValue"))]
            print("   ", vv, pv)
