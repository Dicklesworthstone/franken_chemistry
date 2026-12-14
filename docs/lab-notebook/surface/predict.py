"""This entry point can be run in a directory containing no experimental mixture labels."""
from pathlib import Path
import json,runpy,itertools
import numpy as np
load=lambda k: json.loads((Path('inputs')/(k+'.json')).read_bytes())
surface=runpy.run_path('src/surface.py')['surface']
names=['ideal','unifac','mole','volume','fourth']
mw=load('masses')
params=load('groups')

def point(r):
    x=np.asarray(r['x'])
    keys=r['names']
    m=np.array([mw[k] for k in keys])
    rho=np.array([p['rho_kg_m3'] for p in r['pure']])
    sig=np.array([p['sigma_N_m'] for p in r['pure']])
    v=x*m/rho
    v=v/sum(v)
    model=dict(params,counts=[params['counts'][k] for k in keys])
    result=surface(x,r['T'],m,rho,sig,model)
    return dict(id=r['id'],group='/'.join(keys),T=r['T'],x=r['x'],w=(x*m/(x@m)).tolist(),
                raw=result,ideal=1000*result['ideal_N_m'],unifac=1000*result['unifac_N_m'],
                mole=float(1000*(x@sig)),volume=float(1000*(v@sig)),fourth=float(1000*(v@sig**.25)**4))

def segments(rows):
    points=[z for z in rows if z['group']=='IPA/PG/water']
    m=np.array([z['x'] for z in points])
    assert len(m)==55 and len(set(tuple(s) for s in m))==55
    for i,j in itertools.combinations(range(len(m)),2):
        span=abs(points[i]['w'][1]-points[j]['w'][1])
        if span<.30:continue
        d=m[j]-m[i]
        f=(m-m[i])@d/(d@d)
        distances=np.linalg.norm(m-m[i]-f[:,None]*d,axis=1)
        inside=sorted([k for k in range(len(m)) if k not in (i,j) and 0<f[k]<1 and distances[k]<=.00045],key=f.__getitem__)
        if len(inside)>=2:
            yield dict(ids=[points[k]['id'] for k in [i,*inside,j]],span=span,
                       max_distance=float(max(distances[inside])))

def rank(s,values):
    q=np.array([values[k] for k in s['ids']])
    return (float(max(abs(q-30))),float(np.ptp(q)),-s['span'],-len(q),s['ids'][0],s['ids'][-1])

def main():
    rows=load('cases')
    surface_rows=[point(r) for r in rows if r['field']=='sigma_N_m']
    density=[]
    for r in rows:
        if r['field']!='rho_kg_m3':continue
        x=np.array(r['x'])
        m=np.array([mw[k] for k in r['names']])
        rho=np.array([p['rho_kg_m3'] for p in r['pure']])
        density.append(dict(id=r['id'],group='/'.join(r['names']),additive=float((x@m)/(x@(m/rho))),linear=float(x@rho)))
    assert len(density)==len(surface_rows)==225
    choices=list(segments(surface_rows))
    assert choices
    print('Eligible routes',len(choices))
    winners={}
    for model in names:
        vals={s['id']:s[model] for s in surface_rows}
        seg=min(choices,key=lambda c:rank(c,vals))
        winners[model]=seg
        print(model,seg['ids'],round(seg['span'],4),[round(vals[i],3) for i in seg['ids']])
    with open('forecast.json','x') as f:
        json.dump(dict(colour='Estimated',admitted=False,grants=[],surface=surface_rows,density=density,segments=choices,selected=winners),
                  f,sort_keys=True,allow_nan=False)
if __name__=='__main__':main()
