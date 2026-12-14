"""Metadata only. Keep property observations, abstracts and full payloads out of the analyst view."""
import json, subprocess, sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
def names(r):
    return [v['ePropName'] for p in r['Property'] for v in p['Property-MethodID']['PropertyGroup'].values() if isinstance(v,dict)]
def ids(r):
    return [z['RegNum']['nOrgNum'] for z in r['Component']]
def meta(d):
    path=Path('quarantine',d.split('/')[-1]+'.json')
    if not path.exists():
        out=subprocess.run(['curl','--max-time','18','-fsSL','https://trc.nist.gov/ThermoML/'+d+'.json'],stdout=subprocess.PIPE)
        if out.returncode:return d+' unavailable'
        try: doc=json.loads(out.stdout)
        except ValueError:return d+' no json'
        assert doc['Citation']['sDOI'].lower()==d.lower()
        with path.open('xb') as f:f.write(out.stdout)
    doc=json.loads(path.read_bytes())
    sets=doc.get('PureOrMixtureData',[])
    sle=[r for r in sets if len(ids(r))>1 and any('olid-liquid equilibrium temperature' in p for p in names(r))]
    comp=[c['sCommonName'][0] for c in doc['Compound']]
    return ' '.join([d,str(len(sle)),str(sum(len(r['NumValues']) for r in sle)),str(sorted({n for r in sets if len(ids(r))==1 for n in names(r)}))[:130],str(comp)[:230]]) if sle else d+' no direct SLE T '+str(comp)[:85]
if __name__=='__main__':
    with ThreadPoolExecutor(max_workers=3) as workers:
        for res in workers.map(meta,sys.argv[1:]):print(res,flush=True)
