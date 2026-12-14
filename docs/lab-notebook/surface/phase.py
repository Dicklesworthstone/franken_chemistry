from math import exp,log,fsum
from pathlib import Path
import json,runpy
from scipy.optimize import brentq
def read(k):return json.loads(Path('inputs/'+k+'.json').read_bytes())
ps=read('ps')
groups=read('groups')
model=runpy.run_path('src/liquidus.py')['Groups'](**dict(groups,counts=[groups['counts'][k] for k in ('IPA','PG','water')]))
def saturation(T):
    values=[]
    for a,b,c,d,e,lo,hi in ps:
        assert lo<=T<=hi
        values.append(.001*exp(a+b/T+c*log(T)+d*T**e))
    return values

def bubble(x,P,nonideal):
    def partial(t):
        lg=model.log_gamma(x,t) if nonideal else (0.,)*3
        return [u*exp(v)*w for u,v,w in zip(x,lg,saturation(t),strict=True)]
    t=brentq(lambda T:fsum(partial(T))-P,300.,490.,xtol=1e-10)
    y=[v/P for v in partial(t)]
    assert abs(sum(y)-1.)<1e-9 and min(y)>=0
    return [t,*y]
if __name__=='__main__':
    rows=[]
    print('Pure temperature checks', [bubble([float(i==j) for i in range(3)],101.3,False)[0] for j in range(3)])
    for o in read('phase'):
        x,p=o['x'],o['P_kPa']
        rows.append(dict(o,ideal=bubble(x,p,False),unifac=bubble(x,p,True),control=[bubble([1,0,0],p,False)[0],*x]))
    with open('bubbles.json','x') as h:json.dump(dict(colour='Estimated',admitted=False,grants=[],rows=rows),h,allow_nan=False)
    for k in ('ideal','unifac'):
        print(k,[(round(min(z),4),round(max(z),4)) for z in zip(*(r[k] for r in rows))])
