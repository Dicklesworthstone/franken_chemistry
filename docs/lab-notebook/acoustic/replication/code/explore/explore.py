"""Exploration helper (not part of the scored pipeline): summarise ThermoML blocks."""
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


for path in sys.argv[1:]:
    d = json.load(open(path))
    print("=" * 80)
    print(path, d["Citation"].get("sTitle"))
    for c in aslist(d.get("Compound")):
        print("  compound", c["RegNum"].get("nOrgNum"), c.get("sFormulaMolec"), c.get("sCommonName"), c.get("sStandardInChIKey"))
    for b in aslist(d.get("PureOrMixtureData")):
        comps = [c["RegNum"]["nOrgNum"] for c in aslist(b.get("Component"))]
        props = []
        for p in aslist(b.get("Property")):
            names = find_key(p, "ePropName")
            meth = find_key(p, "sMethodName") + find_key(p, "eMethodName")
            props.append((p.get("nPropNumber"), names, meth, p.get("ePresentation")))
        vars_ = []
        for v in aslist(b.get("Variable")):
            vt = v["VariableID"]["VariableType"]
            vars_.append((v.get("nVarNumber"), {k: val for k, val in vt.items() if k != "tml_elements"}, v["VariableID"].get("RegNum")))
        cons = []
        for c in aslist(b.get("Constraint")):
            ct = c["ConstraintID"]["ConstraintType"]
            cons.append(({k: val for k, val in ct.items() if k != "tml_elements"}, c.get("nConstraintValue"), c["ConstraintID"].get("RegNum")))
        nv = aslist(b.get("NumValues"))
        print("  block", b.get("nPureOrMixtureDataNumber"), "comps", comps, "n", len(nv))
        for p in props:
            print("     prop", p)
        for v in vars_:
            print("     var", v)
        for c in cons:
            print("     con", c)
