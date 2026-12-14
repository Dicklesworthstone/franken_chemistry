"""Post-reveal checks. Run from the experiment root, outside isolated/."""
from pathlib import Path
from statistics import fmean
import json, math, itertools, os, runpy
from collections import Counter,defaultdict
read=lambda p:json.loads(Path(p).read_bytes())
data=read('quarantine/scored.json')
est=read('isolated/forecasts.json')
source=runpy.run_path('mask.py')
points={(r['study'],r['set'],r['row']):r for r in data}
assert len(points)==len(est['estimates'])==len(data)
counts=Counter()
for study,doi in source['PAPERS'].items():
    for group in read('quarantine/'+doi+'.json')['PureOrMixtureData']:
        ids=[v['RegNum']['nOrgNum'] for v in group['Component']]
        if len(ids)==1:continue
        prop=group['Property'][0]['Property-MethodID']['PropertyGroup']['PhaseTransition']['ePropName']
        for i,row in enumerate(group['NumValues']):
            if prop.startswith('Triple point'):
                counts['triple']+=1
                continue
            idx=group['nPureOrMixtureDataNumber']
            vars={v['nVarNumber']:v['VariableID'] for v in group.get('Variable',[])}
            comp={}
            for v in row.get('VariableValue',[]):
                var=vars[v['nVarNumber']]
                if 'eComponentComposition' in var['VariableType']:
                    comp[var['RegNum']['nOrgNum']]=v['nVarValue']
            if comp:
                missing,=set(ids)-set(comp)
                comp[missing]=1-math.fsum(comp.values())
                if min(comp.values())<=1e-12:
                    assert max(comp.values())==1
                    counts['pure']+=1
                    continue
            r=points.pop((study,idx,i))
            assert r['ids']==ids and row['PropertyValue'][0]['nPropValue']==r['obs']
            if comp:assert all(abs(comp[n]-x)<1e-10 for n,x in zip(ids,r['x'],strict=True))
            else:assert r['x'] is None
            counts[r['endpoint']]+=1
assert not points and counts==dict(liquidus=555,eutectic=20,pure=63,triple=1)
def metrics(rows):
    return {**{k:fmean(abs(r[k]-r['obs']) for r in rows) for k in ['linear','ideal','log_linear'] if k in rows[0]},
            'n':len(rows),'within_3':sum(abs(r['ideal']-r['obs'])<=3 for r in rows)}
out={'coverage':dict(counts),'aggregate':{k:metrics([r for r in data if r['endpoint']==k]) for k in ['liquidus','eutectic']}}
os.chdir('isolated')
m=runpy.run_path('predict.py')
P=m['P']
curves=defaultdict(dict)
for r in data:
    if r['study']=='pressure':
        assert r['u']==0.4
        curves[tuple(r['ids']),r['x'][0]][r['p']]=r
pairs=[(a,b) for a,b in itertools.permutations(sorted(curves),2) if a[0]==b[0]]
target=(-1,1,1,-1,-1,1)
def margin(pair,k):
    return [s*(r[k]-293.15) for r,s in zip([curves[key][p] for key in pair for p in P],target,strict=True)]
def rank(pair,k):
    vals=margin(pair,k)
    return (min(vals),sum(vals))
def stats(pair):
    obs=margin(pair,'obs')
    return dict(pair=pair,min_measured_K=min(obs),rank=1+sum(rank(b,'obs')[0]>min(obs) for b in pairs),
                correct=sum(x>0 for x in obs))
out['selectors']={}
for k in ['ideal','log_linear','linear','ambient','obs']:
    sel=max(pairs,key=lambda pair:rank(pair,k))
    out['selectors'][k]=dict(**stats(sel),own_min_K=rank(sel,k)[0])
assert len(pairs)==154
best=tuple((tuple(c['ids']),c['x'][0]) for c in est['design']['measured']['cells'])
assert best==out['selectors']['ideal']['pair']==out['selectors']['obs']['pair']
out['runner']=stats(sorted(pairs,key=lambda z:rank(z,'obs'),reverse=True)[1])
out['unique_best']=sum(rank(pair,'obs')[0]==rank(best,'obs')[0] for pair in pairs)==1
out['success']=sum(min(margin(pair,'obs'))>1.0 for pair in pairs)
out['success_after_0.4K']=sum(min(margin(pair,'obs'))>1.4 for pair in pairs)
out['decision_uncertainty_K']=min(margin(best,'obs'))-.4
out['shift_controls']={}
for k in ['ideal','linear','log_linear']:
    delta=[abs((r[k]-rs[100][k])-(r['obs']-rs[100]['obs'])) for rs in curves.values() for p,r in rs.items() if p!=100]
    out['shift_controls'][k]=fmean(delta)
out['extra_pressures']={p:[dict(pred=r['ideal']-293.15,obs=r['obs']-293.15) for key in best for r in [curves[key][p]]] for p in [20000,60000]}
proposal=est['design']['off_grid']
a,b=proposal['cells']
wa,wb=(r['mass_fraction'][0] for r in (a,b))
feed=(1-wb)/(1-wa)
assert abs(wa*feed+1-feed-wb)<1e-10
def mole(w):
    n=w/m['MW'][2]
    return n/(n+(1-w)/m['MW'][3])
assert all(abs(mole(r['mass_fraction'][0])-r['x'][0])<1e-10 for r in (a,b))
def curve(x):
    return m['material']([2,3],[x,1-x])
def corner(dev):
    # grams of two inputs weighed separately for each 100 g nominal mix
    for delta in itertools.product((-dev,dev),repeat=4):
        u,v,g,h=[x*100+d for x,d in zip([wa,1-wa,feed,1-feed],delta,strict=True)]
        stock=u/(u+v)
        enrich=(g*stock+h)/(g+h)
        yield min(m['gaps'](curve(mole(stock)),curve(mole(enrich))))
def interpolate(x,p):
    xs=sorted(key[1] for key in curves if key[0]==(2,3))
    lo=max(z for z in xs if z<x)
    hi=min(z for z in xs if z>x)
    f=(x-lo)/(hi-lo)
    return (1-f)*curves[(2,3),lo][p]['obs']+f*curves[(2,3),hi][p]['obs']
interp=[s*(v-293.15) for v,s in zip([interpolate(r['x'][0],p) for r in (a,b) for p in P],target,strict=True)]
out['prospective']={'feed_mass_pct':100*feed,'neat_mass_pct':100*(1-feed),'corner_K_at_0.1g_and_1K':min(corner(.1))-1,
                    'corner_K_at_1molpct_and_1K':min(min(m['gaps'](curve(.48+i/1000),curve(.73+j/1000))) for i in range(-10,11) for j in range(-10,11))-1,
                    'interpolated_margins_K':interp,'interpolated_min_K':min(interp)}
os.chdir('..')
print(json.dumps(out,indent=1,sort_keys=True,allow_nan=False))
