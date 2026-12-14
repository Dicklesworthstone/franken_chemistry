import json,runpy,math
from pathlib import Path
law=runpy.run_path('transfer.py')['optics']
out=json.loads(Path('inputs/opt.json').read_bytes())
for r in out:
    mol=[1-r['x'],r['x']]
    mass=[x*m for x,m in zip(mol,r['mass'],strict=True)]
    w=[s/sum(mass) for s in mass]
    dens=r['pure_d']
    ns=r['pure_n']
    theory=law(w,dens,ns)
    chi=sum(y*(n*n-1)/((n*n+2)*rho) for y,n,rho in zip(w,ns,dens,strict=True))
    def optical(rho):
        return math.sqrt((1+2*rho*chi)/(1-rho*chi))
    assert abs(optical(law(w,dens,None)['additive'])-theory['LL'])<1e-12
    r.update(mole=sum(y*n for y,n in zip(mol,ns,strict=True)),LL=theory['LL'],volume=theory['volume'],density=optical(r['observed_density']))
with open('opt.json','x') as h:json.dump(dict(colour='Estimated',admitted=False,grants=[],rows=out),h,allow_nan=False)
