"""Join experimental values only after the forecast file is frozen."""
from pathlib import Path
from statistics import fmean
from collections import defaultdict, Counter
import hashlib, json, math, itertools, runpy
mask=runpy.run_path('mask.py')
f=Path('isolated/forecasts.json')
assert hashlib.sha256(f.read_bytes()).hexdigest()=='b3d24134478c05f28187f7002f22865edc9a89ad63e133e4cfba5ee06b199463'
pred=json.loads(f.read_bytes())
truth={}
for name in mask['PAPERS']:
    doc,sha=mask['load'](name)
    masked=json.loads(Path('isolated/masked',name+'.json').read_bytes())
    assert masked['sha256']==sha
    sets={s['nPureOrMixtureDataNumber']:s for s in doc['PureOrMixtureData']}
    for row in masked['rows']:
        if row['x'] and min(row['x'])==0:continue
        k=(name,row['group'],row['i'])
        s=sets[k[1]]
        assert k not in truth and [c['RegNum']['nOrgNum'] for c in s['Component']]==row['ids']
        v,=s['NumValues'][k[2]]['PropertyValue']
        assert v['nPropNumber']==1 and math.isfinite(v['nPropValue'])
        phase=mask['phase'](s)
        assert phase['ePropName']==('Eutectic temperature, K' if row['x'] is None else 'Solid-liquid equilibrium temperature, K')
        labels=[c.get('RegNum',{}).get('nOrgNum') for c in s['PhaseID'] if 'crystal' in c['ePhase'].lower()]
        label=labels[0] if len(labels)==1 and labels[0] in row['ids'] else None
        truth[k]=dict(row,obs=v['nPropValue'],u=v.get('CombinedUncertainty',{}).get('nCombExpandUncertValue'),label=label)
allrows=[]
for r in pred['estimates']:
    vals=truth.pop((r['study'],r['set'],r['row']))
    assert vals['ids']==r['ids'] and vals['method']==r['method']
    allrows.append(dict(r,**vals))
assert not truth and len(allrows)==575
def mae(rows,key='ideal'):
    return fmean(abs(r[key]-r['obs']) for r in rows)
def metrics(rows):
    e=[r['ideal']-r['obs'] for r in rows]
    ids=set(tuple(sorted(r['ids'])) for r in rows)
    def macro(key):
        return fmean(mae([r for r in rows if tuple(sorted(r['ids']))==group],key) for group in sorted(ids))
    out=dict(rows=len(rows),systems=len(ids),mae=mae(rows),bias=fmean(e),max=max(map(abs,e)),within=sum(abs(v)<=3 for v in e),
             linear=mae(rows,'linear'),macro=macro('ideal'),macro_linear=macro('linear'),passed=mae(rows)<=min(3,.75*mae(rows,'linear')))
    if 'log_linear' in rows[0]:
        labels=[r for r in rows if r['label'] is not None]
        out.update(log_linear=mae(rows,'log_linear'),crystal_n=len(labels),crystal_hit=sum(r['first_crystal']==r['label'] for r in labels))
    return out
out={}
for name in mask['PAPERS']:
    for endpoint in ('liquidus','eutectic'):
        rows=[r for r in allrows if r['study']==name and r['endpoint']==endpoint]
        if not rows:continue
        out[name+'_'+endpoint]=metrics(rows)
def liquid(name):
    return [r for r in allrows if r['study']==name and r['endpoint']=='liquidus']
out['true_ternary']=metrics([r for r in liquid('ternary') if r['components']==3])
for name in ('sugar','pressure','decane','cyclic','acid','ternary'):
    for ids in sorted(set(tuple(r['ids']) for r in liquid(name))):
        out[name+'_'+'-'.join(map(str,ids))]=metrics([r for r in liquid(name) if tuple(r['ids'])==ids])
for label in ['Infrared','DTA']:
    out['sugar_'+label]=metrics([r for r in liquid('sugar') if label in r['method']])
curves=defaultdict(dict)
for row in liquid('pressure'):
    k=(tuple(row['ids']),tuple(row['x']))
    assert row['p'] not in curves[k]
    curves[k][row['p']]=row
assert len(curves)==23 and all(sorted(rows)==[100,20000,40000,60000,80000] for rows in curves.values())
shifts=[]
for group in curves.values():
    for p,row in group.items():
        if p==100:continue
        base=group[100]
        shifts.append(dict(ideal=row['ideal']-base['ideal'],obs=row['obs']-base['obs'],zero=0.))
out['pressure_change']=dict(n=len(shifts),shift_mae=mae(shifts),zero_shift_mae=mae(shifts,'zero'),
    ambient_model_mae=mae(liquid('pressure'),'ambient'),correct_sign=sum(r['obs']*r['ideal']>0 for r in shifts))
def actual(cell):
    group=curves[(tuple(cell['ids']),tuple(cell['x']))]
    return [group[p] for p in [100,40000,80000]]
def margins(a,b):
    return [(r['obs']-293.15)*s for c,signs in [(a,(-1,1,1)),(b,(-1,-1,1))] for r,s in zip(c,signs,strict=True)]
d=pred['design']['measured']
a,b=map(actual,d['cells'])
g=margins(a,b)
assert all(abs((r['ideal']-293.15)*s-ref)<1e-9 for r,s,ref in zip(a+b,[-1,1,1,-1,-1,1],d['margins_K'],strict=True))
def choices():
    for key,other in itertools.permutations(sorted(curves),2):
        if key[0]!=other[0]:continue
        a,b=([curves[k][p] for p in [100,40000,80000]] for k in (key,other))
        yield min(margins(a,b)),key,other
pairs=sorted(choices(),reverse=True)
assert len(pairs)==d['count']
out['decision']=dict(n=len(pairs),hits=sum(v>0 for v in g),worst=min(g),signs_and_margin=min(g)>1 and min(g)>pred['design']['pure']['min_margin_K'],
    robust_worst=min(v-r['u'] for v,r in zip(g,a+b,strict=True)),
    regret=pairs[0][0]-min(g),rank=1+sum(p[0]>min(g) for p in pairs),successful_pairs=sum(p[0]>1 for p in pairs))
print(json.dumps(out,indent=1,sort_keys=True,allow_nan=False))
if __name__=='__main__':
    mask['save']('quarantine/scored.json',allrows)
    mask['save']('quarantine/pairs.json',pairs)
