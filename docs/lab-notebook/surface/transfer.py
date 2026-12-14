import json,runpy
from pathlib import Path
from math import exp,fsum,sqrt
from scipy.optimize import brentq
p=runpy.run_path('phase.py')
params=p['groups']
counts=dict(params['counts'],PDO={'2':3,'14':2})
def solver(names):
    # Private NIST WebBook inputs, temperature in K, pressure in bar.
    A, B, C = p['read']('pdo-antoine')
    model=runpy.run_path('src/liquidus.py')['Groups'](**dict(params,counts=[counts[k] for k in names]))
    def predict(x,P,real):
        def partial(t):
            assert 332.6<=t<=487.4
            ps=dict(zip(('IPA','PG','water'),p['saturation'](t),strict=True))
            ps['PDO']=100*10**(A-B/(t+C))
            lg=model.log_gamma(x,t) if real else [0.]*len(x)
            return [a*exp(b)*ps[name] for a,b,name in zip(x,lg,names,strict=True)]
        t=brentq(lambda t:fsum(partial(t))-P,332.6,487.4,xtol=1e-10)
        y=[v/P for v in partial(t)]
        assert abs(sum(y)-1)<1e-9 and min(y)>=0
        return [t,*y]
    return predict

def optics(x,rho,n):
    v=[b/d for b,d in zip(x,rho,strict=True)]
    phi=[d/sum(v) for d in v]
    def mean(w,u):return fsum(a*b for a,b in zip(w,u,strict=True))
    if n is None:return dict(additive=1/sum(v),mole=mean(x,rho))
    alpha=mean(phi,[(k*k-1)/(k*k+2) for k in n])
    return dict(LL=sqrt((1+2*alpha)/(1-alpha)),mole=mean(x,n),volume=mean(phi,n))

if __name__=='__main__':
    inputs=p['read']('new')
    names={'9':['PG','PDO'],'v7':['IPA','PDO'],'v9':['IPA','water','PDO'],'v11':['IPA','water']}
    for k,series in inputs.items():
        if k in names:
            solve=solver(names[k])
            for row in series:
                x,P=row['x'],row['condition']
                pure=solve([1]+[0]*(len(x)-1),P,False)[0]
                row.update(ideal=solve(x,P,False),unifac=solve(x,P,True),control=[pure,*x])
        else:
            for row in series:row.update(optics(row['x'],row['rho'],row.get('ref')))
        print(k,len(series))
    with open('transfer.json','x') as f:json.dump(dict(colour='Estimated',admitted=False,grants=[],rows=inputs),f,allow_nan=False)
