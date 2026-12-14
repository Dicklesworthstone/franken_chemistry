"""Predict from masked records only. No fitting or property table read."""
from pathlib import Path
import json, math, itertools, runpy
L=runpy.run_path("liquidus.py")
M=runpy.run_path("melt_window.py")
R=M['R']
papers={p.stem:json.loads(p.read_text()) for p in sorted(Path('masked').glob("*.json"))}
pure=papers['pressure']['compounds']
reference={c['key']:c for c in pure.values()}
def param(c,what,pressure):
    data=[v['v'] for v in c['pure'] if v['what']==what and (what!='Tm' or v['method'].startswith('DTA'))
          and (what!='TP' or pressure==v['pressure'])]
    if not data:
        assert c['key'] in reference and c is not reference[c['key']]
        return param(reference[c['key']],what,pressure)
    value,=data
    return value
def cards(paper,ids,p):
    cs=[papers[paper]['compounds'][str(i)] for i in ids]
    return ([param(c,'TP' if paper=='pressure' else 'Tm',p) for c in cs],[1000*param(c,'fusion',100) for c in cs])
def invariant(tm,h):
    def sat(t):return [math.exp(q/R*(1/m-1/t)) for m,q in zip(tm,h,strict=True)]
    lo,hi=100.,min(tm)
    assert sum(sat(lo))<1<sum(sat(hi))
    for _ in range(64):
        mid=(lo+hi)/2
        if sum(sat(mid))>1:hi=mid
        else:lo=mid
    x=sat(hi)
    assert abs(sum(x)-1)<1e-10
    return hi,x
def point(tm,h,x):
    data=L['forecast'](x,tm,h,[100,600])
    roots=[1/(1/m-R*math.log(y)/q) for m,q,y in zip(tm,h,x,strict=True)]
    assert abs(data['ideal_K']-max(roots))<1e-9
    first_order=max(m+R*m*m*math.log(y)/q for m,q,y in zip(tm,h,x,strict=True))
    return data['ideal_K'],data['linear_K'],first_order,roots.index(max(roots))
def predict():
    for name,d in papers.items():
        for row in d['rows']:
            x,ids,p=row['x'],row['ids'],row['p']
            tm,h=cards(name,ids,p)
            info=dict(study=name,set=row['group'],row=row['i'],ids=ids,method=row['method'],components=len(ids))
            if x is None:
                t,xe=invariant(tm,h)
                assert abs(point(tm,h,xe)[0]-t)<1e-8
                yield dict(info,endpoint='eutectic',ideal=t,linear=min(tm),estimated_x=xe)
            elif min(x)>0:
                t,b,l,branch=point(tm,h,x)
                out=dict(info,endpoint='liquidus',ideal=t,linear=b,log_linear=l,first_crystal=ids[branch])
                if name=='pressure':
                    out.update(ambient=point(*cards(name,ids,100),x)[0])
                yield out
            else:assert max(x)==1
BATH=293.15
P=[100,40000,80000]
MW={1:14*12.011+28*1.008+2*15.999,2:16*12.011+32*1.008+2*15.999,3:18*12.011+36*1.008+2*15.999}
def material(ids,x):
    grams=[MW[i]*y for i,y in zip(ids,x,strict=True)]
    wt=[g/sum(grams) for g in grams]
    curve=[]
    for p in P:
        tm,h=cards('pressure',ids,p)
        curve.append(point(tm,h,x)[0])
    return dict(ids=list(ids),x=list(x),mass_fraction=wt,t=curve)
def fractions(m,bath=BATH):
    ids=m['ids']
    def solid(p):
        tm,h=cards('pressure',ids,p)
        solids=[M['Solid'](MW[i],t,q) for i,t,q in zip(ids,tm,h,strict=True)]
        liquid=M['equilibrium'](solids,m['mass_fraction'],bath)[1]
        assert -1e-10<=liquid<=1+1e-10
        return min(1.,max(0.,1-liquid))
    return [solid(p) for p in P]
def gaps(a,b):
    return [(t-BATH)*sign for item,desired in [(a,[-1,1,1]),(b,[-1,-1,1])] for t,sign in zip(item['t'],desired,strict=True)]
def select(pairs):
    options=0
    best=None
    for a,b in pairs:
        options+=1
        g=gaps(a,b)
        score=(min(g),sum(g))
        if best is None or score>best[0]:best=score,a,b,g
    s,a,b,g=best
    return dict(count=options,min_margin_K=s[0],margins_K=g,cells=[dict(r,solid_mass_fraction=fractions(r)) for r in (a,b)])
def design():
    measured=sorted({(tuple(row['ids']),tuple(row['x'])) for row in papers['pressure']['rows'] if min(row['x'])>0})
    assert len(measured)==23
    old=[material(*r) for r in measured]
    fresh=[material(pair,[i/100,(100-i)/100]) for pair in sorted(set(p for p,x in measured)) for i in range(1,100)
           if all(p!=pair or abs(x[0]-i/100)>1e-8 for p,x in measured)]
    singles=[material([k],[1]) for k in [1,2,3]]
    def matched(pool):
        return ((a,b) for a,b in itertools.permutations(pool,2) if a['ids']==b['ids'])
    return dict(measured=select(matched(old)),off_grid=select(matched(fresh)),
                pure=select(itertools.permutations(singles,2)),repeated=select(zip(old,old)),
                unrestricted=select(itertools.permutations(old,2)))
def main():
    out=dict(colour='Estimated',admitted=False,grants=[],estimates=list(predict()),design=design())
    print(json.dumps(out,indent=1,sort_keys=True,allow_nan=False))
if __name__=="__main__":main()
