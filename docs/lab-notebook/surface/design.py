"""After-reveal design. Never include this in a score on the original experiment."""
import json,runpy,itertools
from pathlib import Path
import numpy as np
from scipy.interpolate import LinearNDInterpolator, PchipInterpolator
from scipy.spatial import Delaunay
from scipy.optimize import brentq
from math import exp
read=lambda k:json.loads(Path(k).read_bytes())
points=[r for r in read('forecast.json')['surface'] if r['group']=='IPA/PG/water']
raw=[r for r in read('inputs/cases.json') if '/'.join(r['names'])==points[0]['group'] and r['field']=='rho_kg_m3']
assert len(points)==55 and len(raw)==55 and all(a['x']==b['x'] and a['T']==b['T']==298.15 for a,b in zip(points,raw))
T=298.15
obs=read('quarantine/observations.json')
labels=np.asarray([[obs[r['id']],obs[d['id']]] for r,d in zip(points,raw)])
xy=np.array([r['x'][:2] for r in points])
tri=Delaunay(xy)
mesh=LinearNDInterpolator(tri,labels)
m=np.array([read('inputs/masses.json')[k] for k in raw[0]['names']])
predict=runpy.run_path('predict.py')
vap=runpy.run_path('phase.py')
# Second surrogate. First interpolate in PG along each IPA series, then apply a
# shape-preserving cubic in IPA. Use nominal IPA columns, true PG coordinates.
def shape(q):
    c=[]
    for k in [.05,.1,.2]:
        ids=np.flatnonzero(np.round(xy[:,0],2)==k)
        ids=ids[np.argsort(xy[ids,1])]
        # Only at the .20 series, 0.75 nominal maximum. No extrapolation beyond the measured interval.
        c.append(PchipInterpolator(xy[ids,1],labels[ids],extrapolate=False)(q[...,1]))
    low,mid,high=c
    # PCHIP slopes at .10 and .20 on the final interval.
    a=(mid-low)/.05
    b=(high-mid)/.10
    d=np.divide(.45*a*b,.25*b+.20*a,out=np.zeros_like(b),where=a*b>0)
    e=(.25*b-.10*a)/.15
    e=np.where(np.sign(e)!=np.sign(b),0.,np.where((a*b<0)&(abs(e)>3*abs(b)),3*b,e))
    u=(q[...,0,None]-.1)/.1
    return (2*u**3-3*u**2+1)*mid+(u**3-2*u**2+u)*.1*d+(-2*u**3+3*u**2)*high+(u**3-u**2)*.1*e

def model(q):
    x=[float(q[0]),float(q[1]),float(1-sum(q))]
    r=predict['point'](dict(raw[0],x=x))
    return np.array([r['unifac'],r['raw']['additive_density_kg_m3']])

def wt(x):
    w=x*m
    return w/w.sum(axis=-1,keepdims=True)
def mole(w):
    n=w/m
    return n/n.sum(axis=-1,keepdims=True)
def mix(A,B,u):
    return (1-u)*A+u*B
def rank():
    # Initial grid variable: molar IPA fractions. Set PG fractions to .25 and .74 to
    # avoid extrapolating observed curves. Maintain at least 30 mass percentage points.
    candidates=np.array(list(itertools.product(range(110,180),range(130,201))))*.001
    x,y=candidates.T
    A=wt(np.stack([x,x*0+.25,.75-x],axis=-1))
    B=wt(np.stack([y,y*0+.74,.26-y],axis=-1))
    ok=B[:,1]-A[:,1]>=.30
    A,B=A[ok],B[ok]
    grid=mole(mix(A[:,None,:],B[:,None,:],np.linspace(0,1,41)[None,:,None]))[...,:2]
    z=np.stack([mesh(grid),shape(grid)],axis=1)
    assert np.isfinite(z).all()
    # Two objectives combined. Penalize max error (1 mN/m scale) and density
    # range (10 kg/m3 scale). All choices are retrospective screening heuristics.
    worst=np.max(np.abs(z[...,0]-30.),axis=(1,2))
    gap=np.ptp(z[...,1].reshape(len(z),-1),axis=1)
    score=np.maximum(worst, gap*.1)
    i=np.argmin(score)
    print('Nominal pairs',len(z),'best grid objective',score[i],'x',grid[i,0],grid[i,-1],flush=True)
    def rounded(w):
        a,b=np.round(w[:2],3)
        return np.array([a,b,1-a-b])
    return rounded(A[i]),rounded(B[i])
def volume(x):
    gamma=vap['model'].log_gamma(x,T)
    partial=x*np.exp(gamma)*vap['saturation'](T)
    return partial
def line(A,B):
    resid=LinearNDInterpolator(tri,labels-np.array([[s['unifac'],s['raw']['additive_density_kg_m3']] for s in points]))
    rows=[]
    weights=np.linspace(0.,1.,41)
    for f in weights:
        w=mix(A,B,f)
        x=mole(w)
        q=x[:2]
        i=mesh(q)[0];j=shape(q);prediction=model(q)
        k=prediction+resid(q)[0]
        p=volume(x)
        rows.append(dict(f=float(f),wt=w.tolist(),x=x.tolist(),linear=i.tolist(),pchip=j.tolist(),
                        corrected=k.tolist(),uncalibrated=prediction.tolist(),partial_kPa=p.tolist(),
                        gas=(p/sum(p)).tolist(),total_kPa=float(sum(p))))
    return rows
def perturb(A,B):
    # Each feed gets one transfer of 0.2 g per 100 g between a pair of ingredients.
    offsets=np.array([[0.,0.,0.]]+list(itertools.permutations([.002,-.002,0.])))
    pairs=list(itertools.product(offsets,repeat=2))
    q=np.array([mole(mix(A+a,B+b,np.linspace(0,1,41)[:,None]))[:,:2] for a,b in pairs])
    z=np.stack([mesh(q),shape(q)],axis=1)
    assert np.isfinite(z).all()
    return dict(pairs=len(q),low=z.min(axis=(0,1,2)).tolist(),high=z.max(axis=(0,1,2)).tolist())
def diagnostic():
    # Hold out each point on the adjacent IPA bands, leaving all other disclosed points.
    # Restrict to inside convex hull. Retrospective local interpolation sensitivity.
    errors=[]
    for j,pt in enumerate(xy):
        if not (.099<=pt[0]<=.201 and .24<=pt[1]<=.76):continue
        sel=np.arange(len(points))!=j
        f=LinearNDInterpolator(xy[sel],labels[sel])
        err=f(pt)[0]-labels[j]
        errors.append(dict(index=j,inside=bool(np.isfinite(err).all()),errors=err.tolist() if np.isfinite(err).all() else None))
    return errors
if __name__=='__main__':
    A,B=rank()
    print('A,B mass shares',A,B)
    out=line(A,B)
    for k in ('linear','pchip','corrected','uncalibrated'):
        z=np.array([s[k] for s in out])
        print(k,z.min(axis=0).round(4),z.max(axis=0).round(4))
    for r in out[::10]:print(*[np.round(r[k],4) for k in ['f','x','linear','pchip','total_kPa','gas']])
    stress=perturb(A,B)
    err=diagnostic()
    dif=np.abs([r['errors'] for r in err if r['inside']])
    print('stress',stress,'interpolation stress n/total',len(dif),len(err),'MAE',dif.mean(axis=0),'max',dif.max(axis=0))
    with open('quarantine/design.json','x') as f:
        json.dump(dict(colour='Estimated',admitted=False,grants=[],line=out,stress=stress,diagnostic=err),f,allow_nan=False)
