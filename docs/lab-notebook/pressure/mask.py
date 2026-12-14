"""Allow only liquid composition, pressure, identities and pure properties through."""
from pathlib import Path
from fractions import Fraction
import json,hashlib
PAPERS={"sugar":"j.tca.2015.12.010","pressure":"j.fluid.2014.09.007","ternary":"j.fluid.2013.10.024","decane":"j.fluid.2016.01.044","cyclic":"j.fluid.2015.09.038","acid":"j.jct.2016.05.008"}
def save(name,data):
    with Path(name).open('x') as f: json.dump(data,f,sort_keys=True,indent=1,allow_nan=False)
def load(name):
    raw=Path('quarantine',PAPERS[name]+'.json').read_bytes()
    d=json.loads(raw)
    assert d['Citation']['sDOI']=='10.1016/'+PAPERS[name]
    return d,hashlib.sha256(raw).hexdigest()
def cond(v):
    return v['VariableID']['VariableType']
def phase(r):
    assert len(r['Property'])==1
    return r['Property'][0]['Property-MethodID']['PropertyGroup']['PhaseTransition']
def main():
    path=Path('quarantine/masked')
    path.mkdir()
    for study,doi in PAPERS.items():
        doc,stamp=load(study)
        compounds={c['RegNum']['nOrgNum']:dict(chemical=c['sCommonName'][0],key=c['sStandardInChIKey'],formula=c['sFormulaMolec'],pure=[]) for c in doc['Compound']}
        rows=[]
        out=dict(study=study,doi='10.1016/'+doi,sha256=stamp,compounds=compounds,rows=rows)
        for r in doc['PureOrMixtureData']:
            ids=[c['RegNum']['nOrgNum'] for c in r['Component']]
            prop=phase(r)
            name,method=prop['ePropName'],prop['sMethodName']
            group=r['nPureOrMixtureDataNumber']
            if len(ids)==1:
                for row in r['NumValues']:
                    val,=row['PropertyValue']
                    if name.startswith('Normal melting temperature'): k='Tm'
                    elif name.startswith('Molar enthalpy of transition or fusion'): k='fusion'
                    elif name.startswith('Solid-liquid equilibrium temperature'):
                        assert study=='pressure'
                        k='TP'
                    else: raise ValueError(name)
                    p=row['VariableValue'][0]['nVarValue'] if k=='TP' else 100
                    compounds[ids[0]]['pure'].append(dict(what=k,method=method,pressure=p,v=val['nPropValue']))
                continue
            if name=='Triple point temperature, K':
                assert study=='ternary' and group==5
                continue
            assert name in ('Eutectic temperature, K','Solid-liquid equilibrium temperature, K')
            eut=name.startswith('Eutectic')
            variables={v['nVarNumber']:v for v in r.get('Variable',[])}
            pressures=[v['nConstraintValue'] for v in r.get('Constraint',[]) if 'ePressure' in v['ConstraintID']['ConstraintType']]
            for index,row in enumerate(r['NumValues']):
                x={}
                ps=pressures.copy()
                for pair in row.get('VariableValue',[]):
                    v=variables[pair['nVarNumber']]
                    if cond(v).get('ePressure')=='Pressure, kPa':ps.append(pair['nVarValue'])
                    else:
                        assert cond(v)['eComponentComposition']=='Mole fraction'
                        assert v['VarPhaseID']['eVarPhase']=='Liquid'
                        slot=v['VariableID']['RegNum']['nOrgNum']
                        assert slot in ids and slot not in x
                        x[slot]=Fraction(str(pair['nVarValue']))
                if eut:
                    assert not x
                    z=None
                    assert not ps
                    p=100
                else:
                    k,=set(ids)-x.keys()
                    x[k]=1-sum(x.values())
                    assert min(x.values())>=0
                    z=[float(x[k]) for k in ids]
                    p,=ps
                # Never pass experimental branch, number of transitions, or observed temperatures to forecast.
                rows.append(dict(group=group,i=index,ids=ids,x=z,p=p,method=method))
        print(study,len(rows),'eutectic',sum(z['x'] is None for z in rows),'pure endpoints',sum(z['x'] is not None and max(z['x'])==1 for z in rows))
        save(path/(study+'.json'),out)
if __name__=='__main__':main()
