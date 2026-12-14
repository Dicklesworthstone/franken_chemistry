"""Prepare masked input. Never print or export mixture property values from this program."""
import hashlib
import json
import re
from decimal import Decimal
from pathlib import Path

PAPERS = ["10.1021/"+v for v in ("je060052p","je900481e","je0502142","je030218b","je0500330")]
PAPERS.append("10.1016/j.jct.2018.08.029")
PROPS = {"Mass density, kg/m3":"rho","Speed of sound, m/s":"c","Refractive index (Na D-line)":"n"}
MASSES = {"C":12.011,"O":15.999,"H":1.008}

def mass(formula):
    terms = re.findall(r"([A-Z][a-z]?)([0-9]*)",formula)
    assert "".join(a+b for a,b in terms)==formula
    return round(sum(MASSES[a]*int(b or "1") for a,b in terms),6)

def source(doi):
    raw = (Path("quarantine")/(doi.split("/")[-1]+".json")).read_bytes()
    d = json.loads(raw,parse_float=Decimal)
    assert d["Citation"]["sDOI"].lower()==doi.lower()
    return d,hashlib.sha256(raw).hexdigest()

def conditions(r,z):
    items = [(c["ConstraintID"]["ConstraintType"],c["nConstraintValue"],c["ConstraintID"]) for c in r.get("Constraint",[])]
    lookup = {v["nVarNumber"]:v["VariableID"] for v in r.get("Variable",[])}
    for v in z.get("VariableValue",[]):
        id = lookup[v["nVarNumber"]]
        items.append((id["VariableType"],v["nVarValue"],id))
    fields = {}
    for kind,v,id in items:
        key, = [v for k,v in kind.items() if k.startswith("e")]
        assert key not in fields and key in ("Temperature, K","Pressure, kPa","Mole fraction","Frequency, MHz")
        fields[key] = v
        if key=="Mole fraction":
            fields["id"] = id["RegNum"]["nOrgNum"]
    return fields

def mask(doi):
    d,stamp=source(doi)
    compounds = {c["RegNum"]["nOrgNum"]:dict(name=c["sCommonName"][0],molar_mass=mass(c["sFormulaMolec"]),
                 identity=c["sStandardInChIKey"]) for c in d["Compound"]}
    pure,series,meta={},{},{}
    for r in d["PureOrMixtureData"]:
        prop,=r["Property"]
        group=prop["Property-MethodID"]["PropertyGroup"]
        spec,=[v for v in group.values() if isinstance(v,dict)]
        name=spec["ePropName"]
        if name not in PROPS:continue
        k=PROPS[name]
        phases=[v["ePhase"] for v in r["PhaseID"]]
        assert phases==["Liquid"] or (len(r["Component"])==1 and k=="c" and phases==["Liquid","Air at 1 atmosphere"])
        block=r["nPureOrMixtureDataNumber"]
        ids=tuple(sorted(z["RegNum"]["nOrgNum"] for z in r["Component"]))
        assert len(ids) in (1,2) and len(set(ids))==len(ids)
        meta[block] = [k,spec.get('sMethodName',spec.get('eMethodName'))]
        for i,z in enumerate(r["NumValues"]):
            f=conditions(r,z)
            t=float(f["Temperature, K"])
            p=f.get("Pressure, kPa")
            p=None if p is None else float(p)
            hz=f.get("Frequency, MHz")
            if len(ids)==1:
                assert 'Mole fraction' not in f
                v,=z["PropertyValue"]
                y=float(v["nPropValue"])
                key=(ids[0],t,k)
                assert key not in pure and y>0
                pure[key]=(y,p,hz)
            else:
                assert f['id'] in ids
                x=Decimal(f["Mole fraction"])
                if ids[0]!=f['id']:x=1-x
                assert 0<=x<=1
                if x in (0,1):continue
                key=(ids,t,p,x)
                row=series.setdefault(key,{})
                assert k not in row
                row[k]=[block,i,hz]
    rows=[]
    for (ids,t,p,x),order in sorted(series.items()):
        assert set(order)=={'c','rho','n'} and 99<=p<=102
        material=[]
        for a in ids:
            card=compounds[a].copy()
            for k in order:
                v,pp,hz=pure[a,t,k]
                assert (pp is None or 99<=pp<=102) and hz==order[k][2]
                card[k]=v
            material.append(card)
        rows.append(dict(pair=list(ids),T=t,p=p,x=float(x),cards=material,locators=order))
    return dict(doi=doi,sha256=stamp,blocks=meta,rows=rows)

if __name__=="__main__":
    docs=[]
    for doi in PAPERS:
        z=mask(doi)
        print(doi,len(z['rows']),sorted({row['T'] for row in z['rows']}),sorted({row['p'] for row in z['rows']}),flush=True)
        docs.append(z)
    with Path('isolated/inputs/pure.json').open('x') as fp:json.dump(docs,fp,allow_nan=False,sort_keys=True)
